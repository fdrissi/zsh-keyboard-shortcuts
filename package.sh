#!/bin/zsh
# Makes dist/shortterm.tar.gz, the plugin's folder with a program for Apple silicon and Intel.
set -e
cd ${0:A:h}
export MACOSX_DEPLOYMENT_TARGET=14.0
# Keeps the builder's home folder out of the program.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin

plugin=dist/shortterm
rm -rf dist
mkdir -p $plugin
lipo -create -output $plugin/shortterm target/{aarch64,x86_64}-apple-darwin/release/shortterm
codesign --force --sign - $plugin/shortterm
cp shortterm.plugin.zsh LICENSE $plugin/
# Without this, tar adds a hidden "._" file for each file that has extended attributes.
COPYFILE_DISABLE=1 tar --no-xattrs -czf dist/shortterm.tar.gz -C dist shortterm
