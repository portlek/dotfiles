#!/usr/bin/env bash
# NVIDIA GPU güç limiti: varsayılanın %80'i (MSI Afterburner "Power Limit 80%" gibi), açılışta ve uykudan dönüşte
source "$DOTFILES/lib/common.sh"
require nvidia-smi

# Başka oran için:  PERCENT=75 ./install.sh nvidia-power-limit
PERCENT="${PERCENT:-80}"
UNIT=/etc/systemd/system/nvidia-power-limit.service

read -r def min max < <(nvidia-smi --query-gpu=power.default_limit,power.min_limit,power.max_limit \
    --format=csv,noheader,nounits | head -1 | tr -d ' ' | tr ',' ' ')
watts=$(awk -v d="$def" -v p="$PERCENT" 'BEGIN { printf "%d", d * p / 100 }')
awk -v w="$watts" -v lo="$min" -v hi="$max" 'BEGIN { exit !(w >= lo && w <= hi) }' \
    || die "${watts} W izin verilen aralığın dışında (${min}–${max} W)"
info "varsayılan ${def} W → %${PERCENT} = ${watts} W"

info "systemd servisi yazılıyor (sudo şifresi istenecek)"
sudo tee "$UNIT" >/dev/null <<EOF
[Unit]
Description=NVIDIA GPU güç limiti (${watts} W, varsayılanın %${PERCENT}'i)
After=nvidia-persistenced.service suspend.target hibernate.target hybrid-sleep.target suspend-then-hibernate.target

[Service]
Type=oneshot
ExecStart=/usr/bin/nvidia-smi -pl ${watts}

[Install]
WantedBy=multi-user.target suspend.target hibernate.target hybrid-sleep.target suspend-then-hibernate.target
EOF

# Sürücü GPU'yu bırakınca ayar sıfırlanmasın
sudo systemctl enable --now nvidia-persistenced.service
sudo systemctl daemon-reload
sudo systemctl reenable nvidia-power-limit.service
sudo systemctl start nvidia-power-limit.service

now=$(nvidia-smi --query-gpu=power.limit --format=csv,noheader)
ok "güç limiti: $now"
