#!/usr/bin/env bash
# Spotify'ı (spotify-launcher) kurar/günceller, SpotX-Bash ile reklamsız yapar
source "$DOTFILES/lib/common.sh"

# spotify-launcher (Arch extra) Spotify'ın .deb'ini kullanıcı dizinine indirir; sudo gerekmez.
# Spotify açılırken kendiliğinden güncellenirse SpotX yaması silinir. Bu yüzden menü girişi
# --skip-update ile başlatır; güncellemeyi bu modül yapar ve hemen ardından yeniden yamalar.
SPOTX_URL=https://raw.githubusercontent.com/SpotX-Official/SpotX-Bash/main/spotx.sh
SPOTIFY_DIR="$HOME/.local/share/spotify-launcher/install/usr/share/spotify"
LAUNCHER_STATE="$HOME/.local/share/spotify-launcher/state.json"
SYS_DESKTOP=/usr/share/applications/spotify-launcher.desktop
USER_DESKTOP="$HOME/.local/share/applications/spotify-launcher.desktop"
# Son uygulanan SpotX betiğinin sha256'sı ve bayrakları
STATE="${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles/spotx"

refresh_menu() {
    have update-desktop-database && update-desktop-database "$(dirname "$USER_DESKTOP")" 2>/dev/null || true
    have kbuildsycoca6 && kbuildsycoca6 >/dev/null 2>&1 || true
}

fetch_spotx() {
    SPOTX=$(mktemp --suffix=-spotx.sh)
    trap 'rm -f "$SPOTX"' EXIT
    curl -fsSL "$SPOTX_URL" -o "$SPOTX" || die "SpotX-Bash indirilemedi: $SPOTX_URL"
}

client_version() { sed -n 's/.*"version":"\([^"]*\)".*/\1/p' "$LAUNCHER_STATE" 2>/dev/null || true; }

# Kaldırmak (SpotX yamasını geri alır, Spotify'ın kendi güncellemesini geri açar; Spotify kalır):
#   ./uninstall.sh --spotify
if [[ ${REMOVE:-} == 1 ]]; then
    if [[ -f $SPOTIFY_DIR/Apps/xpui.bak ]]; then
        require curl
        fetch_spotx
        info "SpotX kaldırılıyor (Spotify açıksa kapatılır)"
        bash "$SPOTX" --noninteractive --uninstall -P "$SPOTIFY_DIR"
        ok "SpotX kaldırıldı"
    else
        ok "SpotX zaten kurulu değil"
    fi
    rm -f "$STATE"
    if [[ -f $USER_DESKTOP ]]; then
        rm -f "$USER_DESKTOP"
        refresh_menu
        ok "menü girişi eski hâline döndü (Spotify açılırken yine kendini günceller)"
    fi
    exit 0
fi

require curl

if pacman -Qq spotify-launcher >/dev/null 2>&1; then
    ok "zaten kurulu: spotify-launcher"
else
    info "kuruluyor: spotify-launcher (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm spotify-launcher
    ok "kuruldu: spotify-launcher"
fi

# Menü girişi ve spotify:// bağlantıları güncellemeyi atlayarak açsın
[[ -f $SYS_DESKTOP ]] || die "menü girişi yok: $SYS_DESKTOP"
mkdir -p "$(dirname "$USER_DESKTOP")"
sed 's|^Exec=spotify-launcher |Exec=spotify-launcher --skip-update |' "$SYS_DESKTOP" > "$USER_DESKTOP"
grep -q '^Exec=spotify-launcher --skip-update ' "$USER_DESKTOP" \
    || die "spotify-launcher menü girişinin Exec satırı beklenen biçimde değil: $SYS_DESKTOP"
refresh_menu
ok "menü girişi Spotify'ı güncellemeden açıyor: ${USER_DESKTOP/#$HOME/\~}"

was_running=$(pgrep -f "^$SPOTIFY_DIR/spotify" >/dev/null && echo 1 || true)

before=$(client_version)
info "Spotify güncellemesi denetleniyor"
spotify-launcher --check-update --no-exec
after=$(client_version)
[[ -n $after && -f $SPOTIFY_DIR/Apps/xpui.spa ]] || die "Spotify indirilemedi: $SPOTIFY_DIR"
if [[ $before == "$after" ]]; then
    ok "Spotify güncel: ${after#*:}"
else
    ok "Spotify güncellendi: ${before:-yok} -> ${after#*:}"
fi

# Bayraklar SPOTX_FLAGS ile verilir (ör. Premium için -p) ve sonraki çalıştırmalarda hatırlanır
fetch_spotx
[[ -f $STATE ]] && read -r old_hash old_flags < "$STATE" || true
flags="${SPOTX_FLAGS-${old_flags:-}}"
hash=$(sha256sum "$SPOTX" | cut -d' ' -f1)

# SpotX betiği ya da bayraklar değiştiyse -f: yedekten geri yükleyip en son yamayla yeniden yamalar.
# Değişmediyse SpotX kendisi bakar: yamalıysa dokunmaz, Spotify güncellendiyse yeniden yamalar.
force=
[[ $hash == "${old_hash:-}" && $flags == "${old_flags:-}" ]] || force=-f
info "SpotX-Bash çalıştırılıyor${flags:+ ($flags)}${force:+; yeni sürüm/bayrak, yeniden yamalanacak}"
# shellcheck disable=SC2086 # flags bilerek bölünür
bash "$SPOTX" --noninteractive $force $flags -P "$SPOTIFY_DIR"

mkdir -p "$(dirname "$STATE")"
printf '%s %s\n' "$hash" "$flags" > "$STATE"
ok "SpotX uygulandı"

if [[ -n $was_running ]] && ! pgrep -f "^$SPOTIFY_DIR/spotify" >/dev/null; then
    warn "Spotify yamalanırken kapatıldı; menüden yeniden aç"
elif [[ -n $was_running && $before != "$after" ]]; then
    warn "Spotify açık ve güncellendi: yeni sürüm için kapatıp yeniden aç"
fi
