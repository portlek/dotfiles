#!/usr/bin/env bash
# Bilgisayar boşta kalınca kendiliğinden kilitlenmesin ve uyku moduna girmesin
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# Yalnızca kendiliğinden olanlar kapanır; elle kilitleme (Meta+L) ve menüdeki Uyku çalışır.
# Ekranın boşta kararması / kapanması ayrı bir ayardır, ona dokunulmuyor.
# Geri almak (Plasma varsayılanları):  ./uninstall.sh --no-sleep-lock

# put <dosya> <anahtar> <değer> <grup>...   (REMOVE=1 ise anahtarı siler)
put() {
    local file="$1" key="$2" value="$3" g groups=()
    shift 3
    for g in "$@"; do groups+=(--group "$g"); done
    if [[ ${REMOVE:-} == 1 ]]; then
        kwriteconfig6 --notify --file "$file" "${groups[@]}" --key "$key" --delete
    else
        kwriteconfig6 --notify --file "$file" "${groups[@]}" --key "$key" "$value"
    fi
}

# Ekran kilidi: boşta kalınca ve (elle uyutulduysa) uykudan dönünce kilitleme
put kscreenlockerrc Autolock false Daemon
put kscreenlockerrc LockOnResume false Daemon

# PowerDevil: AutoSuspendAction 0 = boşta hiçbir şey yapma; ekran kapanırken de kilitleme
for profile in AC Battery LowBattery; do
    put powerdevilrc AutoSuspendAction 0 "$profile" SuspendAndShutdown
    put powerdevilrc LockBeforeTurnOffDisplay false "$profile" Display
done

if [[ ${REMOVE:-} == 1 ]]; then
    ok "otomatik kilit ve uyku Plasma varsayılanlarına döndü"
else
    ok "otomatik kilit kapalı (kscreenlockerrc)"
    ok "otomatik uyku kapalı (powerdevilrc)"
fi

# Çalışan oturum yeni ayarları hemen alsın
if have qdbus6; then
    if qdbus6 org.kde.screensaver /ScreenSaver org.kde.screensaver.configure >/dev/null 2>&1; then
        ok "ekran kilidi ayarı yeniden yüklendi"
    fi
    if qdbus6 org.kde.Solid.PowerManagement /org/kde/Solid/PowerManagement reparseConfiguration >/dev/null 2>&1 \
        && qdbus6 org.kde.Solid.PowerManagement /org/kde/Solid/PowerManagement refreshStatus >/dev/null 2>&1; then
        ok "PowerDevil yeniden yüklendi"
    fi
fi
