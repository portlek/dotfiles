#!/usr/bin/env bash
# KDE uygulama menüsü (Kickoff): yeni kurulan uygulamalardaki "Yeni!" etiketini kapat
source "$DOTFILES/lib/common.sh"
require qdbus6

qdbus6 org.kde.plasmashell /PlasmaShell >/dev/null 2>&1 \
    || die "plasmashell çalışmıyor; Plasma oturumu içinde çalıştır"

n=$(qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript '
var n = 0;
panels().concat(desktops()).forEach(function (c) {
    c.widgets("org.kde.plasma.kickoff").forEach(function (w) {
        w.currentConfigGroup = ["General"];
        w.writeConfig("highlightNewlyInstalledApps", false);
        w.reloadConfig();
        n++;
    });
});
print(n);')

[[ ${n:-0} -gt 0 ]] || die "Kickoff menüsü bulunamadı"
ok "$n Kickoff menüsünde \"Yeni!\" etiketi kapatıldı"
