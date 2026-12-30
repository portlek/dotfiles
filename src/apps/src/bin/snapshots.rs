//! Snapshot'lar: snapper anlık görüntülerini listeler ve seçilenleri siler.
//!
//! Her snapper yapılandırmasının (root ...) snapshot'larını en yenisi üstte gösterir; "Yenile"
//! listeyi yeniden okur, "Sil" seçilenleri onay sorduktan sonra siler. 0 numara (şu anki
//! sistem) ve açılışta kullanılan snapshot silinemez.
//!
//! snapper komutunu kullanıcı olarak çalıştırır: izin, modules/snapshots.sh'nin yapılandırmaya
//! yazdığı ALLOW_USERS'tan gelir (şifre sorulmaz).
use dotfiles_apps::gtk::{self, Column, Obj, Table};
use dotfiles_apps::json::Json;
use std::cell::{Cell, OnceCell, RefCell};
use std::process::{Command, Stdio};
use std::thread;

const COLUMNS: &str = "number,pre-number,post-number,date,user,cleanup,description,default,active";
const KEY_F5: u32 = 0xffc2;
const KEY_DELETE: u32 = 0xffff;
/// Silme onayında en fazla bu kadar snapshot tek tek yazılır, pencere ekrandan taşmasın
const CONFIRM_LINES: usize = 15;

#[derive(Clone, Debug, Default, PartialEq)]
struct Snapshot {
    config: String,
    number: u64,
    pre: Option<u64>,
    post: Option<u64>,
    date: String,
    user: String,
    cleanup: String,
    description: String,
    /// Açılışta kullanılan: silinemez
    in_use: bool,
}

impl Snapshot {
    // snapper'da "tür" sütunu yok: sonrası snapshot'ın pre-number'ı, öncesinin post-number'ı dolu
    fn kind(&self) -> String {
        match (self.pre, self.post) {
            (Some(n), _) => format!("sonrası (#{n})"),
            (_, Some(n)) => format!("öncesi (#{n})"),
            _ => "tekil".into(),
        }
    }
}

fn snapper(args: &[&str]) -> Result<String, String> {
    let out = Command::new("snapper").args(args).stdin(Stdio::null()).output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "snapper bulunamadı (pacman -S snapper)".to_owned(),
        _ => format!("snapper çalıştırılamadı: {e}"),
    })?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    Err([stderr, stdout.trim().to_owned()].into_iter().find(|s| !s.is_empty()).unwrap_or_else(|| format!("snapper: {}", out.status)))
}

fn parse_json(out: &str) -> Result<Json, String> {
    Json::parse(out).map_err(|e| format!("snapper çıktısı anlaşılamadı: {e}"))
}

fn parse_list(config: &str, out: &str) -> Result<Vec<Snapshot>, String> {
    let number = |v: &Json| v.num().map(|n| n as u64);
    Ok(parse_json(out)?.get(config).arr().iter()
        .filter_map(|r| Some(Snapshot {
            config: config.to_owned(),
            number: number(r.get("number")).filter(|n| *n != 0)?, // 0: şu anki sistem, snapshot değil
            pre: number(r.get("pre-number")),
            post: number(r.get("post-number")),
            date: r.get("date").string(),
            user: r.get("user").string(),
            cleanup: r.get("cleanup").string(),
            description: r.get("description").string(),
            in_use: r.get("default").is_true() || r.get("active").is_true(),
        }))
        .collect())
}

#[derive(Default)]
struct Listing {
    rows: Vec<Snapshot>,
    status: String,
    errors: Vec<String>,
}

