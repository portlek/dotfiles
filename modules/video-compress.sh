#!/usr/bin/env bash
# Dolphin sağ tık "Video Sıkıştır": seçili videoları ffmpeg ile sıkıştırır, yanına <ad>-compressed kopyasını yazar
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

BIN="$HOME/.local/bin/video-compress"
MENU="$HOME/.local/share/kio/servicemenus/video-compress.desktop"

have ffmpeg || { info "kuruluyor: ffmpeg (sudo şifresi istenecek)"; sudo pacman -S --needed --noconfirm ffmpeg; }

link "$DOTFILES/bin/video-compress" "$BIN"

# Dolphin'in PATH'inde ~/.local/bin olmayabilir; Exec tam yolu kullansın diye dosya üretiliyor.
# Yerel servis menüleri çalıştırılabilir olmalı.
mkdir -p "$(dirname "$MENU")"
cat > "$MENU" <<EOF
[Desktop Entry]
Type=Service
ServiceTypes=KonqPopupMenu/Plugin
MimeType=video/*;video/mp2t;video/3gpp;
Actions=compress
# "Eylemler" alt menüsüne değil, doğrudan sağ tık menüsüne koy
X-KDE-Priority=TopLevel

[Desktop Action compress]
Name=Compress Video
Name[tr]=Video Sıkıştır
Icon=video-x-generic
Exec=${BIN} --window %F
EOF
chmod 755 "$MENU"
ok "sağ tık menüsü: ${MENU/#$HOME/\~}"

have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
