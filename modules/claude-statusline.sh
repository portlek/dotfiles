#!/usr/bin/env bash
# Claude Code durum satırı (ccstatusline): git dalı, model, bağlam doluluğu, oturum ve haftalık kullanım
source "$DOTFILES/lib/common.sh"
require jq

# ccstatusline AUR paketinden (npm'deki resmi paketi /usr/bin/ccstatusline olarak kurar, nodejs ister).
# npx -y ccstatusline@latest her yenilemede npm'e sorduğu için daha yavaş; güncellemeyi paru yapar.
if ! have ccstatusline; then
    have paru || die "paru yok; ccstatusline AUR'dan kurulacak"
    info "kuruluyor: ccstatusline (AUR, nodejs ile; sudo şifresi istenecek)"
    paru -S --needed --noconfirm --skipreview ccstatusline
fi

# Hangi parçaların görüneceği: config/ccstatusline/settings.json
# (ccstatusline'ın ayar ekranında yapılan değişiklikler symlink üzerinden repoya yazılır)
link "$DOTFILES/config/ccstatusline/settings.json" "$HOME/.config/ccstatusline/settings.json"

# Claude Code ayarlarının yalnızca statusLine anahtarı değişir; geri kalanı (model, tema...) Claude'a ait.
settings="$HOME/.claude/settings.json"
mkdir -p "$(dirname "$settings")"
[[ -s $settings ]] || echo '{}' > "$settings"
want='{"type":"command","command":"ccstatusline","padding":0,"refreshInterval":10}'
if jq -e --argjson w "$want" '.statusLine == $w' "$settings" >/dev/null; then
    ok "zaten ayarlı: ~/.claude/settings.json statusLine"
else
    tmp="$(mktemp "$settings.XXXXXX")"
    jq --argjson w "$want" '.statusLine = $w' "$settings" > "$tmp" && mv "$tmp" "$settings"
    ok "~/.claude/settings.json statusLine: ccstatusline (açık Claude oturumlarında bir sonraki mesajda görünür)"
fi
