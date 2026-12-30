#!/usr/bin/env bash
# fish: Ctrl+Backspace önceki kelimeyi silsin (Claude Desktop terminali gibi ^H gönderen terminallerde)
source "$DOTFILES/lib/common.sh"
require fish

link "$DOTFILES/config/fish/ctrl-backspace.fish" "$HOME/.config/fish/conf.d/ctrl-backspace.fish"
info "açık fish kabuklarında geçerli olması için yeni sekme aç (ya da: exec fish)"
