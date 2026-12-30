#!/usr/bin/env bash
# Ses Mikseri: kulaklık, mikrofon, uygulama sesleri ve ses profili tek pencerede; masaüstü kısayoluyla
source "$DOTFILES/lib/common.sh"

BIN="$HOME/.local/bin/sound-mixer"
APP_DESKTOP="$HOME/.local/share/applications/sound-mixer.desktop"
DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || echo "$HOME/Desktop")"

refresh_menu() {
    have update-desktop-database && update-desktop-database "$(dirname "$APP_DESKTOP")" 2>/dev/null || true
    have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
}

# Kaldırmak:  ./uninstall.sh --sound-mixer
if [[ ${REMOVE:-} == 1 ]]; then
    rm -f "$BIN" "$APP_DESKTOP" "$DESKTOP_DIR/sound-mixer.desktop"
    refresh_menu
    ok "kaldırıldı: Ses Mikseri (ses ayarları olduğu gibi kaldı)"
    exit 0
fi

pkgs=()
have pactl || pkgs+=(libpulse)
have amixer || pkgs+=(alsa-utils)
if ((${#pkgs[@]})); then
    info "kuruluyor: ${pkgs[*]} (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm "${pkgs[@]}"
fi

build_app sound-mixer

# .desktop dosyasında ~ / $HOME açılmadığı için symlink yerine üretiliyor.
mkdir -p "$(dirname "$APP_DESKTOP")"
cat > "$APP_DESKTOP" <<EOD
[Desktop Entry]
Type=Application
Name=Ses Mikseri
Comment=Kulaklık, mikrofon ve uygulama sesleri
Exec=${BIN}
Icon=multimedia-volume-control
Terminal=false
Categories=AudioVideo;Audio;Mixer;
Keywords=ses;mikser;mikrofon;kulaklık;volume;mixer;
EOD
ok "menü girişi yazıldı: ${APP_DESKTOP/#$HOME/\~}"

# Plasma masaüstündeki .desktop dosyasını çalıştırılabilirse güvenilir sayar.
mkdir -p "$DESKTOP_DIR"
install -m755 "$APP_DESKTOP" "$DESKTOP_DIR/sound-mixer.desktop"
ok "masaüstü kısayolu: ${DESKTOP_DIR/#$HOME/\~}/sound-mixer.desktop"

refresh_menu
