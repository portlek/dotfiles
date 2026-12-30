#!/usr/bin/env bash
# Discord ve Electron uygulamalarında orta tıkla otomatik kaydırma (tarayıcıdaki gibi)
source "$DOTFILES/lib/common.sh"

# Chromium'da orta tıkla kaydırma Blink'in MiddleClickAutoscroll özelliği: Windows'ta varsayılan
# açık, Linux'ta kapalı. Electron uygulamaları (Discord vb.) bu bayrakla başlarsa açılır.
FLAG=--enable-blink-features=MiddleClickAutoscroll

# Discord: settings.json'daki "chromiumSwitches" bayrağa değer veremiyor (sadece --ad ekliyor),
# o yüzden menü girişi bayrakla başlatır. Başlatıcı (/usr/bin/discord) argümanları Discord'a geçirir.
SYS_DESKTOP=/usr/share/applications/discord.desktop
USER_DESKTOP="$HOME/.local/share/applications/discord.desktop"
if [[ -f $SYS_DESKTOP ]]; then
    # Discord ana pencereyi kendi --enable-blink-features=<liste> ile açıyor (core.asar'da
    # MAIN_WINDOW_BLINK_FEATURES). Chromium aynı bayraktan sadece sonuncusunu okuduğu için bizimki
    # onunkini ezer; Discord'un listesini de bizimkine ekle.
    discord_features=$(grep -aoh 'MAIN_WINDOW_BLINK_FEATURES="[^"]*"' \
        "$HOME"/.config/discord/app-*/modules/discord_desktop_core-*/discord_desktop_core/core.asar 2>/dev/null \
        | tail -1 | cut -d'"' -f2)
    discord_flag="$FLAG,${discord_features:-EnumerateDevices,AudioOutputDevices}"
    mkdir -p "$(dirname "$USER_DESKTOP")"
    # .desktop'ı sistemdekinden üret (paket güncellemesi ~/.local'a dokunmaz), Exec'e bayrağı ekle
    sed "s|^Exec=/usr/bin/discord |Exec=/usr/bin/discord $discord_flag |" "$SYS_DESKTOP" > "$USER_DESKTOP"
    grep -q -- "$discord_flag" "$USER_DESKTOP" || die "Discord menü girişinin Exec satırı beklenen biçimde değil: $SYS_DESKTOP"
    ok "Discord menü girişi bayrakla başlatıyor: ${USER_DESKTOP/#$HOME/\~}"
    have update-desktop-database && update-desktop-database "$(dirname "$USER_DESKTOP")" 2>/dev/null || true
    have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
    if pgrep -x Discord >/dev/null; then
        warn "Discord açık: etkili olması için tepsiden tamamen çıkıp menüden yeniden aç"
    fi
else
    info "Discord kurulu değil, atlandı"
fi

# Arch'ın sistem Electron'unu kullanan uygulamalar (/usr/bin/electronNN sarmalayıcısı)
# ~/.config/electron-flags.conf'taki bayrakları okur (electronNN-flags.conf yoksa).
FLAGS_CONF="${XDG_CONFIG_HOME:-$HOME/.config}/electron-flags.conf"
if grep -qxF -- "$FLAG" "$FLAGS_CONF" 2>/dev/null; then
    ok "zaten var: ${FLAGS_CONF/#$HOME/\~}"
else
    echo "$FLAG" >> "$FLAGS_CONF"
    ok "eklendi: ${FLAGS_CONF/#$HOME/\~} (sistem Electron'unu kullanan uygulamalar)"
fi
