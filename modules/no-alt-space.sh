#!/usr/bin/env bash
# Alt+Space kısayolunu kapat (KRunner Alt+F2 ile açılmaya devam eder)
source "$DOTFILES/lib/common.sh"
require python3

# Alt+Space hangi global eyleme atanmışsa (varsayılan: KRunner) o eylemden çıkarılır; eylemin
# diğer tuşları (KRunner'da Alt+F2 ve klavyedeki Ara tuşu) kalır. kglobalaccel D-Bus üzerinden
# yapılır: anında geçerli olur ve ~/.config/kglobalshortcutsrc'ye kaydedilir.
# Geri almak (Alt+Space yine KRunner'ı açar):  ./uninstall.sh --no-alt-space
qdbus6 org.kde.kglobalaccel /kglobalaccel >/dev/null 2>&1 \
    || die "kglobalaccel çalışmıyor; Plasma oturumu içinde çalıştır"

if [[ ${REMOVE:-} == 1 ]]; then MODE=restore; else MODE=remove; fi

python3 - "$MODE" <<'EOF'
import sys
import dbus

ALT_SPACE = 0x08000000 | 0x20
KRUNNER = ["org.kde.krunner.desktop", "_launch", "KRunner", "KRunner"]
bus = dbus.SessionBus()


def call(method, sig, *args):
    return bus.call_blocking("org.kde.kglobalaccel", "/kglobalaccel", "org.kde.KGlobalAccel",
                             method, sig, args)


def keys(action):
    return [list(seq[0]) for seq in call("shortcutKeys", "as", action)]


def set_keys(action, seqs):
    call("setForeignShortcutKeys", "asa(ai)", action, [(s,) for s in seqs])


alt_space = [ALT_SPACE, 0, 0, 0]

if sys.argv[1] == "restore":
    for info in call("getGlobalShortcutsByKey", "i", ALT_SPACE):
        if [str(info[2]), str(info[0])] != KRUNNER[:2]:
            sys.exit(f"  Alt+Space şu an başka bir eylemde: {info[3]} / {info[1]}; ona dokunulmadı")
    current = keys(KRUNNER)
    if alt_space in current:
        print("  Alt+Space zaten KRunner'ı açıyor")
    else:
        set_keys(KRUNNER, [alt_space] + current)
        print("  Alt+Space -> KRunner (geri alındı)")
    sys.exit()

found = call("getGlobalShortcutsByKey", "i", ALT_SPACE)
if not found:
    print("  Alt+Space zaten hiçbir kısayola atanmamış")
for info in found:
    action = [str(info[2]), str(info[0]), str(info[3]), str(info[1])]
    rest = [s for s in keys(action) if s != alt_space]
    set_keys(action, rest)
    print(f"  Alt+Space kaldırıldı: {action[2]} / {action[3]}")

if call("getGlobalShortcutsByKey", "i", ALT_SPACE):
    sys.exit("  Alt+Space hâlâ atanmış görünüyor")
EOF
