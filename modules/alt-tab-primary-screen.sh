#!/usr/bin/env bash
# Alt+Tab listesi fare hangi monitördeyse değil, her zaman ana monitörde açılır
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# KWin pencere değiştiriciyi "etkin ekran"da (fare hangi ekrandaysa) açıyor; bunu değiştiren bir ayar yok.
# Bu yüzden KWin'in varsayılan yerleşimi "Küçük Görsel Izgarası"nın (thumbnail_grid) bir kopyasını
# oluşturup içinde etkin ekran yerine ana ekranı (Ekran Ayarları'nda 1. sıradaki) kullanıyoruz.
# Kopya, kurulu KWin'in dosyasından üretilir; KWin güncellemesinden sonra görünüm değişirse modülü yeniden çalıştır.
SRC=/usr/share/kwin/tabbox/thumbnail_grid
ID=thumbnail_grid_primary
DST="$HOME/.local/share/kwin/tabbox/$ID"

[[ -f $SRC/contents/ui/main.qml ]] || die "KWin'in varsayılan Alt+Tab yerleşimi bulunamadı: $SRC"
grep -q 'tabBox\.screenGeometry' "$SRC/contents/ui/main.qml" || die "$SRC beklenen biçimde değil (KWin değişmiş olabilir)"

rm -rf "$DST"
mkdir -p "$DST/contents/ui"
# - tabBox.screenGeometry (etkin ekran) -> tabBox.primaryGeometry
# - primaryGeometry: Workspace.screenOrder[0] (ana ekran); bulunamazsa eski davranış
sed -e 's/tabBox\.screenGeometry/tabBox.primaryGeometry/g' \
    -e '/^    id: tabBox$/a\
\
    // dotfiles (alt-tab-primary-screen): liste her zaman ana ekranda\
    readonly property rect primaryGeometry: {\
        const order = KWin.Workspace.screenOrder;\
        return order \&\& order.length ? order[0].geometry : screenGeometry;\
    }' \
    "$SRC/contents/ui/main.qml" > "$DST/contents/ui/main.qml"
grep -q 'property rect primaryGeometry' "$DST/contents/ui/main.qml" || die "yerleşim dosyası düzenlenemedi"

cat > "$DST/metadata.json" <<EOF
{
    "KPackageStructure": "KWin/WindowSwitcher",
    "KPlugin": {
        "Description": "Thumbnail Grid, always on the primary screen (dotfiles)",
        "Icon": "preferences-system-windows-switcher-thumbnail-grid",
        "Id": "$ID",
        "License": "GPL",
        "Name": "Thumbnail Grid (Primary Screen)",
        "Name[tr]": "Küçük Görsel Izgarası (Ana Ekran)"
    },
    "X-Plasma-API": "declarativeappletscript"
}
EOF
ok "yerleşim oluşturuldu: ${DST/#$HOME/\~}"

kset kwinrc TabBox LayoutName "$ID"
kset kwinrc TabBoxAlternative LayoutName "$ID"
ok "Alt+Tab ve Alt+\` bu yerleşimi kullanıyor"

if kwin_running; then
    qdbus6 org.kde.KWin /KWin reconfigure
    ok "KWin yeniden yüklendi"
fi
