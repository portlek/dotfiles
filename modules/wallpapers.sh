#!/usr/bin/env bash
# Duvar kâğıdı: wallpapers/monitor_1.png ana monitöre, monitor_2.png ikinciye, ... (kısaca: --wallpaper)
source "$DOTFILES/lib/common.sh"
require qdbus6

qdbus6 org.kde.plasmashell /PlasmaShell >/dev/null 2>&1 \
    || die "plasmashell çalışmıyor; Plasma oturumu içinde çalıştır"

# Monitör numarası -> görsel
images="" seen=" "
for f in "$DOTFILES"/wallpapers/monitor_*; do
    [[ ${f##*/} =~ ^monitor_([1-9][0-9]*)\.(png|jpg|jpeg|webp)$ ]] || continue
    i=${BASH_REMATCH[1]}
    [[ $seen != *" $i "* ]] || die "monitor_$i için birden fazla görsel var; birini sil"
    seen+="$i "
    images+="$i: \"file://$f\","
done
[[ -n $images ]] || die "wallpapers/ içinde monitor_<numara>.png yok"

# Plasma'nın ekran numarası Ekran Ayarları'ndaki sıradır (0 = ana monitör).
# FillMode 2: oranı koruyarak ekranı doldur, taşanı kırp.
out=$(qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
var images = {$images};
desktops().forEach(function (d) {
    if (d.screen < 0) return;
    var n = d.screen + 1, g = screenGeometry(d.screen), image = images[n];
    if (image) {
        d.wallpaperPlugin = 'org.kde.image';
        d.currentConfigGroup = ['Wallpaper', 'org.kde.image', 'General'];
        d.writeConfig('Image', image);
        d.writeConfig('FillMode', 2);
        d.reloadConfig();
    }
    print(n + '|' + g.width + 'x' + g.height + '|' + (image || '') + '\n');
});")

n=0
while IFS='|' read -r i size image; do
    [[ -n $i ]] || continue
    if [[ -n $image ]]; then
        ok "monitör $i ($size): ${image##*/}"; n=$((n + 1))
    else
        warn "monitör $i ($size): monitor_$i.png yok, dokunulmadı"
    fi
done < <(sort -n <<<"$out")
((n)) || die "hiçbir monitörün duvar kâğıdı değişmedi"
