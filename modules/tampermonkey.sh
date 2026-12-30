#!/usr/bin/env bash
# Floorp'a Tampermonkey'i ve config/tampermonkey'deki script'leri kurar (YouTube: canlı yayın anahtarı)
source "$DOTFILES/lib/common.sh"

# İkisini de Floorp'un kurumsal ilke (policy) dosyası yapar: eklenti addons.mozilla.org'dan gelir,
# script'leri Tampermonkey kendi "jsonImport" ilkesiyle alır (tampermonkey.net/documentation.php?q=deploying).
# Script'ler ilkenin içine data: adresi olarak gömülür. Floorp ilkeleri yalnızca açılırken okur.
#
# İlke sadece ilk kurulum içindir: ilkedeki script değişirse Tampermonkey (5.5.1) eskisini güncellemez,
# yanına ikinci bir kopya kurar. Bu yüzden ilkeye girmiş script'e bir daha dokunulmaz; repodaki dosya
# değişince modül onu 127.0.0.1'den açar, Tampermonkey de kendi sayfasında tek tıkla günceller.
SCRIPTS_DIR="$DOTFILES/config/tampermonkey"
# Bu dosya varsa Floorp paketinkini (dağıtım) hiç okumaz; bu yüzden onun ilkeleri de buraya katılır
POLICIES=/etc/floorp/policies/policies.json
DIST_POLICIES=/usr/lib/floorp/distribution/policies.json
# Tampermonkey'e en son verilen script'lerin sha256'ları (<dosya>.sha256)
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles/tampermonkey"

if [[ ${REMOVE:-} != 1 ]] && ! have floorp; then
    ok "Floorp kurulu değil, atlandı"
    exit 0
fi
require python3

new=$(mktemp)
trap 'rm -f "$new"' EXIT

# Yeni ilke dosyasını yazar; geriye bizden bağımsız bir şey kalmıyorsa boş bırakır
REMOVE="${REMOVE:-}" python3 - "$SCRIPTS_DIR" "$POLICIES" "$DIST_POLICIES" > "$new" <<'PY'
import base64, hashlib, json, os, pathlib, sys

ID = "firefox@tampermonkey.net"
XPI = "https://addons.mozilla.org/firefox/downloads/latest/tampermonkey/latest.xpi"
scripts_dir, current_path, dist_path = map(pathlib.Path, sys.argv[1:])


def load(path):
    return json.loads(path.read_text()).get("policies", {}) if path.exists() else {}


def digest(value):
    """Tampermonkey'in jsonImport özeti: değerler anahtar sırasıyla, iç içe sha256."""
    if isinstance(value, dict):
        text = "".join(digest(value[k]) for k in sorted(value))
    elif isinstance(value, list):
        text = "".join(map(digest, value))
    elif isinstance(value, bool):
        text = f"boolean:{str(value).lower()}"
    elif isinstance(value, str):
        text = f"string:{value}"
    else:
        text = f"number:{value}"
    return hashlib.sha256(text.encode()).hexdigest()


def json_import(path):
    source = base64.b64encode(path.read_bytes()).decode()
    provision = {"version": "1", "scripts": [{"name": path.name, "enabled": True, "source": source}]}
    return {
        "file": path.name,  # bizim için: hangi script'in kaydı (Tampermonkey bakmaz)
        "hash": "1:" + digest(provision),
        "url": "data:application/json;base64," + base64.b64encode(json.dumps(provision).encode()).decode(),
        "haltOnError": False,
        "installAsSystemScripts": False,
    }


dist = load(dist_path)
policies = {**dist, **load(current_path)}
settings = policies.setdefault("ExtensionSettings", {})
third = policies.setdefault("3rdparty", {})
extensions = third.setdefault("Extensions", {})
settings.pop(ID, None)
old = {e.get("file"): e for e in extensions.pop(ID, {}).get("jsonImport", [])}

if os.environ["REMOVE"] != "1":
    settings[ID] = {"installation_mode": "normal_installed", "install_url": XPI}
    extensions[ID] = {"jsonImport": [
        old.get(p.name) or json_import(p) for p in sorted(scripts_dir.glob("*.user.js"))
    ]}

if not extensions:
    del third["Extensions"]
for key in ("ExtensionSettings", "3rdparty"):
    if not policies[key]:
        del policies[key]
if policies != dist:
    print(json.dumps({"policies": policies}, indent=2, ensure_ascii=False))
PY

# İlkede zaten olan ama repoda değişmiş script'ler (ilke yazılmadan önce bakılır)
updated=()
if [[ ${REMOVE:-} != 1 ]]; then
    for f in "$SCRIPTS_DIR"/*.user.js; do
        name=$(basename "$f")
        if grep -qsF "\"file\": \"$name\"" "$POLICIES" \
            && ! sha256sum --status -c "$STATE_DIR/$name.sha256" 2>/dev/null; then
            updated+=("$name")
        fi
    done
fi

changed=
if [[ ! -s $new ]]; then
    if [[ -e $POLICIES ]]; then
        info "siliniyor: $POLICIES (sudo şifresi istenebilir)"
        sudo rm -f "$POLICIES"
        sudo rmdir --ignore-fail-on-non-empty -p "$(dirname "$POLICIES")" 2>/dev/null || true
        changed=1
    fi
elif cmp -s "$new" "$POLICIES"; then
    ok "ilke dosyası güncel: $POLICIES"
else
    info "yazılıyor: $POLICIES (sudo şifresi istenebilir)"
    sudo install -Dm644 "$new" "$POLICIES"
    changed=1
fi

if [[ ${REMOVE:-} == 1 ]]; then
    rm -rf "$STATE_DIR"
    ok "Tampermonkey ilkesi kaldırıldı"
    warn "Tampermonkey ve kurulmuş script'ler Floorp'ta kalır; istersen about:addons'tan ve Tampermonkey panelinden sil"
else
    ok "Tampermonkey ve script'ler Floorp ilkesinde"
    mkdir -p "$STATE_DIR"
    for f in "$SCRIPTS_DIR"/*.user.js; do sha256sum "$f" > "$STATE_DIR/$(basename "$f").sha256"; done
fi
if [[ -n $changed ]] && pgrep -x floorp >/dev/null; then
    warn "Floorp açık: değişikliğin geçerli olması için kapatıp yeniden aç"
fi

if ((${#updated[@]})); then
    port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
    # Güncelleme sayfası script'i buradan okur; sunucu 5 dakika sonra kendiliğinden kapanır
    setsid timeout 300 python3 -m http.server --bind 127.0.0.1 --directory "$SCRIPTS_DIR" "$port" >/dev/null 2>&1 &
    for _ in {1..20}; do (: < "/dev/tcp/127.0.0.1/$port") 2>/dev/null && break; sleep 0.1; done
    for name in "${updated[@]}"; do
        setsid floorp "http://127.0.0.1:$port/$name" >/dev/null 2>&1 &
        warn "$name değişti: Floorp'ta açılan Tampermonkey sayfasında Güncelle'ye bas (5 dakika içinde)"
    done
fi
