//! Kısayol ile otomatik tıklama (Wayland/X11 fark etmez).
//!
//! Varsayılan: Ctrl+1 basılıyken sürekli sol, Ctrl+2 basılıyken sürekli sağ tık, saniyede en
//! fazla 10. Kısayollar, hız ve mod (basılı tut / aç-kapa) ayar penceresinden değişir ve
//! ~/.config/autoclicker/config.json'a yazılır.
//!
//! Sistem tepsisinde çalışır: simgeye tıklamak ayar penceresini açar, pencereyi kapatmak
//! tepsiye gizler, Çıkış ile kapanır. Klavyeleri okuma ve /dev/uinput izni
//! modules/autoclicker.sh'nin kurduğu udev kuralından gelir.
mod clicker;
mod config;
mod keys;
mod tray;

use clicker::{Cmd, Event, Handle};
use config::{CPS_MAX, CPS_MIN, Config, Hotkey, Mode};
use dotfiles_apps::gtk::{self, Combo, Obj};
use std::cell::{Cell, OnceCell, RefCell};
use std::io::{Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use std::{env, fs, io, process, thread};
use tray::{Action, Tray};

const USAGE: &str = "\
Kısayolla otomatik sol / sağ tık (tepside)

    autoclicker          aç (zaten açıksa penceresini öne getirir)
    autoclicker --tray   pencereyi açmadan tepside başla";

const BUTTON_LABEL: [&str; 2] = ["Sol tık", "Sağ tık"];

struct App {
    cfg: RefCell<Config>,
    clicker: Handle,
    tray: Tray,
    enabled: Cell<bool>,
    keyboards: RefCell<Vec<String>>,
    warned: Cell<bool>,
    /// Kısayolu kaydedilen düğme
    recording: Cell<Option<usize>>,
    /// Pencere koddan güncellenirken sinyaller yok sayılır
    updating: Cell<bool>,
    win: Obj,
    chk_on: Obj,
    cps: Obj,
    mode: Rc<Combo>,
    hotkeys: [Obj; 2],
    hint: Obj,
    kb_label: Obj,
}

thread_local! {
    static APP: OnceCell<App> = const { OnceCell::new() };
}

fn app(f: impl FnOnce(&App)) {
    APP.with(|a| a.get().map(f));
}

impl App {
    fn build(cfg: Config, clicker: Handle, tray: Tray, icon: &str) -> App {
        let win = gtk::window("Autoclicker", icon, None);
        // Kapatınca çıkma, tepside kal
        win.on_event("delete-event", || {
            app(|a| {
                a.win.show(false);
                a.stop_recording();
            });
            true
        });
        // Kısayol kaydedilirken basılan tuşlar pencereyi kullanmasın (ör. boşluk düğmeye basmasın)
        win.on_event("key-press-event", || {
            let mut recording = false;
            app(|a| recording = a.recording.get().is_some());
            recording
        });

        let chk_on = gtk::check("Etkin").on("toggled", || app(|a| {
            if !a.updating.get() {
                a.set_enabled(a.chk_on.active());
            }
        }));
        let cps = gtk::spin(CPS_MIN, CPS_MAX, 1).on("value-changed", || app(|a| {
            if !a.updating.get() {
                a.cfg.borrow_mut().cps = (a.cps.spin_value() * 10.0).round() / 10.0;
                a.apply();
            }
        }));
        let mode = Combo::new(|v| app(|a| {
            if let Some(m) = Mode::from_name(v) {
                a.cfg.borrow_mut().mode = m;
                a.apply();
            }
        }));

        let grid = gtk::grid(8, 8);
        let row = |y, label: &str, w: Obj| {
            grid.attach(gtk::label(label).align(1.0), 0, y, 1);
            grid.attach(w, 1, y, 1);
        };
        grid.attach(chk_on, 0, 0, 2);
        row(1, "Hız (en fazla):", gtk::hbox(6).pack(cps, true).pack(gtk::label("tık/sn"), false));
        row(2, "Mod:", mode.obj);
        let hotkeys = [0, 1].map(|i| {
            let set = gtk::button("").min_width(220).tooltip("Tıkla, sonra yeni kısayola bas ve bırak (Esc: iptal)");
            set.on("clicked", move || app(|a| a.start_recording(i)));
            let clear = gtk::icon_button("edit-clear").tooltip("Kısayolu kaldır");
            clear.accessible_name(&format!("{} kısayolunu kaldır", BUTTON_LABEL[i]));
            clear.on("clicked", move || app(|a| a.set_hotkey(i, None)));
            row(3 + i as i32, &format!("{} kısayolu:", BUTTON_LABEL[i]), gtk::hbox(6).pack(set, true).pack(clear, false));
            set
        });

        let hint = gtk::label("").align(0.0).wrap(52);
        let kb_label = gtk::label("").align(0.0).wrap(52);
        let note = gtk::label("Pencereyi kapatınca tepside çalışmaya devam eder.").align(0.0);
        note.enable(false);
        let defaults = gtk::button("Varsayılanlar").on("clicked", || app(App::reset_defaults));
        let quit = gtk::icon_text_button("application-exit", "Çıkış").on("clicked", gtk::quit);
        let buttons = gtk::hbox(6).pack(defaults, false).pack(gtk::label(""), true).pack(quit, false);

        let root = gtk::vbox(10).border(12);
        root.pack(grid, false).pack(hint, false).pack(kb_label, false).pack(note, false).pack(buttons, false);
        win.add(root);
        root.show_all();
        hint.show(false);

        let a = App {
            cfg: RefCell::new(cfg), clicker, tray, enabled: Cell::new(true), keyboards: RefCell::default(),
            warned: Cell::new(false), recording: Cell::new(None), updating: Cell::new(false),
            win, chk_on, cps, mode, hotkeys, hint, kb_label,
        };
        a.load_widgets();
        a.refresh();
        a
    }

    /// Ayarları pencereye yansıtır.
    fn load_widgets(&self) {
        let cfg = self.cfg.borrow();
        self.updating.set(true);
        self.chk_on.set_active(self.enabled.get());
        self.cps.set_spin(cfg.cps);
        let modes = [(Mode::Hold, "Kısayol basılı tutuldukça tıkla"), (Mode::Toggle, "Bir bas başlat, tekrar bas durdur")];
        self.mode.fill(modes.map(|(m, s)| (s.to_owned(), m.name().to_owned())).to_vec(), Some(cfg.mode.name()));
        for (b, hk) in self.hotkeys.iter().zip(cfg.bindings) {
            b.button_label(&config::label(hk));
        }
        self.updating.set(false);
    }

    fn show_window(&self, token: &str) {
        self.win.present(token);
    }

    fn hint(&self, text: &str) {
        self.hint.text(text);
        self.hint.show(!text.is_empty());
    }

    fn hint_error(&self, text: &str) {
        self.hint.error_text(text);
        self.hint.show(true);
    }

    // --- ayar değişiklikleri ---

    fn apply(&self) {
        let cfg = self.cfg.borrow().clone();
        if let Err(e) = cfg.save(&config::path()) {
            self.hint_error(&format!("Ayarlar kaydedilemedi: {e}"));
        }
        self.clicker.send(Cmd::Configure(cfg));
        self.refresh();
    }

    fn set_hotkey(&self, i: usize, hk: Option<Hotkey>) {
        self.stop_recording();
        self.cfg.borrow_mut().bindings[i] = hk;
        self.hotkeys[i].button_label(&config::label(hk));
        self.hint("");
        self.apply();
    }

    fn reset_defaults(&self) {
        self.stop_recording();
        self.cfg.replace(Config::default());
        self.load_widgets();
        self.hint("Varsayılan ayarlara dönüldü.");
        self.apply();
    }

    fn set_enabled(&self, on: bool) {
        self.enabled.set(on);
        self.updating.set(true);
        self.chk_on.set_active(on);
        self.updating.set(false);
        self.clicker.send(Cmd::Enable(on));
        self.refresh();
    }

    // --- kısayol kaydı ---

    fn start_recording(&self, i: usize) {
        if self.keyboards.borrow().is_empty() {
            return self.hint_error("Klavye okunamıyor, kısayol kaydedilemez.");
        }
        self.stop_recording();
        self.recording.set(Some(i));
        self.hotkeys[i].button_label("Tuşlara bas…  (Esc: iptal)");
        self.hint(&format!("{} için yeni kısayola bas ve bırak, ör. Ctrl+1, Alt+F, F8. Kayıt bitene kadar tıklama durur.", BUTTON_LABEL[i]));
        self.clicker.send(Cmd::Record(true));
    }

    fn stop_recording(&self) {
        if let Some(i) = self.recording.take() {
            self.clicker.send(Cmd::Record(false));
            self.hotkeys[i].button_label(&config::label(self.cfg.borrow().bindings[i]));
            self.hint("");
        }
    }

    fn on_recorded(&self, hk: Option<Hotkey>) {
        let Some(i) = self.recording.take() else { return };
        let bindings = self.cfg.borrow().bindings;
        self.hotkeys[i].button_label(&config::label(bindings[i]));
        if hk.is_none() {
            self.hint("Kayıt iptal edildi.");
        } else if bindings[1 - i] == hk {
            self.hint_error(&format!("{} zaten {} için kullanılıyor.", config::label(hk), ["sol tık", "sağ tık"][1 - i]));
        } else {
            self.set_hotkey(i, hk);
            self.hint(&format!("{} kısayolu: {}", BUTTON_LABEL[i], config::label(hk)));
        }
    }

    // --- durum ---

    fn on_event(&self, e: Event) {
        match e {
            Event::Keyboards(names) => {
                let none = names.is_empty();
                self.keyboards.replace(names);
                self.refresh();
                if none && !self.win.visible() && !self.warned.replace(true) {
                    self.tray.notify("Hiç klavye okunamıyor. İzinler için ./install.sh autoclicker çalıştır.");
                }
            }
            Event::Recorded(hk) => self.on_recorded(hk),
            Event::Failed(e) => {
                gtk::warn(None, &format!("Tıklayıcı durdu, uygulama kapanıyor:\n{e}"));
                gtk::quit();
            }
        }
    }

    fn refresh(&self) {
        let (cfg, keyboards) = (self.cfg.borrow(), self.keyboards.borrow());
        let mut lines = Vec::new();
        if self.enabled.get() {
            lines.push(format!("Sol: {}, Sağ: {}", config::label(cfg.bindings[0]), config::label(cfg.bindings[1])));
            lines.push(format!("En fazla {} tık/sn, {}", cfg.cps, if cfg.mode == Mode::Hold { "basılı tut" } else { "aç/kapa" }));
            if keyboards.is_empty() {
                lines.push("Klavye okunamıyor!".into());
            }
        } else {
            lines.push("Duraklatıldı".into());
        }
        self.tray.update(self.enabled.get(), &lines.join("\n"));

        if keyboards.is_empty() {
            self.kb_label.error_text("Klavye okunamıyor: izin yok. ./install.sh autoclicker çalıştır, olmazsa oturumu kapatıp aç.");
        } else {
            self.kb_label.text(&format!("Dinlenen klavye: {}", keyboards.len()));
        }
        self.kb_label.tooltip(&keyboards.join("\n"));
    }
}

// ----------------------------------------------------------------------- tek kopya

fn socket_path() -> io::Result<PathBuf> {
    let dir = match env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => env::temp_dir().join(format!("autoclicker-{}", env::var("USER").unwrap_or_default())),
    };
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    Ok(dir.join("autoclicker.sock"))
}

