#!/usr/bin/env bash
# Autoclicker: tepside çalışan, ayar pencereli otomatik tıklayıcı (varsayılan Ctrl+1 sol, Ctrl+2 sağ tık, 10/s); masaüstü kısayoluyla
source "$DOTFILES/lib/common.sh"

# Hız, kısayollar ve mod uygulamanın ayar penceresinden değişir (~/.config/autoclicker/config.json).
BIN="$HOME/.local/bin/autoclicker"
APP_DESKTOP="$HOME/.local/share/applications/autoclicker.desktop"
DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || echo "$HOME/Desktop")"
RULE=/etc/udev/rules.d/70-autoclicker.rules
OLD_UNIT=/etc/systemd/system/autoclicker.service

# Eski sürüm root systemd servisiydi; ikisi birlikte çalışırsa her tık iki kez gider.
if [[ -e $OLD_UNIT ]]; then
    info "eski systemd servisi kaldırılıyor"
    sudo systemctl disable --now autoclicker.service 2>/dev/null || true
    sudo rm -f "$OLD_UNIT" /usr/local/bin/autoclicker
    sudo systemctl daemon-reload
    ok "eski servis kaldırıldı"
fi

# Uygulama kullanıcı olarak çalışır: oturumu açık kullanıcıya klavyeleri okuma
# ve /dev/uinput izni (uaccess ACL'si) verilir. Not: bu, kullanıcının her
# sürecinin klavyeleri okuyabilmesi demektir (input grubuna girmekle aynı etki).
info "udev kuralı yazılıyor (sudo şifresi istenecek)"
sudo tee "$RULE" >/dev/null <<'EOF'
# dotfiles/modules/autoclicker.sh: oturumdaki kullanıcı klavyeleri okuyabilsin, sanal fare oluşturabilsin
SUBSYSTEM=="input", KERNEL=="event*", ENV{ID_INPUT_KEYBOARD}=="1", TAG+="uaccess"
KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"
EOF
sudo udevadm control --reload
sudo udevadm trigger --action=change --subsystem-match=input --property-match=ID_INPUT_KEYBOARD=1
sudo udevadm trigger --action=change --subsystem-match=misc --sysname-match=uinput
sudo udevadm settle
ok "udev kuralı: $RULE"

build_app autoclicker

# .desktop dosyasında ~ / $HOME açılmadığı için symlink yerine üretiliyor.
mkdir -p "$(dirname "$APP_DESKTOP")"
cat > "$APP_DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Autoclicker
Comment=Kısayolla otomatik sol / sağ tık; tepside çalışır
Exec=${BIN}
Icon=input-mouse
Terminal=false
Categories=Utility;
Keywords=click;clicker;tıklama;
EOF
ok "menü girişi yazıldı: ${APP_DESKTOP/#$HOME/\~}"

# Plasma masaüstündeki .desktop dosyasını çalıştırılabilirse güvenilir sayar.
mkdir -p "$DESKTOP_DIR"
install -m755 "$APP_DESKTOP" "$DESKTOP_DIR/autoclicker.desktop"
ok "masaüstü kısayolu: ${DESKTOP_DIR/#$HOME/\~}/autoclicker.desktop"

have update-desktop-database && update-desktop-database "$(dirname "$APP_DESKTOP")" 2>/dev/null || true
have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true

acl="$(getfacl -p /dev/input/event* 2>/dev/null || true)"
if [[ $acl == *"user:$USER:r"* ]]; then
    ok "klavye izni tamam; masaüstündeki Autoclicker'a çift tıkla (ayarlar pencerede, çıkış tepside)"
else
    warn "klavye izni henüz görünmüyor; oturumu kapatıp açınca gelir"
fi
