//! Runs the plugin in a real zsh on an emulated screen. A stand-in for the watcher shows a sheet
//! when the test says so, and writes down what the plugin tells it.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::num::NonZero;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

const COLUMNS: NonZero<u16> = NonZero::new(80).unwrap();
const SHEET: &str = "\n  %B%F{cyan}⌃A%f%b  Start of line\n  %B%F{cyan}⌃E%f%b  End of line";
const STAND_IN: &str = "#!/bin/sh\ncd \"$ZDOTDIR\"; echo $$ >> pids; cat sheets & exec cat >> told\n";
const LOAD: &str = "source $ZDOTDIR/shortterm.plugin.zsh\n";

struct Shell {
    zsh: Child,
    keyboard: File,
    output: Arc<Mutex<(vt100::Parser, Vec<u8>)>>,
    sheets: Option<File>,
    folder: PathBuf,
}

impl Shell {
    fn new(rows: u16, zshrc: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("shortterm-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        fs::copy("shortterm.plugin.zsh", folder.join("shortterm.plugin.zsh")).unwrap();
        fs::write(folder.join("shortterm"), STAND_IN).unwrap();
        fs::set_permissions(folder.join("shortterm"), PermissionsExt::from_mode(0o755)).unwrap();
        fs::write(folder.join(".zshrc"), format!("PROMPT='> '\n{zshrc}")).unwrap();
        assert!(Command::new("mkfifo").arg(folder.join("sheets")).status().unwrap().success());
        let sheets = OpenOptions::new().read(true).write(true).open(folder.join("sheets")).unwrap();

        let (mut ours, mut theirs) = (0, 0);
        let mut size = libc::winsize { ws_row: rows, ws_col: COLUMNS.get(), ws_xpixel: 0, ws_ypixel: 0 };
        assert_eq!(unsafe { libc::openpty(&mut ours, &mut theirs, null_mut(), null_mut(), &mut size) }, 0);
        let (keyboard, theirs) = unsafe { (File::from_raw_fd(ours), OwnedFd::from_raw_fd(theirs)) };
        unsafe { libc::fcntl(keyboard.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
        let mut zsh = Command::new("zsh");
        // Its own ZDOTDIR keeps your settings out of the test, and the test out of your history.
        zsh.arg("-i").current_dir(&folder).env("ZDOTDIR", &folder).env("TERM", "xterm-256color");
        zsh.env_remove("SSH_CONNECTION").env_remove("TERM_PROGRAM");
        zsh.stdin(theirs.try_clone().unwrap()).stdout(theirs.try_clone().unwrap()).stderr(theirs);
        unsafe {
            zsh.pre_exec(|| {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY.into(), 0);
                Ok(())
            })
        };
        let zsh = zsh.spawn().unwrap();

        let screen = vt100::Parser::new(rows.try_into().unwrap(), COLUMNS, 0);
        let output = Arc::new(Mutex::new((screen, Vec::new())));
        let (mut pty, shared) = (keyboard.try_clone().unwrap(), output.clone());
        spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(length @ 1..) = pty.read(&mut bytes) {
                let mut output = shared.lock().unwrap();
                output.0.process(&bytes[..length]);
                output.1.extend(&bytes[..length]);
            }
        });
        let shell = Self { zsh, keyboard, output, sheets: Some(sheets), folder };
        shell.wait("prompt", |s| s.starts_with('>'));
        if zshrc.contains(LOAD) {
            shell.wait_until_told("1");
        }
        shell
    }

    fn press(&self, keys: &str) {
        (&self.keyboard).write_all(keys.as_bytes()).unwrap();
    }

    /// Presses keys, then gives zsh time to do whatever they lead to.
    fn press_and_settle(&self, keys: &str) -> String {
        self.press(keys);
        self.settle()
    }

    fn settle(&self) -> String {
        sleep(Duration::from_millis(250));
        self.screen()
    }

    fn send(&self, sheet: &str) {
        write!(self.sheets.as_ref().unwrap(), "{sheet}\0").unwrap();
    }

