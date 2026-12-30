#!/usr/bin/env bash
# NumLock açılışta her zaman açık (KDE oturumu ve giriş ekranı)
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# kcminputrc [Keyboard] NumLock değerleri: 0 aç, 1 kapat, 2 dokunma
ON=0

# Kendi oturumumuz: KWin oturum başında bu ayarı okuyup NumLock'u yakar
kset kcminputrc Keyboard NumLock "$ON"
ok "oturum: NumLock açık (kcminputrc)"

# Giriş ekranı (Plasma Login Manager) kendi kullanıcısıyla ayrı bir KWin çalıştırır;
# çıkış yapınca / autologin kapalıyken o ekranda da NumLock açık gelsin
GREETER=plasmalogin
if getent passwd "$GREETER" >/dev/null; then
    ghome=$(getent passwd "$GREETER" | cut -d: -f6)
    info "giriş ekranı ayarı yazılıyor (sudo şifresi istenebilir)"
    if sudo install -d -o "$GREETER" -g "$GREETER" "$ghome/.config" \
        && sudo -u "$GREETER" kwriteconfig6 --file "$ghome/.config/kcminputrc" \
            --group Keyboard --key NumLock "$ON"; then
        ok "giriş ekranı: NumLock açık ($ghome/.config/kcminputrc)"
    else
        warn "giriş ekranı ayarlanamadı (sudo yok?) — oturum ayarı yine geçerli"
    fi
fi
