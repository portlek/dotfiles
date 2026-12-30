#!/usr/bin/env bash
# Snapshot'lar: snapper anlık görüntülerini listeleyip silen basit uygulama; masaüstü kısayoluyla
source "$DOTFILES/lib/common.sh"

BIN="$HOME/.local/bin/snapshots"
APP_DESKTOP="$HOME/.local/share/applications/snapshots.desktop"
DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || echo "$HOME/Desktop")"

if ! have snapper; then
    info "kuruluyor: snapper (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm snapper
fi

# Uygulama snapper'ı kullanıcı olarak çalıştırır. snapperd, yapılandırmanın ALLOW_USERS
# listesindeki kullanıcıya şifre sormadan listeleme / oluşturma / silme izni verir.
# SYNC_ACL'ye dokunulmaz: snapshot'ların içindeki dosyalar yine yalnızca root'a açık.
configs=$(sed -n 's/^SNAPPER_CONFIGS="\(.*\)"/\1/p' /etc/conf.d/snapper 2>/dev/null || true)
[[ -n $configs ]] || warn "snapper yapılandırması yok; uygulama boş liste gösterir"
for cfg in $configs; do
    file="/etc/snapper/configs/$cfg"
    current=$(sed -n 's/^ALLOW_USERS="\(.*\)"/\1/p' "$file" 2>/dev/null || true)
    if [[ " $current " == *" $USER "* ]]; then
        ok "snapper $cfg: $USER zaten izinli"
        continue
    fi
    info "snapper $cfg: $USER'a izin veriliyor (sudo şifresi istenecek)"
    sudo snapper -c "$cfg" set-config "ALLOW_USERS=${current:+$current }$USER"
    ok "snapper $cfg: ALLOW_USERS=${current:+$current }$USER"
done

build_app snapshots

# .desktop dosyasında ~ / $HOME açılmadığı için symlink yerine üretiliyor.
mkdir -p "$(dirname "$APP_DESKTOP")"
cat > "$APP_DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Snapshot'lar
Comment=Snapper anlık görüntülerini listele ve sil
Exec=${BIN}
Icon=btrfs-assistant
Terminal=false
Categories=System;
Keywords=snapper;snapshot;btrfs;anlık görüntü;yedek;
EOF
ok "menü girişi yazıldı: ${APP_DESKTOP/#$HOME/\~}"

# Plasma masaüstündeki .desktop dosyasını çalıştırılabilirse güvenilir sayar.
mkdir -p "$DESKTOP_DIR"
install -m755 "$APP_DESKTOP" "$DESKTOP_DIR/snapshots.desktop"
ok "masaüstü kısayolu: ${DESKTOP_DIR/#$HOME/\~}/snapshots.desktop"

have update-desktop-database && update-desktop-database "$(dirname "$APP_DESKTOP")" 2>/dev/null || true
have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
