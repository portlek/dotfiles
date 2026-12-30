#!/usr/bin/env bash
# Fare ivmesi Windows'taki "İşaretçi hassasiyetini artır" ile birebir aynı (winaccel servisi)
source "$DOTFILES/lib/common.sh"
require gcc kwriteconfig6 udevadm systemctl

# Windows'taki imleç hızı kaydırıcısı: 1..20, varsayılan 10 (orta çentik). Arayüzdeki 11 çentik
# 2'şer artar: çentik n = 2n-2 (1. çentik = 1). Örn. bir çentik hızlı:  SENSITIVITY=12 ./install.sh windows-mouse-accel
# Windows'ta ekran ölçeği %100 değilse aynı oranı ver:  SCALE=1.25 ...
# Geri tuşu (yan tuş) bırakıldıktan sonra bu kadar ms içinde gelen basış sayılmaz (çift tıklayan
# switch için); 0 kapatır:  DEBOUNCE=80 ./install.sh windows-mouse-accel
# Kaldırmak (fare libinput'un kendi ayarına döner):  REMOVE=1 ./install.sh windows-mouse-accel
SENSITIVITY="${SENSITIVITY:-10}"
SCALE="${SCALE:-1}"
DEBOUNCE="${DEBOUNCE:-50}"

BIN=/usr/local/bin/winaccel
UNIT=/etc/systemd/system/winaccel@.service
RULE=/etc/udev/rules.d/90-winaccel.rules
CONF=/etc/default/winaccel
# Sanal farenin KDE'deki kimliği (winaccel.c: VENDOR 0x1209, PRODUCT 0x0001, ad "winaccel")
KDE_GROUP=(--group Libinput --group 4617 --group 1 --group winaccel)

if [[ ${REMOVE:-} == 1 ]]; then
    info "winaccel kaldırılıyor (sudo şifresi istenecek)"
    sudo rm -f "$RULE"
    sudo udevadm control --reload
    sudo systemctl stop 'winaccel@*.service' 2>/dev/null || true
    sudo rm -f "$UNIT" "$BIN" "$CONF"
    sudo systemctl daemon-reload
    ok "kaldırıldı; fareler yine doğrudan KDE'nin fare ayarlarıyla çalışıyor"
    exit 0
fi

awk -v s="$SENSITIVITY" 'BEGIN { exit !(s >= 1 && s <= 20) }' || die "SENSITIVITY 1..20 olmalı: $SENSITIVITY"
awk -v s="$SCALE" 'BEGIN { exit !(s > 0) }' || die "SCALE pozitif olmalı: $SCALE"
[[ $DEBOUNCE =~ ^[0-9]+$ ]] || die "DEBOUNCE 0 ya da pozitif tam sayı (ms) olmalı: $DEBOUNCE"

info "winaccel derleniyor"
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
gcc -O2 -Wall -Wextra -o "$build/winaccel" "$DOTFILES/src/winaccel/winaccel.c" -lm

info "servis kuruluyor (sudo şifresi istenecek)"
sudo install -Dm755 "$build/winaccel" "$BIN"
echo "WINACCEL_ARGS=--sensitivity $SENSITIVITY --scale $SCALE --debounce $DEBOUNCE" | sudo tee "$CONF" >/dev/null

sudo tee "$UNIT" >/dev/null <<'EOF'
[Unit]
Description=Windows fare ivmesi (%I)
BindsTo=dev-input-%i.device
After=dev-input-%i.device

[Service]
EnvironmentFile=-/etc/default/winaccel
ExecStart=/usr/local/bin/winaccel $WINACCEL_ARGS /dev/input/%I
Restart=on-failure
RestartSec=1
# 2: aygıt fare değil
RestartPreventExitStatus=2
Nice=-10
DevicePolicy=closed
DeviceAllow=/dev/uinput rw
DeviceAllow=char-input r
ProtectSystem=strict
ProtectHome=yes
PrivateNetwork=yes
NoNewPrivileges=yes
EOF

# Her gerçek fare (dokunmatik yüzey ve sanal aygıtlar hariç) takıldığında kendi servisini başlatır.
sudo tee "$RULE" >/dev/null <<'EOF'
ACTION=="remove", GOTO="winaccel_end"
SUBSYSTEM!="input", GOTO="winaccel_end"
KERNEL!="event*", GOTO="winaccel_end"
ENV{ID_INPUT_MOUSE}!="1", GOTO="winaccel_end"
ENV{ID_INPUT_TOUCHPAD}=="1", GOTO="winaccel_end"
DEVPATH=="/devices/virtual/*", GOTO="winaccel_end"
TAG+="systemd", ENV{SYSTEMD_WANTS}+="winaccel@%k.service"
LABEL="winaccel_end"
EOF

# KWin sanal fareye düz ivme (flat, hız 0) uygulasın: 1 sayım = 1 piksel, ivmeyi sadece winaccel yapar.
# Ayar, servis sanal fareyi oluşturmadan önce yazılmalı (KWin aygıt eklenince okuyor).
kwriteconfig6 --notify --file kcminputrc "${KDE_GROUP[@]}" --key PointerAccelerationProfile 1
kwriteconfig6 --notify --file kcminputrc "${KDE_GROUP[@]}" --key PointerAcceleration 0
ok "KDE: winaccel sanal faresi düz ivmede"

sudo systemctl daemon-reload
sudo udevadm control --reload
mice=()
for dev in /sys/class/input/event*; do
    [[ $(readlink -f "$dev") == /sys/devices/virtual/* ]] && continue
    props=$(udevadm info -q property -p "$dev")
    [[ $props == *ID_INPUT_MOUSE=1* && $props != *ID_INPUT_TOUCHPAD=1* ]] || continue
    mice+=("$(basename "$dev")")
done
for m in "${mice[@]}"; do
    sudo udevadm trigger --action=change "/sys/class/input/$m"
done
sudo udevadm settle
for m in "${mice[@]}"; do
    sudo systemctl restart "winaccel@$m.service"
    ok "$(cat "/sys/class/input/$m/device/name") ($m): Windows ivmesi açık"
done
((${#mice[@]})) || warn "takılı fare yok; fare takılınca servis kendiliğinden başlar"

# Çalışan KWin'de ayar okunmadıysa D-Bus'tan da uygula
if kwin_running && have busctl; then
    iface=org.kde.KWin.InputDevice
    for _ in {1..20}; do  # sanal fareler KWin'e eklenene kadar bekle (en çok ~2 sn)
        found=0
        for path in $(qdbus6 org.kde.KWin | grep '^/org/kde/KWin/InputDevice/'); do
            [[ $(busctl --user get-property org.kde.KWin "$path" $iface name 2>/dev/null) == '"winaccel"' ]] || continue
            busctl --user set-property org.kde.KWin "$path" $iface pointerAccelerationProfileFlat b true
            busctl --user set-property org.kde.KWin "$path" $iface pointerAcceleration d 0
            found=$((found + 1))
        done
        ((found >= ${#mice[@]})) && break
        sleep 0.1
    done
fi
info "hassasiyet $SENSITIVITY/20, ölçek $SCALE, geri tuşu filtresi $DEBOUNCE ms (değiştirmek: SENSITIVITY=12 ./install.sh windows-mouse-accel)"
