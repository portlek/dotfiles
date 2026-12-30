#!/usr/bin/env bash
# ZapFast: Rust ile yazılmış hızlı, yerel WhatsApp istemcisi (AUR: zapfast-bin)
source "$DOTFILES/lib/common.sh"

# Kaldırmak (paketi ve yalnızca onun için gelen bağımlılıkları siler):  ./uninstall.sh --zapfast
if [[ ${REMOVE:-} == 1 ]]; then
    if pacman -Qq zapfast-bin >/dev/null 2>&1; then
        info "kaldırılıyor: zapfast-bin (sudo şifresi istenecek)"
        sudo pacman -Rns --noconfirm zapfast-bin
        ok "kaldırıldı: zapfast-bin"
    else
        ok "zaten kurulu değil: zapfast-bin"
    fi
    exit 0
fi

if pacman -Qq zapfast-bin >/dev/null 2>&1; then
    ok "zaten kurulu: zapfast-bin (güncellemeyi paru yapar)"
else
    have paru || die "paru yok; zapfast-bin AUR'dan kurulacak"
    info "kuruluyor: zapfast-bin (AUR; sudo şifresi istenecek)"
    paru -S --needed --noconfirm --skipreview zapfast-bin
    ok "kuruldu: ZapFast (uygulama menüsünde; terminalden: zapfast)"
fi
