#!/usr/bin/env bash
# KDE/KWin: Windows 11 gibi Meta+Up / Meta+Down (döşe, büyüt, küçült)
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

ID=win11-snap-up

link "$DOTFILES/kde/kwin/scripts/$ID" "$HOME/.local/share/kwin/scripts/$ID"

kset kwinrc Plugins "${ID}Enabled" true
ok "KWin betiği etkin"

# Plasma'nın kendi Meta+Up / Meta+Down atamalarını kaldırıp betiğe ver
# (biçim: etkin,varsayılan,açıklama)
kset kglobalshortcutsrc kwin "Window Quick Tile Top"    "none,Meta+Up,Quick Tile Window to the Top"
kset kglobalshortcutsrc kwin "Window Quick Tile Bottom" "none,Meta+Down,Quick Tile Window to the Bottom"
kset kglobalshortcutsrc kwin "Win11 Snap Up"   "Meta+Up,none,Win11 Snap: Yukarı (uzat / büyüt)"
kset kglobalshortcutsrc kwin "Win11 Snap Down" "Meta+Down,none,Win11 Snap: Aşağı (eski boyut / küçült)"
ok "kısayollar yazıldı"

if kwin_running; then
    qdbus6 org.kde.KWin /KWin reconfigure
    qdbus6 org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript "$ID" >/dev/null || true
    qdbus6 org.kde.KWin /Scripting org.kde.kwin.Scripting.start
    ok "KWin yeniden yüklendi"
    info "Kısayollar çalışmazsa oturumu kapatıp aç ya da Sistem Ayarları > Kısayollar > KWin'den kontrol et"
fi
