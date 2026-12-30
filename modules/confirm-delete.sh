#!/usr/bin/env bash
# Shift+Delete (kalıcı silme) önce "emin misin?" diye sorsun
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# Dolphin > Ayarlar > Onaylar > "Dosya ya da klasörleri silerken" kutusu bu anahtarı yazar.
# Ayar KIO'nun (kiorc) olduğu için Dolphin'de, masaüstünde ve KDE dosya pencerelerinde geçerli.
# Delete (çöpe taşıma) sormadan çalışmaya devam eder (ConfirmTrash'a dokunulmuyor).
kset kiorc Confirmations ConfirmDelete true
ok "kalıcı silmede onay soruluyor (kiorc [Confirmations] ConfirmDelete=true)"