    /// Does what a terminal does when another tab gets the focus, and then this one again.
    fn leave_and_return(&self) {
        let reports = |on: &str| self.output.lock().unwrap().1.windows(8).rposition(|w| w == on.as_bytes());
        if reports("\x1b[?1004h") > reports("\x1b[?1004l") {
            self.press("\x1b[O\x1b[I");
            sleep(Duration::from_millis(30));
        }
    }

    /// Everything on screen, and where the cursor is.
    fn screen(&self) -> String {
        let output = self.output.lock().unwrap();
        let rows = output.0.screen().rows(0, COLUMNS.get()).map(|row| row.trim_end().to_owned() + "\n");
        format!("{}\n{:?}", rows.collect::<String>().trim_end(), output.0.screen().cursor_position())
    }

    fn wait(&self, what: &str, done: impl Fn(&str) -> bool) {
        wait_until(|| done(&self.screen()), || format!("no {what} on screen:\n{}", self.screen()));
    }

    fn wait_until_told(&self, expected: &str) {
        let told = || fs::read_to_string(self.folder.join("told")).unwrap_or_default();
        wait_until(|| told() == expected, || format!("told {:?}, expected {expected:?}", told()));
    }

    fn watcher_runs(&self) -> bool {
        let pids = fs::read_to_string(self.folder.join("pids")).unwrap();
        let first = pids.lines().next().unwrap().parse().unwrap();
        unsafe { libc::kill(first, 0) == 0 }
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        let _ = self.zsh.kill();
        let _ = self.zsh.wait();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn wait_until(done: impl Fn() -> bool, problem: impl Fn() -> String) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(5), "{}", problem());
        sleep(Duration::from_millis(5));
    }
}

/// Types the same into a shell without the plugin and one with it, where something happens before
/// every key.
fn compare(cases: &[(&str, &[&str])], before_key: impl Fn(&Shell)) {
    // The Up key of oh-my-zsh, here on Option+P. It looks at which command came before it.
    let zshrc = "print -s one alpha; print -s two beta; print -s one gamma; print -s two delta
        autoload -U up-line-or-beginning-search; zle -N up-line-or-beginning-search
        bindkey '^[p' up-line-or-beginning-search\n";
    let [plain, other] = ["", LOAD].map(|load| Shell::new(20, &format!("{zshrc}{load}")));
    for (line, keys) in cases {
        let both = |keys: &str| {
            plain.press(keys);
            other.press(keys);
            sleep(Duration::from_millis(100));
        };
        both("\x03");
        both("\x0c");
        both(line);
        for (i, key) in keys.iter().enumerate() {
            before_key(&other);
            both(key);
            assert_eq!(plain.screen(), other.screen(), "{line:?}, then {:?}", &keys[..=i]);
        }
    }
}

const DELETING: &[(&str, &[&str])] = &[
    ("a bb cc dd", &["\x17", "\x17", "\x19"]),
    ("a bb cc dd", &["\x17", "\x15", "\x19"]),
    ("a bb cc dd\x1bb", &["\x0b", "\x19"]),
    ("a bb cc dd", &["\x17", "x", "\x15", "\x19", "\x1by", "\x1by"]),
    ("a bb cc dd\x1bb\x1bb", &["\x1bd", "\x1bd", "\x1b\x7f", "\x19"]),
    ("a bb cc", &["\x1f", "\x1f"]),
];
const MOVING: &[(&str, &[&str])] = &[
    ("a bb cc", &["\x01", "x", "\x05", "x", "\x1bb", "\x1bf", "\x1bt", "\x1bu"]),
    ("ls ", &["\x1b.", "\x1b.", "\x1b."]),
    ("", &["\x1b[A", "\x1b[A", "\x1b[A", "\x1b[B"]),
    ("one", &["\x1b[A", "\x1b[A", "\x1b[B"]),
    ("one", &["\x1bp", "\x1bp"]),
    ("", &["\x10", "\x10", "\x0e"]),
];
const OTHER: &[(&str, &[&str])] = &[
    ("", &["\x12", "o", "\x12", "\x07", "x"]),
    ("ls /usr/sh", &["\t", "/"]),
    ("ls /usr/l", &["\t"]),
    ("echo a", &["\r", "x", "\x03", "x", "\x0c", "x"]),
];

