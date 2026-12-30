#!/usr/bin/env bash
# Claude Desktop oturum açılışında kendiliğinden açılmasın (KDE oturum geri yüklemesi)
source "$DOTFILES/lib/common.sh"

# Claude autostart'ta yok; onu Plasma'nın Wayland oturum geri yüklemesi
# (plasma-fallback-session-restore) açıyor: kapanışta açık olan uygulamaları
# ~/.local/state/plasmasessionrestorestaterc'ye yazıp girişte yeniden başlatıyor.
# Uygulama bazında hariç tutma ayarı yok (ksmserverrc excludeApps'e bakmıyor),
# ama autostart'ta aynı ada sahip bir giriş varsa "already started by autostart"
# diyerek atlıyor. Hidden=true girişi ise autostart da çalıştırmıyor.
# Sonuç: Claude ne geri yüklenir ne autostart ile açılır; diğer uygulamalar
# geri yüklenmeye devam eder.
# Girdi Sistem Ayarları → Otomatik Başlat'ta devre dışı olarak görünür;
# silinirse ya da etkinleştirilirse Claude yine girişte açılır.
f="$HOME/.config/autostart/com.anthropic.Claude.desktop"
mkdir -p "$(dirname "$f")"
cat > "$f" <<'EOF'
[Desktop Entry]
Type=Application
Name=Claude (girişte açılmasın — silme, etkinleştirme)
Comment=dotfiles/no-claude-autostart: KDE oturum geri yüklemesinin Claude'u açmasını engeller
Exec=claude-desktop
Icon=claude-desktop
Hidden=true
EOF
ok "Claude oturum geri yüklemesinden çıkarıldı (${f/#$HOME/\~})"