fn read_all() -> Listing {
    let configs = snapper(&["--jsonout", "list-configs"]).and_then(|out| parse_json(&out));
    let configs: Vec<String> = match configs {
        Ok(j) => j.get("configs").arr().iter().map(|c| c.get("config").string()).collect(),
        Err(e) => return Listing { status: "Okunamadı".into(), errors: vec![e], ..Default::default() },
    };
    if configs.is_empty() {
        return Listing { status: "snapper yapılandırması yok".into(), ..Default::default() };
    }
    let mut l = Listing::default();
    for c in &configs {
        match snapper(&["--jsonout", "-c", c, "list", "--disable-used-space", "--columns", COLUMNS])
            .and_then(|out| parse_list(c, &out))
        {
            Ok(rows) => l.rows.extend(rows),
            Err(e) => l.errors.push(format!("{c}: {e}")),
        }
    }
    l.rows.sort_by(|a, b| a.config.cmp(&b.config).then(b.number.cmp(&a.number)));
    l.status = format!("{} snapshot", l.rows.len());
    l
}

/// Yapılandırma başına tek komutla siler; hataları döndürür.
fn delete(rows: &[Snapshot]) -> Vec<String> {
    let mut configs: Vec<&str> = rows.iter().map(|r| r.config.as_str()).collect();
    configs.sort();
    configs.dedup();
    configs.into_iter()
        .filter_map(|c| {
            let numbers: Vec<String> = rows.iter().filter(|r| r.config == c).map(|r| r.number.to_string()).collect();
            let mut args = vec!["-c", c, "delete"];
            args.extend(numbers.iter().map(String::as_str));
            snapper(&args).err().map(|e| format!("{c}: {e}"))
        })
        .collect()
}

fn confirm_text(rows: &[Snapshot]) -> String {
    let mut s = format!("{} snapshot silinecek, geri alınamaz:\n", rows.len());
    for r in rows.iter().take(CONFIRM_LINES) {
        s += &format!("\n{} #{}  {}  {}", r.config, r.number, r.date, r.description);
    }
    if rows.len() > CONFIRM_LINES {
        s += &format!("\n… ve {} tane daha", rows.len() - CONFIRM_LINES);
    }
    s
}

struct Ui {
    win: Obj,
    table: Table,
    status: Obj,
    refresh: Obj,
    delete: Obj,
    rows: RefCell<Vec<Snapshot>>,
    busy: Cell<bool>,
}

thread_local! {
    static UI: OnceCell<Ui> = const { OnceCell::new() };
}

fn ui(f: impl FnOnce(&Ui)) {
    UI.with(|u| u.get().map(f));
}

impl Ui {
    fn build() -> Ui {
        let icon = gtk::pick_icon(&["btrfs-assistant", "drive-harddisk"]);
        let win = gtk::window("Snapshot'lar", icon, Some((980, 560)));
        win.on("destroy", gtk::quit);

        let col = |title, right, expand| Column { title, right, expand };
        let table = Table::new(&[
            col("Yapılandırma", false, false), col("#", true, false), col("Tür", false, false), col("Tarih", false, false),
            col("Açıklama", false, true), col("Temizleme", false, false), col("Kullanıcı", false, false),
        ]);
        table.on_selection(|| ui(Ui::update_buttons));

        let status = gtk::label("").align(0.0).selectable();
        let refresh = gtk::icon_text_button("view-refresh", "Yenile").tooltip("F5").shortcut(win, KEY_F5);
        refresh.on("clicked", || ui(|u| u.reload(Vec::new())));
        let delete = gtk::icon_text_button("edit-delete", "Sil").tooltip("Delete").shortcut(win, KEY_DELETE);
        // Onay penceresi iç içe ana döngü çalıştırır; ekran okuyucudan gelen tık onu beklerken takılmasın
        delete.on("clicked", || gtk::post(|| ui(Ui::delete_selected)));

        let buttons = gtk::hbox(6).pack(status, true).pack(refresh, false).pack(delete, false);
        let root = gtk::vbox(8).border(10).pack(gtk::scrolled(table.obj, None), true).pack(buttons, false);
        win.add(root);
        Ui { win, table, status, refresh, delete, rows: RefCell::default(), busy: Cell::new(false) }
    }