#[test]
fn a_sheet_appears_below_the_line_and_leaves_no_trace() {
    let shell = Shell::new(20, LOAD);
    let before = shell.press_and_settle("echo hello");
    shell.send(SHEET);
    shell.wait("sheet", |s| s.starts_with("> echo hello\n\n  ⌃A  Start of line\n  ⌃E  End of line\n(0, 12)"));
    shell.send("");
    shell.wait("clean screen", |s| s == before);
}

/// The sheet has to go unnoticed: Ctrl+W, a sheet, Ctrl+W and Ctrl+Y still paste both words back.
fn sheet_before_every_key(cases: &[(&str, &[&str])]) {
    compare(cases, |shell| {
        let searching = shell.screen().contains("bck-i-search");
        shell.send(SHEET);
        if !searching {
            shell.wait("sheet", |s| s.contains("End of line"));
        }
        sleep(Duration::from_millis(30));
        shell.send("");
        shell.wait("clean screen", |s| !s.contains("End of line"));
        sleep(Duration::from_millis(30));
    });
}

#[test]
fn deleting_is_the_same_with_a_sheet_before_every_key() {
    sheet_before_every_key(DELETING);
}

#[test]
fn moving_is_the_same_with_a_sheet_before_every_key() {
    sheet_before_every_key(MOVING);
}

#[test]
fn searching_and_completing_are_the_same_with_a_sheet_before_every_key() {
    sheet_before_every_key(OTHER);
}

#[test]
fn deleting_is_the_same_after_a_visit_to_another_tab() {
    compare(DELETING, Shell::leave_and_return);
}

#[test]
fn moving_is_the_same_after_a_visit_to_another_tab() {
    compare(MOVING, Shell::leave_and_return);
}

#[test]
fn searching_and_completing_are_the_same_after_a_visit_to_another_tab() {
    compare(OTHER, Shell::leave_and_return);
}

#[test]
fn a_shortcut_works_while_the_sheet_is_showing() {
    let shell = Shell::new(20, LOAD);
    shell.press_and_settle("a bb cc");
    shell.send(SHEET);
    shell.wait("sheet", |s| s.contains("End of line"));
    shell.press("\x17");
    shell.wait("shorter line", |s| s.starts_with("> a bb\n\n  ⌃A"));
    shell.send("");
    shell.wait("clean screen", |s| s == "> a bb\n(0, 7)");
}

#[test]
fn a_history_search_is_left_alone() {
    let shell = Shell::new(20, LOAD);
    shell.press_and_settle("echo needle\r");
    let search = shell.press_and_settle("\x12need");
    assert!(search.contains("bck-i-search: need"), "{search}");
    shell.send(SHEET);
    assert_eq!(shell.settle(), search);
    shell.send("");
    assert_eq!(shell.settle(), search);
    shell.press_and_settle("\x03");
    shell.send(SHEET);
    shell.wait("sheet after the search", |s| s.contains("End of line"));
}

#[test]
fn a_tab_menu_is_left_alone() {
    let menu = "autoload -U compinit; compinit -D; zmodload zsh/complist; zstyle ':completion:*' menu select\n";
    let shell = Shell::new(20, &format!("{menu}{LOAD}"));
    shell.press_and_settle("mkdir aa ab ac\r");
    let menu = shell.press_and_settle("ls a\t\t");
    assert!(menu.contains("aa/  ab/  ac/"), "{menu}");
    shell.send(SHEET);
    assert_eq!(shell.settle(), menu);
    shell.send("");
    assert_eq!(shell.settle(), menu);
    assert_eq!(shell.press_and_settle("\x1b[O\x1b[I"), menu, "after the focus changed");
}

#[test]
fn the_watcher_rests_while_a_command_runs_or_the_tab_has_no_focus() {
    let shell = Shell::new(20, LOAD);
    shell.press("sleep 0.5\r");
    shell.wait_until_told("10");
    shell.wait_until_told("101");
    shell.press("\x1b[O");
    shell.wait_until_told("1010");
    shell.press("\x1b[I");
    shell.wait_until_told("10101");
}

