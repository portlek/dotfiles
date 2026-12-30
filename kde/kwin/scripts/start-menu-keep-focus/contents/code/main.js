// Başlat menüsü açıkken açılan pencereler odağı çalmasın
//
// Menü odağı kaybedince kapanır. KWin'in odak çalma koruması varsayılan "Düşük" seviyede
// yeni açılan her pencereye odak verdiği için, yavaş açılan bir uygulamanın penceresi
// menüyü yazının ortasında kapatıyordu. Menü (ya da ses, takvim gibi başka bir panel
// penceresi) etkinken koruma "Aşırı"ya çıkar, kapanınca eski seviyesine döner.
// Bu sırada açılan pencere arkada açılır ve görev çubuğunda dikkat ister.
const EXTREME = 4; // KWin::FocusStealingPreventionLevel::Extreme

let normalLevel = options.focusStealingPreventionLevel;
let guarding = false;

function update(w) {
    const open = !!w && w.appletPopup;
    if (open === guarding) return;
    guarding = open;
    if (open) {
        normalLevel = options.focusStealingPreventionLevel;
        options.focusStealingPreventionLevel = EXTREME;
    } else {
        options.focusStealingPreventionLevel = normalLevel;
    }
}

workspace.windowActivated.connect(update);
update(workspace.activeWindow);
