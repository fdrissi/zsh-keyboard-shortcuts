//! Runs the real watcher. Which keys are down is up to whoever sits at the Mac, so this only checks
//! that it runs on this system, and that it ends with its tab.

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

#[test]
fn it_runs_until_the_plugin_closes_the_pipe() {
    let mut watcher = Command::new(env!("CARGO_BIN_EXE_shortterm"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut plugin = watcher.stdin.take().unwrap();
    plugin.write_all(b"1").unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(watcher.try_wait().unwrap(), None, "it stopped on its own");
    drop(plugin);
    assert!(watcher.wait().unwrap().success());
}
