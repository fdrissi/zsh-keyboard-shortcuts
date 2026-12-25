# Zsh keyboard shortcuts, shown while you hold Control

ShortTerm is a free zsh plugin for macOS that shows the zsh keyboard shortcuts right below your prompt. Hold **Control**
or **Option**, and that key's shortcuts appear. Let go, or use one, and they are gone.

<img src="docs/control.png" width="608" alt="A Terminal window with a half-typed git command. Below it, twelve Control shortcuts in three columns, such as Control A for start of line, Control W for delete word and Control R for search history.">

It is for everyone who keeps forgetting which key deletes a word or jumps to the start of the line. It is part of the
prompt: no app, no window, and no permissions to grant.

## Install

Needs macOS 14 or later, on Apple silicon or Intel.

**With [oh-my-zsh](https://ohmyz.sh):**

```sh
curl -fL \
  https://github.com/fdrissi/zsh-keyboard-shortcuts/releases/latest/download/shortterm.tar.gz |
  tar -xzUf - -C ${ZSH_CUSTOM:-~/.oh-my-zsh/custom}/plugins
```

Then add `shortterm` to the plugins in your `~/.zshrc`:

```sh
plugins=(git shortterm)
```

**Without oh-my-zsh:**

```sh
mkdir -p ~/.zsh
curl -fL \
  https://github.com/fdrissi/zsh-keyboard-shortcuts/releases/latest/download/shortterm.tar.gz |
  tar -xzUf - -C ~/.zsh
echo 'source ~/.zsh/shortterm/shortterm.plugin.zsh' >> ~/.zshrc
```

**With zinit, antidote or another plugin manager:** load `fdrissi/zsh-keyboard-shortcuts`. They copy only the source, so
run `cargo build --release` once in the folder that ShortTerm names. That needs [Rust](https://rustup.rs).

Open a new tab and hold Control.

- **Update:** run the `curl` command again and open a new tab.
- **Uninstall:** delete the `shortterm` folder and take `shortterm` out of `~/.zshrc`.
- **Check the download:** [GitHub Actions](.github/workflows/release.yml) builds it from this source. After downloading
  the file, `gh attestation verify shortterm.tar.gz --repo fdrissi/zsh-keyboard-shortcuts` confirms that.

## The shortcuts

These are zsh's own keys. They work without ShortTerm too; it only reminds you of them.

| Control + | |
| --- | --- |
| A | Go to the start of the line |
| E | Go to the end of the line |
| R | Search your history. Press it again for older matches |
| _ | Undo the last edit. On a US keyboard: Control, Shift and the minus key |
| W | Delete the word before the cursor |
| U | Delete the whole line. In bash, only the part before the cursor |
| K | Delete from the cursor to the end of the line |
| Y | Paste what you just deleted |
| C | Stop the running command, or drop the line you are typing |
| Z | Pause the running program. `fg` brings it back |
| L | Clear the screen |
| D | Close the shell, on an empty line |

| Option + | |
| --- | --- |
| B | Go back one word |
| F | Go forward one word |
| ⌫ | Delete the word before the cursor |
| D | Delete the word after the cursor |
| . | Insert the last argument of the previous command. Press it again for older ones |
| T | Swap the two words before the cursor |
| U | Make the word after the cursor UPPERCASE |

<img src="docs/option.png" width="608" alt="The same window while Option is held: seven shortcuts, such as Option B for back one word and Option period for reuse last argument.">

## If Option types symbols like ∫

That is how Mac terminals start out: Option is for special characters until you say otherwise. ShortTerm notices, and
tells you which setting to change:

<img src="docs/option-off.png" width="608" alt="The same window with the Option shortcuts greyed out, and below them: These keys are off. Turn them on in Terminal: Settings, Profiles, Keyboard, Use Option as Meta Key.">

- **iTerm2:** Settings › Profiles › Keys › Left option key › Esc+
- **Terminal:** Settings › Profiles › Keyboard › Use Option as Meta Key

## Privacy and speed

Terminals do not tell the shell that Control alone is down. So each tab has a small helper, written in Rust. While the
prompt waits and the tab is in front, it asks macOS which modifier keys are down, and how long ago a key or the mouse was
last used. It cannot see what you type, and it never uses the network.

Measured on an Apple M5 Pro with macOS 26:

| | |
| --- | --- |
| Opening a new tab | 3 ms longer |
| Typing | no difference: 1.2 ms from key to screen, with and without it |
| Memory | 2 MB per tab |
| Processor | 0.03% of one core while the prompt waits |

## Limits

- It works at the zsh prompt, not inside programs such as vim, where these keys mean something else.
- It lists the keys zsh starts out with. If you use vi mode or have changed your keys, the list does not follow.
- It stays off over ssh, because the keyboard is then on another computer.
- Tested in iTerm2 and Apple's Terminal, together with zsh-autosuggestions and zsh-syntax-highlighting. Not tested yet:
  VS Code's terminal and tmux. tmux reports focus only with `set -g focus-events on`. Without it, expect the list in every
  pane at once.

## Change the list

The list is in [`src/shortcuts.rs`](src/shortcuts.rs), and how long to hold the key is `HOLD` in
[`src/trigger.rs`](src/trigger.rs). Edit them and build it, with [Rust](https://rustup.rs) installed:

```sh
git clone https://github.com/fdrissi/zsh-keyboard-shortcuts
cd zsh-keyboard-shortcuts
./install.sh
```

This puts it into oh-my-zsh without touching `~/.zshrc`.

## For AI assistants

[`llms.txt`](llms.txt) has the short facts: what it does, when it fits, when it does not, and how to install it.
[`AGENTS.md`](AGENTS.md) is for agents working on the code.

## Contributing

Bug reports and pull requests are welcome. Start with [`AGENTS.md`](AGENTS.md) for the layout, checks and rules.

## License

[MIT](LICENSE)