/// The terminal answers with a report right away when it is asked for them, so there must be no
/// asking just before a command starts.
#[test]
fn no_focus_report_ends_up_in_a_command_typed_ahead() {
    let shell = Shell::new(20, LOAD);
    shell.press_and_settle("sleep 0.5\r");
    let start = shell.output.lock().unwrap().1.len();
    shell.press("cat\r");
    sleep(Duration::from_millis(700));
    let output = shell.output.lock().unwrap();
    assert!(!output.1[start..].windows(8).any(|w| w == b"\x1b[?1004h"));
}

#[test]
fn a_sheet_that_does_not_fit_is_not_shown() {
    let shell = Shell::new(4, LOAD);
    shell.press_and_settle("echo hello");
    shell.send(SHEET);
    shell.wait("sheet", |s| s.contains("End of line"));
    shell.send("");
    let two_lines = shell.press_and_settle(&"x".repeat(80));
    shell.send(SHEET);
    assert_eq!(shell.settle(), two_lines);
}

#[test]
fn typing_goes_on_when_the_watcher_dies() {
    let mut shell = Shell::new(20, LOAD);
    let before = shell.press_and_settle("echo still");
    shell.sheets = None;
    assert_eq!(shell.settle(), before);
    let seconds_used = || {
        let ps = Command::new("ps").args(["-o", "time=", "-p", &shell.zsh.id().to_string()]).output().unwrap();
        String::from_utf8(ps.stdout).unwrap().trim().rsplit(':').next().unwrap().parse::<f64>().unwrap()
    };
    let start = seconds_used();
    shell.settle();
    assert!(seconds_used() - start < 0.1, "zsh is busy although nothing happens");
    let after = shell.press_and_settle(" here\recho again\r");
    assert!(after.starts_with("> echo still here\nstill here\n> echo again\nagain\n>"), "{after}");
}

#[test]
fn your_own_jobs_are_left_alone() {
    let shell = Shell::new(20, "unsetopt share_history\n");
    shell.press_and_settle("sleep 9\r");
    shell.press_and_settle("\x1a");
    shell.press_and_settle(&LOAD.replace('\n', "\r"));
    let jobs = shell.press_and_settle("\x0cjobs\r");
    assert!(jobs.starts_with("> jobs\n[1]  + suspended  sleep 9\n>"), "{jobs}");
    let copies = Command::new("pgrep").args(["-P", &shell.zsh.id().to_string(), "zsh"]).output().unwrap();
    assert_eq!(copies.stdout, b"", "a second zsh stays behind");
    shell.press_and_settle("kill %1\r");
}

#[test]
fn loading_it_again_keeps_the_same_watcher() {
    let shell = Shell::new(20, LOAD);
    shell.press_and_settle(&LOAD.replace('\n', "\r"));
    shell.wait_until_told("101");
    assert_eq!(fs::read_to_string(shell.folder.join("pids")).unwrap().lines().count(), 1);
    shell.press_and_settle("\x0c");
    shell.send(SHEET);
    shell.wait("sheet", |s| s.starts_with(">\n\n  ⌃A  Start of line\n  ⌃E  End of line\n"));
}

#[test]
fn a_clone_runs_the_program_it_has_built() {
    let built = "mkdir -p $ZDOTDIR/target/release; mv $ZDOTDIR/shortterm $ZDOTDIR/target/release\n";
    let shell = Shell::new(20, &format!("{built}{LOAD}"));
    shell.send(SHEET);
    shell.wait("sheet", |s| s.contains("End of line"));
}

#[test]
fn a_clone_without_the_program_says_what_to_do() {
    let shell = Shell::new(20, "");
    let screen = shell.press_and_settle(&format!("rm shortterm; {}", LOAD.replace('\n', "\r")));
    assert!(screen.contains("cargo build --release"), "{screen}");
    let screen = shell.press_and_settle("\x0cecho still here\r");
    assert!(screen.starts_with("> echo still here\nstill here\n>"), "{screen}");
}

#[test]
fn the_watcher_ends_with_its_shell() {
    for end in ["exit\r", "exec zsh\r"] {
        let shell = Shell::new(20, LOAD);
        assert!(shell.watcher_runs());
        shell.press(end);
        wait_until(|| !shell.watcher_runs(), || format!("the watcher still runs after {end:?}"));
    }
}
