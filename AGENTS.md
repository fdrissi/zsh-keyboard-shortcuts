# Working on ShortTerm

A zsh plugin for macOS, with a small helper program in Rust. It lives in the prompt: no app, window, menu bar icon or
login item.

| File | Job |
| --- | --- |
| `shortterm.plugin.zsh` | starts one watcher per tab, tells it when the prompt waits and the tab has the focus, shows and hides the list |
| `src/main.rs` | the watcher: reads `1` or `0` from the plugin, writes a list or an empty message, each ending with a NUL byte |
| `src/keyboard.rs` | asks macOS which modifiers are down |
| `src/trigger.rs` | decides when a list is on screen; no macOS calls |
| `src/shortcuts.rs` | the shortcuts |
| `src/sheet.rs` | lays them out as zsh prompt text |
| `src/setup.rs` | finds out whether the terminal uses Option for shortcuts |
| `tests/prompt.rs` | runs the plugin in a real zsh on an emulated screen, with a stand-in for the watcher |
| `tests/watcher.rs` | runs the real watcher |
| `install.sh` | builds it and adds it to oh-my-zsh |
| `package.sh` | makes the download, `dist/shortterm.tar.gz` |

## Checks

    cargo test
    ./package.sh

No test holds a real key. After a change to `src/keyboard.rs` or `src/trigger.rs`, run `./install.sh`, open a new tab and
hold Control.

## Rules that must hold

- With the list shown and hidden before every key, each key still does what it does in a shell without the plugin.
  `compare` in `tests/prompt.rs` checks this. Add a case there when you change a widget or a hook. The one exception:
  after the list, a second Tab shows the completions again instead of opening their menu.
- Hiding the list must not run a widget. That would change what zsh takes for the last command, and break runs such as
  Ctrl+W Ctrl+W Ctrl+Y.
- Ask macOS only for modifier keys and times, never for typed keys. That is also why it needs no permission.
- No network access, and no files written.
- The watcher sleeps until the plugin says `1`, and ends as soon as its input closes.
- Loading prints nothing, unless the program is missing.
- Tests set their own `ZDOTDIR`. Without it, macOS writes their commands into your real shell history.

## Release

Raise `version` in `Cargo.toml`, run `cargo test` on an Apple silicon Mac, commit, and push a tag such as `v0.2.0`. GitHub
Actions tests on Intel, builds for both kinds of Mac, and publishes the download.
