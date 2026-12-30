#!/usr/bin/env bash
# Mikrofondaki cızırtıyı yapay zekâyla temizle (EasyEffects + DeepFilterNet), her mikrofonda çalışır
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# Zincir (config/easyeffects/temiz-mikrofon.json): 80 Hz altını kes → DeepFilterNet → kompresör
# → limiter. EasyEffects penceresinden değiştirilip kaydedilen ayar symlink sayesinde repoya yazılır.
# Yalnızca mikrofon işlenir; hoparlör/kulaklık sesine dokunulmaz.
PRESET=temiz-mikrofon
APP_ID=com.github.wwmm.easyeffects
LINK="$HOME/.local/share/easyeffects/input/$PRESET.json"
AUTOSTART="$HOME/.config/autostart/$APP_ID.desktop"
RC="$HOME/.config/easyeffects/db/easyeffectsrc"
PKGS=(easyeffects deepfilternet-ladspa lsp-plugins-lv2)

running() { pgrep -x easyeffects >/dev/null; }
stop_app() {
    running || return 0
    easyeffects --quit >/dev/null 2>&1 || true
    local _
    for _ in {1..50}; do running || return 0; sleep 0.1; done
    die "EasyEffects kapanmadı; elle kapatıp yeniden dene"
}

# Kaldırmak (EasyEffects'in kendi ayarları ~/.config/easyeffects'te kalır):  ./uninstall.sh --mic-easyeffects
if [[ ${REMOVE:-} == 1 ]]; then
    stop_app
    rm -f "$AUTOSTART"
    [[ ! -L $LINK ]] || rm -f "$LINK"
    installed=()
    for p in "${PKGS[@]}"; do if pacman -Q "$p" >/dev/null 2>&1; then installed+=("$p"); fi; done
    if ((${#installed[@]})); then
        info "kaldırılıyor: ${installed[*]} (sudo şifresi istenecek)"
        sudo pacman -Rns --noconfirm "${installed[@]}"
    fi
    ok "kaldırıldı; uygulamalar mikrofonu yine doğrudan kullanıyor"
    exit 0
fi

missing=()
for p in "${PKGS[@]}"; do pacman -Q "$p" >/dev/null 2>&1 || missing+=("$p"); done
if ((${#missing[@]})); then
    info "kuruluyor: ${missing[*]} (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm "${missing[@]}"
fi

# Çalışırken yazılan ayarı uygulama kapanırken ezer: önce kapat
stop_app
link "$DOTFILES/config/easyeffects/$PRESET.json" "$LINK"

mkdir -p "$(dirname "$RC")" "$(dirname "$AUTOSTART")"
put() { kwriteconfig6 --file "$RC" --group "$1" --key "$2" "$3"; }
put EffectsPipelines processAllOutputs false
put EffectsPipelines processAllInputs true
put Window enableServiceMode true
put Window autostartOnLogin true
# Uygulamanın "girişte başlat" ayarının ürettiği dosyanın aynısı; o ayar kapatılınca silinir
cat > "$AUTOSTART" <<EOD
[Desktop Entry]
Name=Easy Effects
Comment=Easy Effects Service
Exec=easyeffects --hide-window --service-mode
Icon=$APP_ID
StartupNotify=false
Terminal=false
Type=Application
X-KDE-autostart-phase=2
EOD
ok "oturum açılınca arka planda başlar"

setsid -f easyeffects --hide-window --service-mode >/dev/null 2>&1
source_ready() { pactl list short sources 2>/dev/null | grep -q easyeffects_source; }
for _ in {1..100}; do ! source_ready || break; sleep 0.1; done
source_ready || die "EasyEffects başladı ama sanal mikrofon görünmüyor"
easyeffects --load-preset "$PRESET" >/dev/null 2>&1
for _ in {1..30}; do
    [[ $(easyeffects --last-loaded-preset input 2>/dev/null) != *"$PRESET"* ]] || { ok "etkin ayar: $PRESET"; exit 0; }
    sleep 0.1
done
die "$PRESET ayarı yüklenemedi (easyeffects --presets)"
