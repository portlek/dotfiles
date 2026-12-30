# Modüllerin ortak yardımcıları. Modül başında:  source "$DOTFILES/lib/common.sh"
set -euo pipefail

: "${DOTFILES:=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
BACKUP_DIR="${BACKUP_DIR:-$HOME/.dotfiles-backup/$(date +%Y%m%d-%H%M%S)}"

info() { printf '  \033[36m•\033[0m %s\n' "$*"; }
ok()   { printf '  \033[32m✓\033[0m %s\n' "$*"; }
warn() { printf '  \033[33m!\033[0m %s\n' "$*"; }
die()  { printf '  \033[31m✗\033[0m %s\n' "$*" >&2; exit 1; }

have() { command -v "$1" >/dev/null 2>&1; }
require() { local c; for c in "$@"; do have "$c" || die "gerekli komut yok: $c"; done; }

# link <repo içindeki kaynak> <hedef>
# Hedefi kaynağa symlink yapar. Hedefte başka bir şey varsa önce
# ~/.dotfiles-backup/<zaman>/ altına (aynı yol yapısıyla) taşır.
link() {
    local src="$1" dst="$2"
    [[ -e $src ]] || die "kaynak yok: $src"
    if [[ -L $dst && "$(readlink -f "$dst")" == "$(readlink -f "$src")" ]]; then
        ok "zaten bağlı: ${dst/#$HOME/\~}"; return 0
    fi
    if [[ -e $dst || -L $dst ]]; then
        local bak="$BACKUP_DIR/${dst#/}"
        mkdir -p "$(dirname "$bak")"
        mv "$dst" "$bak"
        warn "yedeklendi: ${dst/#$HOME/\~} -> ${bak/#$HOME/\~}"
    fi
    mkdir -p "$(dirname "$dst")"
    ln -s "$src" "$dst"
    ok "bağlandı: ${dst/#$HOME/\~}"
}

# build_app <ad>
# src/apps'taki Rust uygulamasını derleyip ~/.local/bin/<ad> olarak kurar. Symlink değildir:
# kaynak değişince modülü yeniden çalıştırmak gerekir.
build_app() {
    local app="$1" pkgs=()
    have cargo || pkgs+=(rust)
    [[ -e /usr/lib/libgtk-3.so ]] || pkgs+=(gtk3)
    if ((${#pkgs[@]})); then
        info "kuruluyor: ${pkgs[*]} (sudo şifresi istenecek)"
        sudo pacman -S --needed --noconfirm "${pkgs[@]}"
    fi
    info "derleniyor: $app"
    cargo build --quiet --release --locked --manifest-path "$DOTFILES/src/apps/Cargo.toml" \
        --target-dir "$DOTFILES/src/apps/target" --bin "$app"
    mkdir -p "$HOME/.local/bin"
    # install hedefi önce siler: eski symlink'in gösterdiği dosyaya yazmaz, çalışan kopyayı bozmaz
    install -m755 "$DOTFILES/src/apps/target/release/$app" "$HOME/.local/bin/$app"
    ok "kuruldu: ~/.local/bin/$app"
}

# KDE ayar dosyasına değer yazar: kset <dosya> <grup> <anahtar> <değer>
kset() { kwriteconfig6 --notify --file "$1" --group "$2" --key "$3" "$4"; }

kwin_running() { have qdbus6 && qdbus6 org.kde.KWin /KWin >/dev/null 2>&1; }