/// Zaten çalışan kopya varsa ona penceresini göstermesini söyler (true). Yoksa istekleri dinler.
fn hand_over() -> io::Result<bool> {
    let path = socket_path()?;
    if let Ok(mut s) = UnixStream::connect(&path) {
        // Bizi başlatanın verdiği anahtar olmadan KWin öteki kopyanın penceresini öne almaz
        let token = env::var("XDG_ACTIVATION_TOKEN").or_else(|_| env::var("DESKTOP_STARTUP_ID")).unwrap_or_default();
        s.write_all(token.as_bytes())?;
        return Ok(true);
    }
    let _ = fs::remove_file(&path); // çökmüş kopyadan kalan soket
    let listener = UnixListener::bind(&path)?;
    thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let _ = conn.set_read_timeout(Some(Duration::from_millis(500)));
            let mut token = String::new();
            let _ = conn.take(4096).read_to_string(&mut token);
            gtk::post(move || app(|a| a.show_window(token.trim())));
        }
    });
    Ok(false)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    gtk::warn(None, message);
    process::exit(1);
}

fn main() {
    let mut in_tray = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--tray" => in_tray = true,
            "-h" | "--help" => return println!("{USAGE}"),
            _ => {
                eprintln!("bilinmeyen seçenek: {arg}\n\n{USAGE}");
                process::exit(2);
            }
        }
    }
    match hand_over() {
        Ok(true) => return eprintln!("autoclicker zaten çalışıyor, penceresi öne getirildi"),
        Ok(false) => {}
        Err(e) => eprintln!("tek kopya denetimi yapılamadı: {e}"),
    }

    gtk::init("autoclicker", "Autoclicker");
    let icon = gtk::pick_icon(&["input-mouse", "preferences-desktop-mouse"]);
    let cfg = Config::load(&config::path());
    let handle = clicker::start(cfg.clone(), |e| gtk::post(move || app(|a| a.on_event(e))))
        .unwrap_or_else(|e| fail(&format!("Sanal fare oluşturulamadı ({e}).\n/dev/uinput izni yok: ./install.sh autoclicker ile kur.")));
    let on_action = |action| match action {
        Action::Show(token) => app(|a| a.show_window(&token)),
        Action::ToggleEnabled => app(|a| a.set_enabled(!a.enabled.get())),
        Action::Quit => gtk::quit(),
    };
    // Tepsi yoksa pencereye başka türlü ulaşılamaz
    let on_host = |up: bool| if !up { app(|a| a.show_window("")) };
    let tray = Tray::new(icon, on_action, on_host).unwrap_or_else(|e| fail(&format!("Sistem tepsisine bağlanılamadı: {e}")));

    let a = App::build(cfg, handle, tray, icon);
    if !in_tray {
        a.show_window("");
    }
    APP.with(|cell| assert!(cell.set(a).is_ok()));
    println!("hazır");
    gtk::run();
    if let Ok(path) = socket_path() {
        let _ = fs::remove_file(path);
    }
}
