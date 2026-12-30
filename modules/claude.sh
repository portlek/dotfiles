#!/usr/bin/env bash
# Claude Code ve Claude Desktop'ın en güncel sürümlerini doğrudan Anthropic'ten kurar/günceller
# isteğe-bağlı: ./install.sh (parametresiz) bunu kurmaz; --claude ya da --all ile kurulur
source "$DOTFILES/lib/common.sh"

# CachyOS deposu ve AUR yeni sürümlerin gerisinde kalabiliyor. Claude Code, Anthropic'in kendi
# kurucusuyla ~/.local altına gelir ve kendini günceller. Claude Desktop'ın Linux sürümü yalnızca
# apt deposunda yayınlanıyor: .deb oradan indirilip pacman paketine çevrilir
# (src/claude-desktop/PKGBUILD). Kendini güncellemez; modülü yeniden çalıştırmak günceller.
APT=https://downloads.claude.ai/claude-desktop/apt/stable
KEY_URL=https://downloads.claude.ai/claude-desktop/key.asc
# Anthropic Claude Code Release Signing <security@anthropic.com>
KEY_FPR=31DDDE24DDFAB679F42D7BD2BAA929FF1A7ECACE
CLAUDE="$HOME/.local/bin/claude"

desktop_version() { pacman -Q claude-desktop 2>/dev/null | cut -d' ' -f2 || true; }

# Kaldırmak (ayarlar ve oturumlar kalır: ~/.claude, ~/.config/Claude):  ./uninstall.sh --claude
if [[ ${REMOVE:-} == 1 ]]; then
    if [[ -e $CLAUDE || -L $CLAUDE || -d $HOME/.local/share/claude ]]; then
        rm -rf "$CLAUDE" "$HOME/.local/share/claude"
        ok "kaldırıldı: Claude Code"
    else
        ok "zaten kurulu değil: Claude Code"
    fi
    if [[ -n $(desktop_version) ]]; then
        info "kaldırılıyor: claude-desktop (sudo şifresi istenecek)"
        sudo pacman -Rns --noconfirm claude-desktop
        ok "kaldırıldı: Claude Desktop"
    else
        ok "zaten kurulu değil: Claude Desktop"
    fi
    exit 0
fi

require curl gpg makepkg vercmp
[[ $(uname -m) == x86_64 ]] || die "yalnızca x86_64 destekleniyor"

work=$(mktemp -d -p "$(mkdir -p "$HOME/.cache" && echo "$HOME/.cache")" dotfiles-claude.XXXXXX)
trap 'rm -rf "$work"' EXIT

# --- Claude Code ---
if [[ -x $CLAUDE ]]; then
    info "Claude Code güncellemesi denetleniyor"
    "$CLAUDE" update
else
    info "kuruluyor: Claude Code"
    curl -fsSL https://claude.ai/install.sh -o "$work/install.sh" || die "Claude Code kurucusu indirilemedi"
    bash "$work/install.sh" latest
fi
[[ -x $CLAUDE ]] || die "Claude Code kurulamadı: $CLAUDE yok"
ok "Claude Code: $("$CLAUDE" --version)"
if pacman -Qq claude-code >/dev/null 2>&1; then
    warn "pacman'in claude-code paketi de kurulu; gereksiz kopyayı sil: sudo pacman -Rns claude-code"
fi

# --- Claude Desktop ---
# Güven zinciri apt'ninki gibi: imzalı Release -> Packages'ın sha256'sı -> .deb'in sha256'sı.
# InRelease kullanılmıyor: içeriği aynı ama satır içi imzasını gpg "BAD" buluyor (2026-12-21),
# ayrık Release.gpg ise geçerli.
info "Claude Desktop'ın son sürümü denetleniyor"
curl -fsSL "$KEY_URL" -o "$work/key.asc" || die "imza anahtarı indirilemedi: $KEY_URL"
curl -fsSL "$APT/dists/stable/Release" -o "$work/Release" || die "apt deposuna ulaşılamadı: $APT"
curl -fsSL "$APT/dists/stable/Release.gpg" -o "$work/Release.gpg" || die "apt deposunun imzası indirilemedi"
curl -fsSL "$APT/dists/stable/main/binary-amd64/Packages" -o "$work/Packages" || die "paket listesi indirilemedi"
mkdir -m 700 "$work/gnupg"
gpg --homedir "$work/gnupg" --batch --quiet --import "$work/key.asc" 2>/dev/null || die "imza anahtarı okunamadı"
gpg --homedir "$work/gnupg" --batch --quiet --status-file "$work/status" \
    --verify "$work/Release.gpg" "$work/Release" 2>/dev/null || die "apt deposunun imzası geçersiz"
grep -q "^\[GNUPG:\] VALIDSIG .*$KEY_FPR\$" "$work/status" || die "apt deposu beklenmeyen bir anahtarla imzalanmış"
want=$(awk '/^SHA256:/ {s=1; next} /^[^ ]/ {s=0} s && $3 == "main/binary-amd64/Packages" {print $1}' "$work/Release")
[[ -n $want && $want == "$(sha256sum "$work/Packages" | cut -d' ' -f1)" ]] || die "paket listesinin sha256'sı tutmuyor"

latest='' file='' sha=''
while read -r v f s; do
    if [[ -z $latest || $(vercmp "$v" "$latest") -gt 0 ]]; then latest=$v file=$f sha=$s; fi
done < <(awk -v RS= -F'\n' '{
    v = f = s = ""; hit = 0
    for (i = 1; i <= NF; i++) {
        if ($i == "Package: claude-desktop") hit = 1
        else if ($i ~ /^Version: /)  v = substr($i, 10)
        else if ($i ~ /^Filename: /) f = substr($i, 11)
        else if ($i ~ /^SHA256: /)   s = substr($i, 9)
    }
    if (hit && v && f && s) print v, f, s
}' "$work/Packages")
[[ -n $latest ]] || die "apt deposunda claude-desktop bulunamadı"

current=$(desktop_version)
if [[ -n $current && $(vercmp "$current" "$latest-1") -ge 0 ]]; then
    ok "Claude Desktop güncel: $current"
    exit 0
fi

info "Claude Desktop $latest indirilip paketleniyor (~200 MB)"
cp "$DOTFILES/src/claude-desktop/PKGBUILD" "$work/"
# Bağımlılıkları pacman -U kurar (-d); paket hemen kurulup silindiği için sıkıştırılmaz
(
    cd "$work"
    export CLAUDE_DESKTOP_VERSION=$latest CLAUDE_DESKTOP_URL="$APT/$file" CLAUDE_DESKTOP_SHA256=$sha
    PKGDEST="$work" SRCDEST="$work" BUILDDIR="$work/build" PKGEXT=.pkg.tar makepkg -d --noconfirm
)
info "kuruluyor: claude-desktop $latest (sudo şifresi istenecek)"
sudo pacman -U --noconfirm "$work/claude-desktop-$latest-1-x86_64.pkg.tar"
ok "Claude Desktop: ${current:-yok} -> $(desktop_version)"
if pgrep -f '^/usr/lib/claude-desktop/claude-desktop' >/dev/null; then
    warn "Claude Desktop açık: yeni sürüm için kapatıp yeniden aç"
fi
