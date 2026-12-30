#!/usr/bin/env bash
# dotfiles kurulum betiği
#
#   ./install.sh               tüm modülleri kur (isteğe bağlı olanlar hariç)
#   ./install.sh --all         istisnasız tüm modülleri kur (isteğe bağlı olanlar dahil)
#   ./install.sh kwin-win11-snap ...   sadece seçilen modülleri kur
#   ./install.sh --list        modülleri listele
#   ./install.sh --wallpaper   sadece duvar kâğıtlarını ayarla (wallpapers/monitor_1.png, monitor_2.png, ...)
#   ./install.sh --claude      sadece Claude Code ve Claude Desktop'ı kur/güncelle (isteğe bağlı)
#
# Her modül modules/<ad>.sh dosyasıdır ve kendi bash sürecinde çalışır;
# biri hata verirse diğerleri yine kurulur.
set -euo pipefail

export DOTFILES="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MODULES_DIR="$DOTFILES/modules"

# "# isteğe-bağlı" satırı olan modül parametresiz kurulumda atlanır
optional() { grep -q '^# isteğe-bağlı' "$1"; }

# Modülün 2. satırındaki yorum açıklaması olarak kullanılır
describe() { sed -n '2s/^#[[:space:]]*//p' "$1"; }

list_modules() {
    local f
    for f in "$MODULES_DIR"/*.sh; do
        [[ -e $f ]] || continue
        printf '  %-24s %s%s\n' "$(basename "$f" .sh)" "$(describe "$f")" \
            "$(optional "$f" && echo " [isteğe bağlı]")"
    done
}

usage() {
    sed -n '2,12s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"
    echo "Modüller:"
    list_modules
}

all=0
first="${1:-}"
case "${first,,}" in
    -h|--help) usage; exit 0 ;;
    -l|--list) list_modules; exit 0 ;;
    -a|--all) all=1; set -- ;;
    -w|--wallpaper|--wallpapers) set -- wallpapers ;;
    --claude) set -- claude "${@:2}" ;;
esac

modules=()
if (($#)); then
    modules=("$@")
else
    for f in "$MODULES_DIR"/*.sh; do
        [[ -e $f ]] || continue
        if ((all)) || ! optional "$f"; then modules+=("$(basename "$f" .sh)"); fi
    done
fi

failed=()
for m in "${modules[@]}"; do
    f="$MODULES_DIR/$m.sh"
    printf '\n\033[1;34m==> %s\033[0m\n' "$m"
    if [[ ! -f $f ]]; then
        printf '\033[1;31m  bilinmeyen modül: %s\033[0m\n' "$m"
        failed+=("$m"); continue
    fi
    bash "$f" || failed+=("$m")
done

echo
if ((${#failed[@]})); then
    printf '\033[1;31mBaşarısız: %s\033[0m\n' "${failed[*]}"
    exit 1
fi
printf '\033[1;32mHepsi tamam.\033[0m\n'
