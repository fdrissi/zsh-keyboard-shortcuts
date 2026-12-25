//! ShortTerm's watcher. The zsh plugin starts one with each terminal tab; it ends with the tab.
//!
//! It reads `1` when the prompt starts waiting for input and `0` when it stops. In between, it
//! writes a sheet of shortcuts whenever one should appear, and an empty one when it should go.
//! Each message ends with a NUL byte.

mod keyboard;
mod setup;
mod sheet;
mod shortcuts;
mod trigger;

use std::io::{Write, stdout};
use trigger::Modifier;

/// Milliseconds between looks at the keyboard: often while a modifier is down, seldom otherwise.
const HELD: i32 = 16;
const IDLE: i32 = 100;
const FOREVER: i32 = -1;

fn main() {
    // Leaves the terminal's session, so Ctrl+C and Ctrl+Z at the prompt do not reach the watcher.
    unsafe { libc::setsid() };
    let mut watching = false;
    let mut shown = None;
    loop {
        let input = watching.then(keyboard::input);
        let wanted = input.as_ref().and_then(|i| i.sheet());
        if wanted != shown {
            shown = wanted;
            let sheet = wanted.and_then(sheet_for).unwrap_or_default();
            if write!(stdout(), "{sheet}\0").and_then(|()| stdout().flush()).is_err() {
                return;
            }
        }
        let pause = match input {
            None => FOREVER,
            Some(i) if i.held().is_some() => HELD,
            Some(_) => IDLE,
        };
        match message(pause) {
            Message::Watch(on) => watching = on,
            Message::Nothing => {}
            Message::TabClosed => return,
        }
    }
}

fn sheet_for(modifier: Modifier) -> Option<String> {
    let setup = if modifier == Modifier::Option { setup::option_key() } else { None };
    sheet::sheet(modifier, setup, terminal_width()?)
}

enum Message {
    Watch(bool),
    Nothing,
    TabClosed,
}

/// Waits up to `pause` milliseconds for the plugin to say something.
fn message(pause: i32) -> Message {
    let mut stdin = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
    if unsafe { libc::poll(&mut stdin, 1, pause) } <= 0 {
        return Message::Nothing;
    }
    let mut said = [0u8; 64];
    let length = unsafe { libc::read(0, said.as_mut_ptr().cast(), said.len()) };
    match usize::try_from(length) {
        Ok(length @ 1..) => Message::Watch(said[length - 1] == b'1'),
        _ => Message::TabClosed,
    }
}

/// Columns of the terminal, which the plugin leaves connected to standard error.
fn terminal_width() -> Option<usize> {
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::ioctl(2, libc::TIOCGWINSZ, &mut size) } == 0;
    ok.then_some(size.ws_col.into())
}
