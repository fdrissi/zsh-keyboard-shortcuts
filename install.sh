#!/bin/zsh
# Builds ShortTerm and adds it to oh-my-zsh, which loads every .zsh file in its custom folder.
set -e
cd ${0:A:h}
custom=${ZSH_CUSTOM:-${ZSH:-$HOME/.oh-my-zsh}/custom}
if [[ ! -d $custom ]]; then
  print "No oh-my-zsh here. The README says how to add ShortTerm to ~/.zshrc instead."
  exit 1
fi

cargo build --release
plugin=$custom/plugins/shortterm
mkdir -p $plugin
rm -f $plugin/shortterm  # a new file, because macOS stops programs whose file is overwritten
cp target/release/shortterm shortterm.plugin.zsh $plugin/
ln -sf plugins/shortterm/shortterm.plugin.zsh $custom/shortterm.zsh
print "Done. Open a new tab, then hold Control."
