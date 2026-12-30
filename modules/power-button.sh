#!/usr/bin/env bash
# Kasadaki güç tuşu: sormadan, normal (zorlamasız) şekilde bilgisayarı kapatır
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# PowerDevil PowerButtonAction değerleri:
#   0 hiçbir şey, 1 uyku, 2 hazırda beklet, 8 kapat, 16 çıkış ekranını göster, 32 ekranı kilitle
SHUTDOWN=8

# Masaüstünde yalnızca AC profili kullanılır; yine de hepsine yazalım
for profile in AC Battery LowBattery; do
    kwriteconfig6 --notify --file powerdevilrc --group "$profile" --group SuspendAndShutdown \
        --key PowerButtonAction "$SHUTDOWN"
done
ok "güç tuşu → kapat (powerdevilrc)"

# Çalışan PowerDevil yeni ayarı hemen alsın
if have qdbus6 && qdbus6 org.kde.Solid.PowerManagement >/dev/null 2>&1; then
    qdbus6 org.kde.Solid.PowerManagement /org/kde/Solid/PowerManagement refreshStatus >/dev/null \
        && ok "PowerDevil yeniden yüklendi"
fi

# Oturum yokken (giriş ekranında) tuşu systemd-logind yakalar; varsayılanı zaten
# HandlePowerKey=poweroff (normal kapatma). Uzun basış (~4 sn) donanım seviyesinde
# zorla kapatmadır, yazılımla değiştirilemez.
