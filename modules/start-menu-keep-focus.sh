#!/usr/bin/env bash
# Başlat menüsü: yazarken başka bir uygulamanın penceresi açılınca menü kapanmasın
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

ID=start-menu-keep-focus

link "$DOTFILES/kde/kwin/scripts/$ID" "$HOME/.local/share/kwin/scripts/$ID"

kset kwinrc Plugins "${ID}Enabled" true
ok "KWin betiği etkin"

if kwin_running; then
    # Önce eski kopyayı kaldır; reconfigure koruma seviyesini kwinrc'deki değere döndürür.
    # KWin açıldıktan sonraki ilk 20 saniyede betik listesi önbellekten geldiği için start
    # yeni betiği görmeyebilir; bu yüzden betiği yoluyla yükle.
    scripting() { qdbus6 org.kde.KWin /Scripting "org.kde.kwin.Scripting.$1" "${@:2}"; }
    scripting unloadScript "$ID" >/dev/null || true
    qdbus6 org.kde.KWin /KWin reconfigure
    scripting loadScript "$HOME/.local/share/kwin/scripts/$ID/contents/code/main.js" "$ID" >/dev/null
    scripting start
    [[ $(scripting isScriptLoaded "$ID") == true ]] || die "KWin betiği yüklenemedi; oturumu kapatıp aç"
    ok "KWin betiği yüklendi"
fi
