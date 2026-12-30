#!/usr/bin/env bash
# dotfiles kaldırma betiği
#
#   ./uninstall.sh --<modül>   modülü ve sistemde bıraktığı her şeyi kaldır
#   ./uninstall.sh --list      kaldırılabilen modülleri listele
#
# Modülü REMOVE=1 ile çalıştırır; kaldırma adımları modules/<ad>.sh içindedir.
# Repodaki dosyalara dokunmaz: ./install.sh <ad> ile yeniden kurulabilir.
set -euo pipefail

export DOTFILES="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MODULES_DIR="$DOTFILES/modules"

removable() { grep -qs '\${REMOVE:-}' "$MODULES_DIR/$1.sh"; }

list_modules() {
    local f m
    for f in "$MODULES_DIR"/*.sh; do
        m=$(basename "$f" .sh)
        if removable "$m"; then printf '  --%s\n' "$m"; fi
    done
}

case "${1:-}" in
    ""|-h|--help) sed -n '2,8s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"; echo "Kaldırılabilen modüller:"; list_modules; exit 0 ;;
    -l|--list) list_modules; exit 0 ;;
esac

# Önce hepsini denetle: yanlış yazılan bir ad yüzünden iş yarıda kalmasın
for arg in "$@"; do
    m="${arg#--}"
    if [[ ! -f $MODULES_DIR/$m.sh ]]; then
        printf '\033[1;31mbilinmeyen modül: %s\033[0m\n' "$m" >&2; exit 1
    elif ! removable "$m"; then
        printf '\033[1;31m%s kaldırmayı desteklemiyor\033[0m\n' "$m" >&2; exit 1
    fi
done
for arg in "$@"; do
    m="${arg#--}"
    printf '\n\033[1;34m==> %s kaldırılıyor\033[0m\n' "$m"
    REMOVE=1 bash "$MODULES_DIR/$m.sh"
done
