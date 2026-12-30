#!/usr/bin/env bash
# Analog Stereo Duplex ve Pro Audio profillerinde ses seviyesi birbirine karışmasın (yazılımsal ses)
source "$DOTFILES/lib/common.sh"
require amixer systemctl wpctl

# Mikrofon donanım kazancı (boost, kademe başına +10 dB): 0..3, ilk kurulumda 1: üstü
# cızırtıyı da büyütür. Ses az geliyorsa Ses Mikseri'nden (sound-mixer) ya da
# MIC_BOOST=2 ./install.sh soft-volume ile yükselt. Sonraki çalıştırmalar MIC_BOOST verilmedikçe
# seçilen değere dokunmaz.
# Kaldırmak (ses yine donanım mikserinden ayarlanır):  ./uninstall.sh --soft-volume
CONF="$HOME/.config/wireplumber/wireplumber.conf.d/50-soft-volume.conf"
MIC_BOOST="${MIC_BOOST:-}"
[[ -n $MIC_BOOST || -L $CONF ]] || MIC_BOOST=1

restart_wireplumber() {
    systemctl --user restart wireplumber.service
    local _
    for _ in {1..50}; do
        wpctl get-volume @DEFAULT_AUDIO_SINK@ >/dev/null 2>&1 && return 0
        sleep 0.1
    done
    warn "WirePlumber yeniden başladı ama ses çıkışı görünmüyor (wpctl status)"
}

if [[ ${REMOVE:-} == 1 ]]; then
    if [[ -L $CONF ]]; then
        rm -f "$CONF"
        restart_wireplumber
        ok "kaldırıldı; Duplex profili yine donanım mikserini kullanıyor"
    else
        ok "zaten kurulu değil"
    fi
    exit 0
fi

[[ $MIC_BOOST =~ ^[0-3]?$ ]] || die "MIC_BOOST 0..3 olmalı: $MIC_BOOST"

# Önce yazılımsal sese geç, sonra donanımı aç: tersi olursa ses bir an sonuna kadar açılır
link "$DOTFILES/config/wireplumber/soft-volume.conf" "$CONF"
restart_wireplumber

# Donanım seviyeleri artık hiçbir profilde değişmez; 0 dB'de sabitle.
# Kapanışta alsa-restore.service kaydeder, açılışta geri yükler.
found=0
for dev in /sys/class/sound/card*; do
    [[ $(readlink -f "$dev/device") == */pci*/* && $(readlink -f "$dev/device") != */usb* ]] || continue
    c=${dev##*card}
    controls=$(amixer -c "$c" scontrols 2>/dev/null) || continue
    [[ $controls == *"'Master'"* ]] || continue   # HDMI kartlarında donanım sesi yok
    set_ctl() { [[ $controls != *"'$1',0"* ]] || amixer -q -c "$c" sset "$@"; }
    # Kulaklık takılınca hoparlör/arka çıkışı sürücü kendisi susturur (Auto-Mute)
    for ctl in Master Front Headphone Speaker; do set_ctl "$ctl" 100% unmute; done
    set_ctl PCM 100%
    set_ctl Capture 100% cap
    if [[ -n $MIC_BOOST ]]; then
        for ctl in "Front Mic Boost" "Rear Mic Boost" "Mic Boost"; do set_ctl "$ctl" "$MIC_BOOST"; done
    fi
    ok "$(<"$dev/id") (kart $c): donanım sesi sabit, mikrofon boost ${MIC_BOOST:-değişmedi}"
    found=1
done
((found)) || warn "donanım mikseri olan dahili ses kartı bulunamadı"
