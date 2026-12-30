#!/usr/bin/env bash
# Fare orta tuşu seçili metni yapıştırmasın (KDE'nin "orta tıkla yapıştır" ayarı)
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# Sistem Ayarları > Genel Davranış > "Orta tık: seçili metni yapıştırır" kutusu bu anahtarı yazar.
# Kapalıyken KWin seçimi (primary selection) uygulamalara vermez; orta tık yine tıklama olarak
# kalır (sekme kapatma, bağlantıyı yeni sekmede açma vb. çalışır).
# Not: orta tık panoyu (Ctrl+C) değil, en son fareyle seçilen metni yapıştırır; bu ayar onu kapatır.
kset kwinrc Wayland EnablePrimarySelection false
ok "orta tıkla yapıştırma kapalı (kwinrc [Wayland] EnablePrimarySelection=false)"

# KWin bu anahtarı sadece açılışta okuyor (reconfigure yetmiyor). Çalışan KWin seçim
# protokolünü hâlâ sunuyorsa orta tık, oturum kapatılıp açılana kadar yapıştırmaya devam eder.
if [[ -n ${WAYLAND_DISPLAY:-} ]] && have wayland-info; then
    if [[ $(wayland-info 2>/dev/null) == *zwp_primary_selection_device_manager_v1* ]]; then
        warn "çalışan KWin hâlâ eski ayarla: etkili olması için oturumu kapatıp aç"
    else
        ok "çalışan KWin'de orta tıkla yapıştırma kapalı"
    fi
elif kwin_running; then
    info "etkili olması için oturumu kapatıp aç"
fi

# WezTerm XWayland'de (X11 kipinde) çalışıyor ve kendi seçimini kendi içinde orta tıkla
# yapıştırabiliyor; onu config/wezterm/wezterm.lua kapatıyor (wezterm modülü).
