#!/usr/bin/env bash
# mbx (Rust derleme önbelleği): mise ile kurar; fish'te cargo mbx'ten geçer, önbellek erişim zamanını tutar; `mbx doctor` uyarısız
source "$DOTFILES/lib/common.sh"
require fish findmnt

# 0) mise + mbx (mr-boxington) + Rust. --tool-option kendinden sonraki araca (rust) uygulanır:
#    rust = { version = "latest", mr_boxington = true }. İkisi de global config'teyse
#    dokunulmaz; elle sabitlenmiş bir rust sürümü ezilmesin.
if ! have mise; then
    info "kuruluyor: mise (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm mise
fi
global_tools=$(mise ls --global --json 2>/dev/null || echo '{}')
if grep -q '"mr-boxington"' <<<"$global_tools" && grep -q '"rust"' <<<"$global_tools"; then
    ok "mise: rust ve mr-boxington zaten global config'te"
else
    info "mise: rust (mr_boxington) ve mr-boxington kuruluyor"
    mise use --global --tool-option mr_boxington=true rust mr-boxington
fi
mise install --yes   # config'te olup kurulmamış sürümler (yeni makine, elle eklenen satır)
mbx() { command "$(mise which mbx)" "$@"; }   # mise etkin olmayan bu kabukta da çalışsın

# 1) fish: mise'yi conf.d yerine config.fish'in sonunda etkinleştir (nedeni config.fish'te)
link "$DOTFILES/config/fish/config.fish" "$HOME/.config/fish/config.fish"
old="$HOME/.config/fish/conf.d/mise.fish"
if [[ -e $old || -L $old ]]; then
    bak="$BACKUP_DIR/${old#/}"
    mkdir -p "$(dirname "$bak")"
    mv "$old" "$bak"
    warn "kaldırıldı (artık config.fish'te): ${old/#$HOME/\~} -> ${bak/#$HOME/\~}"
fi

# 2) Cargo shim + mise [wrappers.cargo]. mise'nin `mr_boxington = true` seçeneği de cargo'yu
#    mbx'ten geçiriyor ama `mbx doctor` onu tanımıyor; bu kayıt hem doctor'ı hem mise'yi
#    etkinleştirmeyen araçlar için yedek shim'i (~/.local/share/mbx/bin/cargo) sağlar.
if mbx setup --global --status >/dev/null 2>&1; then
    ok "mbx setup zaten kurulu"
else
    mbx setup --global
    ok "mbx setup: shim + mise [wrappers.cargo]"
fi

# 3) Erişim zamanı: /home btrfs'te noatime ile bağlı; mbx "en son ne zaman kullanıldı"
#    temizliğini atime'a göre yapıyor. Tüm /home yerine yalnızca önbelleği relatime ile
#    kendi üstüne bind mount ediyoruz (relatime: dosya başına günde en fazla bir yazma).
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/mbx"
mkdir -p "$CACHE"
if [[ $(findmnt -no OPTIONS --mountpoint "$CACHE" 2>/dev/null) == *relatime* ]]; then
    ok "önbellek relatime ile bağlı: ${CACHE/#$HOME/\~}"
    exit 0
fi
[[ $CACHE != *[[:space:]]* ]] || die "önbellek yolunda boşluk var, fstab satırı yazılamaz: $CACHE"
line="$CACHE $CACHE none bind,relatime 0 0"
info "fstab'a relatime bind mount ekleniyor (sudo şifresi istenecek)"
if ! grep -qsF "$line" /etc/fstab; then
    printf '\n# mbx önbelleği: /home noatime, mbx temizliği için erişim zamanı gerekli (dotfiles/modules/mbx.sh)\n%s\n' "$line" \
        | sudo tee -a /etc/fstab >/dev/null
fi
sudo systemctl daemon-reload
sudo mount "$CACHE"
if [[ $(findmnt -no OPTIONS --mountpoint "$CACHE") == *relatime* ]]; then
    ok "önbellek relatime ile bağlandı: ${CACHE/#$HOME/\~}"
else
    die "bind mount relatime olmadı: $(findmnt -no OPTIONS --mountpoint "$CACHE")"
fi