    fn set_busy(&self, on: bool, status: &str) {
        self.busy.set(on);
        self.refresh.enable(!on);
        self.table.obj.enable(!on);
        self.status.text(status);
        self.update_buttons();
    }

    fn deletable(&self) -> Vec<Snapshot> {
        let rows = self.rows.borrow();
        self.table.selected().into_iter().filter_map(|i| rows.get(i)).filter(|r| !r.in_use).cloned().collect()
    }

    fn update_buttons(&self) {
        let n = if self.busy.get() { 0 } else { self.deletable().len() };
        self.delete.enable(n > 0);
        self.delete.button_label(&if n > 1 { format!("Sil ({n})") } else { "Sil".to_owned() });
    }

    /// Listeyi arka planda yeniden okur; `errors` liste gelince gösterilir.
    fn reload(&self, errors: Vec<String>) {
        self.set_busy(true, "Okunuyor…");
        thread::spawn(move || {
            let mut l = read_all();
            l.errors.splice(0..0, errors);
            gtk::post(move || ui(|u| u.show(l)));
        });
    }

    fn show(&self, l: Listing) {
        self.table.clear();
        for r in &l.rows {
            let description = if r.in_use { format!("[açılışta kullanılan] {}", r.description) } else { r.description.clone() };
            self.table.push(
                &[&r.config, &r.number.to_string(), &r.kind(), &r.date, description.trim_end(), &r.cleanup, &r.user],
                r.in_use, r.in_use.then_some("Açılışta kullanılan snapshot silinemez"));
        }
        self.rows.replace(l.rows);
        self.set_busy(false, &l.status);
        if !l.errors.is_empty() {
            self.error(&l.errors.join("\n"));
        }
    }

    fn error(&self, e: &str) {
        let hint = if e.to_lowercase().contains("permission") {
            "\n\nsnapper izin vermedi. dotfiles klasöründe şunu çalıştır:\n    ./install.sh snapshots"
        } else {
            ""
        };
        gtk::warn(Some(self.win), &format!("{e}{hint}"));
    }

    fn delete_selected(&self) {
        let rows = self.deletable();
        if self.busy.get() || rows.is_empty() || !gtk::confirm(self.win, &confirm_text(&rows), "Sil") {
            return;
        }
        self.set_busy(true, "Siliniyor…");
        thread::spawn(move || {
            let mut errors = delete(&rows);
            if !errors.is_empty() {
                errors.insert(0, "Silinemedi:".into());
            }
            gtk::post(move || ui(|u| u.reload(errors)));
        });
    }
}

fn main() {
    gtk::init("snapshots", "Snapshot'lar");
    UI.with(|cell| assert!(cell.set(Ui::build()).is_ok()));
    ui(|u| {
        u.win.show_all();
        u.reload(Vec::new());
    });
    gtk::run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list() {
        let out = r#"{"root":[{"number":0,"pre-number":null,"post-number":null,"date":"","description":"current","default":false,"active":false},
            {"number":193,"pre-number":null,"post-number":194,"date":"d","user":"root","cleanup":"number","description":"x","default":false,"active":true},
            {"number":194,"pre-number":193,"post-number":null,"date":"","default":false,"active":false}, {"number":195}]}"#;
        let rows = parse_list("root", out).unwrap();
        assert_eq!(rows.iter().map(|r| r.number).collect::<Vec<_>>(), [193, 194, 195]);
        assert_eq!(rows.iter().map(Snapshot::kind).collect::<Vec<_>>(), ["öncesi (#194)", "sonrası (#193)", "tekil"]);
        assert_eq!(rows.iter().map(|r| r.in_use).collect::<Vec<_>>(), [true, false, false]);
        assert!(parse_list("root", "çöp").is_err());
    }

    #[test]
    fn long_confirmation_is_cut() {
        let rows = vec![Snapshot::default(); 40];
        assert!(confirm_text(&rows).ends_with("… ve 25 tane daha"));
    }
}
