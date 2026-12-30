#!/usr/bin/env bash
# Chromium/Electron uygulamalarında, Spotify, Steam ve Floorp'ta orta tıkla otomatik kaydırma (Windows'taki gibi)
source "$DOTFILES/lib/common.sh"

# Chromium'da orta tıkla kaydırma Blink'in MiddleClickAutoscroll özelliği: Windows'ta varsayılan
# açık, Linux'ta kapalı. middleclick-autoscroll (AUR) kurulu Chromium/Electron uygulamalarını bulup
# bu bayrakla başlatır, Floorp'ta general.autoScroll'u açar. Yalnızca $HOME altına yazar; systemd
# kullanıcı birimi (middleclick-autoscroll.path) sonradan kurulan uygulamaları da ekler.
# Qt/KDE ve WebKitGTK uygulamalarında böyle bir özellik yok.
PKG=middleclick-autoscroll
FLAG=--enable-blink-features=MiddleClickAutoscroll
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/$PKG/config"
SPOTIFY_CONF="${XDG_CONFIG_HOME:-$HOME/.config}/spotify-launcher.conf"
SYS_DESKTOP=/usr/share/applications/discord.desktop
USER_DESKTOP="$HOME/.local/share/applications/discord.desktop"

refresh_menu() {
    have update-desktop-database && update-desktop-database "$(dirname "$USER_DESKTOP")" 2>/dev/null || true
    have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
}

# Kaldırmak (değiştirilen menü girişleri ve ayarlar eski hâline döner):
#   ./uninstall.sh --middle-click-autoscroll
if [[ ${REMOVE:-} == 1 ]]; then
    if have "$PKG"; then
        "$PKG" disable
        info "kaldırılıyor: $PKG (sudo şifresi istenecek)"
        sudo pacman -Rns --noconfirm "$PKG"
        ok "kaldırıldı: $PKG"
    else
        ok "zaten kurulu değil: $PKG"
    fi
    rm -f "$CONF"
    # 1.7.2, ikinci çalıştırmada kendi yazdığı spotify-launcher.conf'u "özgün" sayıp yedekliyor ve
    # disable onu geri koyuyor. İçinde bizim bayraktan başka bir şey yoksa sil.
    if [[ -f $SPOTIFY_CONF && $(<"$SPOTIFY_CONF") == "[spotify]"$'\n'"extra_arguments = [\"$FLAG\"]" ]]; then
        rm -f "$SPOTIFY_CONF"
    fi
    if grep -qs -- "$FLAG" "$USER_DESKTOP"; then
        rm -f "$USER_DESKTOP"
        ok "Discord menü girişi eski hâline döndü"
    fi
    refresh_menu
    exit 0
fi

if ! have "$PKG"; then
    have paru || die "paru yok; $PKG AUR'dan kurulacak"
    info "kuruluyor: $PKG (AUR; sudo şifresi istenecek)"
    paru -S --needed --noconfirm --skipreview "$PKG"
fi

# setconf <anahtar> <değer>: paketin ayar dosyasında satırı değiştirir, yoksa ekler
setconf() {
    mkdir -p "$(dirname "$CONF")"
    touch "$CONF"
    if grep -q "^$1=" "$CONF"; then sed -i "s|^$1=.*|$1=$2|" "$CONF"; else echo "$1=$2" >> "$CONF"; fi
}
# Orta tıkla yapıştırmayı no-middle-click-paste modülü kapatıyor. Paket de kapatırsa,
# kaldırılırken geri açar.
setconf DisablePaste no
# Discord'u aşağıda biz hallediyoruz. Diğer atlananlar (paketin menüsünden kapatılanlar) korunur.
skip=$(sed -n 's/^Skip=//p' "$CONF")
[[ " $skip " == *" discord "* ]] || setconf Skip "${skip:+$skip }discord"

# Discord ana pencereyi kendi --enable-blink-features=<liste> ile açıyor (core.asar'da
# MAIN_WINDOW_BLINK_FEATURES). Chromium aynı bayraktan sadece sonuncusunu okuduğu için bizimki
# onunkini ezer; Discord'un listesini de bizimkine ekle (paket bunu yapmıyor).
# settings.json'daki "chromiumSwitches" bayrağa değer veremiyor (sadece --ad ekliyor), o yüzden
# menü girişi bayrakla başlatır. Başlatıcı (/usr/bin/discord) argümanları Discord'a geçirir.
if [[ -f $SYS_DESKTOP ]]; then
    discord_features=$(grep -aoh 'MAIN_WINDOW_BLINK_FEATURES="[^"]*"' \
        "$HOME"/.config/discord/app-*/modules/discord_desktop_core-*/discord_desktop_core/core.asar 2>/dev/null \
        | tail -1 | cut -d'"' -f2 || true)
    discord_flag="$FLAG,${discord_features:-EnumerateDevices,AudioOutputDevices}"
    mkdir -p "$(dirname "$USER_DESKTOP")"
    # .desktop'ı sistemdekinden üret (paket güncellemesi ~/.local'a dokunmaz), Exec'e bayrağı ekle
    sed "s|^Exec=/usr/bin/discord |Exec=/usr/bin/discord $discord_flag |" "$SYS_DESKTOP" > "$USER_DESKTOP"
    grep -q -- "$discord_flag" "$USER_DESKTOP" || die "Discord menü girişinin Exec satırı beklenen biçimde değil: $SYS_DESKTOP"
    ok "Discord menü girişi bayrakla başlatıyor: ${USER_DESKTOP/#$HOME/\~}"
else
    info "Discord kurulu değil, atlandı"
fi

"$PKG" enable
"$PKG" list
refresh_menu
info "açık uygulamalarda etkili olması için onları (tepsidekileri de) tamamen kapatıp menüden yeniden aç"
info "bir uygulamada kapatmak: $PKG komutunun menüsünde 3"
