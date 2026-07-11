#!/usr/bin/env zsh

cargo build --release

print -r -- "alias rm='${0:A:h:h}/target/release/trash'" >> "${ZDOTDIR:-$HOME}/.zshrc"
