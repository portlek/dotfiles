#!/usr/bin/env bash
# Claude Code global skill'leri (config/claude/skills/*) ~/.claude/skills altına bağlanır
source "$DOTFILES/lib/common.sh"

# Her skill klasörü ~/.claude/skills/<ad> olarak symlink'lenir: repodaki değişiklik
# Claude'a doğrudan yansır, yeni eklenen skill için modülü yeniden çalıştırmak yeter.
# Kaldırmak (yalnızca repoya işaret eden bağlar silinir):  ./uninstall.sh --claude-skills
src_dir="$DOTFILES/config/claude/skills"
dst_dir="$HOME/.claude/skills"

for src in "$src_dir"/*/; do
    src="${src%/}"
    [[ -f $src/SKILL.md ]] || continue
    dst="$dst_dir/$(basename "$src")"
    if [[ ${REMOVE:-} == 1 ]]; then
        if [[ -L $dst && "$(readlink -f "$dst")" == "$(readlink -f "$src")" ]]; then
            rm "$dst"; ok "kaldırıldı: ${dst/#$HOME/\~}"
        fi
    else
        link "$src" "$dst"
    fi
done
