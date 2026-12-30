// Windows 11 tarzı Meta+Up / Meta+Down
//
// Yukarı merdiveni (sol taraf için; sağ taraf aynısı):
//   küçültülmüş <- sol alt <- sol yarı -> sol üst -> büyütülmüş
//   Meta+Up   : sol alt -> sol yarı -> sol üst -> büyüt
//   Meta+Down : büyütülmüş -> eski boyut ; sol üst -> sol yarı -> sol alt -> küçült
//   Serbest pencere: Meta+Up büyütür, Meta+Down küçültür.
const TOL = 12; // piksel toleransı (boşluk/kenarlık için)

function near(a, b) { return Math.abs(a - b) <= TOL; }

// Pencerenin ekrandaki durumunu geometriden çıkar
function classify(w) {
    const a = workspace.clientArea(KWin.MaximizeArea, w);
    const g = w.frameGeometry;
    const L = near(g.x, a.x);
    const R = near(g.x + g.width, a.x + a.width);
    const T = near(g.y, a.y);
    const B = near(g.y + g.height, a.y + a.height);

    if (L && R && T && B) return { state: "max" };
    if (L !== R) {
        const side = L ? "Left" : "Right";
        if (T && B) return { state: "half", side };
        if (T) return { state: "topQuarter", side };
        if (B) return { state: "bottomQuarter", side };
        return { state: "floating" };
    }
    if (L && R && T) return { state: "topHalf" };
    if (L && R && B) return { state: "bottomHalf" };
    return { state: "floating" };
}

function activeNormalWindow() {
    const w = workspace.activeWindow;
    if (!w || w.fullScreen || !w.normalWindow) return null;
    return w;
}

function maximize(w) { if (w.maximizable) w.setMaximize(true, true); }
function minimize(w) { if (w.minimizable) w.minimized = true; }

// Hızlı döşeme parçası (mode: "Left", "TopRight" ...). Pencere zaten döşenmişse onu doğrudan
// ekranın hızlı döşeme parçasına koyar. KWin'in kısayol yolu (slotWindowQuickTile*) pencere o
// tarafa zaten döşenmişken aynı taraf istenince onu yandaki monitöre taşıyor: 1. monitörün sağ
// altından "Right" istemek pencereyi 2. monitörün soluna atıyordu.
function tile(w, mode) {
    const target = quickTileOf(w, mode);
    if (target) { w.tile = target; return; }
    const fn = workspace["slotWindowQuickTile" + mode];
    if (typeof fn === "function") fn.call(workspace);
}

// Döşenmiş pencerenin tile.parent'ı ekranın hızlı döşeme kökü: 8 çocuğu var (sol, sağ, üst, alt
// yarılar ve dört çeyrek). İstenen parçayı dokunduğu kenarlardan bulur (kullanıcı sınırı
// sürükleyip boyutları değiştirmiş olabilir).
function quickTileOf(w, mode) {
    const root = w.tile && w.tile.parent;
    if (!root || root.parent || !root.tiles || root.tiles.length !== 8) return null;
    const l = mode.includes("Left"), r = mode.includes("Right");
    const t = mode.includes("Top"), b = mode.includes("Bottom");
    const want = [l || !r, r || !l, t || !b, b || !t];  // dokunması gereken kenarlar: sol, sağ, üst, alt
    const a = root.absoluteGeometry;
    for (let i = 0; i < root.tiles.length; i++) {
        const tile = root.tiles[i], g = tile.absoluteGeometry;
        const has = [near(g.x, a.x), near(g.x + g.width, a.x + a.width),
                     near(g.y, a.y), near(g.y + g.height, a.y + a.height)];
        if (has.every((e, k) => e === want[k])) return tile;
    }
    return null;
}

function snapUp() {
    const w = activeNormalWindow();
    if (!w) return;
    const c = classify(w);
    switch (c.state) {
        case "max":           return;                          // zaten büyük
        case "bottomQuarter": return tile(w, c.side);          // sol alt -> sol yarı
        case "half":          return tile(w, "Top" + c.side);  // sol yarı -> sol üst
        default:              return maximize(w);              // sol üst, üst/alt yarı, serbest -> büyüt
    }
}

function snapDown() {
    const w = activeNormalWindow();
    if (!w) return;
    const c = classify(w);
    switch (c.state) {
        case "max":        return w.setMaximize(false, false);  // eski boyuta dön
        case "topQuarter": return tile(w, c.side);              // sol üst -> sol yarı
        case "half":       return tile(w, "Bottom" + c.side);   // sol yarı -> sol alt
        // üst yarı -> döşemeyi kaldır: KWin aynı tarafa ikinci döşeme isteğinde döşemeyi bırakır
        case "topHalf":    return workspace.slotWindowQuickTileTop();
        default:           return minimize(w);                  // sol alt, alt yarı, serbest -> küçült
    }
}

registerShortcut("Win11 Snap Up", "Win11 Snap: Yukarı (uzat / büyüt)", "Meta+Up", snapUp);
registerShortcut("Win11 Snap Down", "Win11 Snap: Aşağı (eski boyut / küçült)", "Meta+Down", snapDown);
