#!/usr/bin/env bash
# Bilgisayar açılınca kapatırken açık kalan uygulamalar (Floorp vb.) yeniden açılmasın
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# Sistem Ayarları > Oturum > Masaüstü Oturumu > "Oturum açıldığında: Boş bir oturumla başla".
# Varsayılan (restorePreviousLogout) kapanışta açık olan pencereleri kaydedip girişte yeniden başlatır.
# Otomatik başlatılanlar (Sistem Ayarları > Otomatik Başlat) bundan etkilenmez.
kset ksmserverrc General loginMode emptySession
ok "girişte boş oturum (ksmserverrc [General] loginMode=emptySession)"
