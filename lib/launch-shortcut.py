#!/usr/bin/env python3
"""Bir uygulamaya KDE global "başlat" kısayolu verir, aynı tuşu kullanan
diğer eylemlerden alır. Değişiklik anında geçerli olur (kglobalaccel D-Bus).

    launch-shortcut.py <desktop-id> <isim> <tuş>
    launch-shortcut.py org.wezfurlong.wezterm.desktop WezTerm Ctrl+Alt+T
    launch-shortcut.py --remove <desktop-id>      kısayolu kaldırır
"""
import sys
import dbus

MODS = {"ctrl": 0x04000000, "alt": 0x08000000, "shift": 0x02000000, "meta": 0x10000000}


def keycode(spec: str) -> int:
    *mods, key = spec.split("+")
    code = ord(key.upper()) if len(key) == 1 else {"return": 0x01000004, "space": 0x20}[key.lower()]
    for m in mods:
        code |= MODS[m.lower()]
    return code


bus = dbus.SessionBus()


def call(method, sig, *args):
    return bus.call_blocking("org.kde.kglobalaccel", "/kglobalaccel", "org.kde.KGlobalAccel",
                             method, sig, args)


if sys.argv[1] == "--remove":
    removed = call("unregister", "ss", sys.argv[2], "_launch")
    print(f"  kısayol {'kaldırıldı' if removed else 'zaten yok'}: {sys.argv[2]}")
    sys.exit()

desktop_id, name, spec = sys.argv[1:4]
key = keycode(spec)
me = [desktop_id, "_launch", name, name]
# a(ssssssaiai): action, actionName, component, componentName, context, contextName, keys, defaults
for info in call("getGlobalShortcutsByKey", "i", key):
    other = [str(info[2]), str(info[0]), str(info[3]), str(info[1])]
    if other[:2] != me[:2]:
        call("setForeignShortcutKeys", "asa(ai)", other, [])
        print(f"  {spec} şuradan alındı: {other[2]} / {other[3]}")

call("doRegister", "as", me)
SET_PRESENT, NO_AUTOLOADING = 2, 4
call("setShortcutKeys", "asa(ai)u", me, [([key, 0, 0, 0],)], SET_PRESENT | NO_AUTOLOADING)
print(f"  {spec} -> {name}")
