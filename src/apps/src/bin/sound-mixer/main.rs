//! Ses Mikseri: kulaklık, mikrofon, uygulama sesleri ve ses profili tek pencerede.
//!
//! Başka yerden yapılan değişiklikler (klavye tuşları, KDE ses ayarları, ses açan yeni
//! uygulama) anında pencereye yansır. Pencere içeriği kadardır, elle boyutlanmaz. Donanım
//! sesinin profiller arasında sabit kalmasını modules/soft-volume.sh sağlar.
mod audio;

use audio::{App, Cmd, Kind, Node, State};
use dotfiles_apps::gtk::{self, Combo, Obj, SizeGroup};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

/// Kaydırıcı oynadıktan sonra bu süre sunucudan gelen (biraz eski) değer yok sayılır
const SETTLE: Duration = Duration::from_millis(300);

/// Sustur düğmesi + kaydırıcı + yüzde
struct Row {
    root: Obj,
    mute: Obj,
    icon: Obj,
    icon_name: &'static str,
    scale: Obj,
    value: Obj,
    updating: Cell<bool>,
    dragging: Cell<bool>,
    touched: Cell<Option<Instant>>,
}

impl Row {
    fn new(icon_name: &'static str, title: Option<(&str, &SizeGroup)>, on_volume: impl Fn(u32) + 'static, on_mute: impl Fn(bool) + 'static) -> Rc<Row> {
        let icon = gtk::image(icon_name);
        let row = Rc::new(Row {
            root: gtk::hbox(6),
            mute: gtk::toggle(icon),
            icon,
            icon_name,
            scale: gtk::scale(100.0).min_width(240),
            value: gtk::label("").width_chars(5).align(1.0),
            updating: Cell::new(false),
            dragging: Cell::new(false),
            touched: Cell::new(None),
        });
        if let Some((name, width)) = title {
            let label = gtk::label(name).align(0.0).ellipsize(28).tooltip(name);
            width.add(label);
            row.root.pack(label, false);
            row.scale.accessible_name(name);
        }
        row.root.pack(row.mute, false).pack(row.scale, true).pack(row.value, false);

        let w = Rc::downgrade(&row);
        row.scale.on("value-changed", move || {
            let Some(r) = w.upgrade().filter(|r| !r.updating.get()) else { return };
            let v = r.scale.scale_value().round() as u32;
            r.touched.set(Some(Instant::now()));
            r.value.text(&format!("%{v}"));
            on_volume(v);
        });
        for (signal, down) in [("button-press-event", true), ("button-release-event", false)] {
            let w = Rc::downgrade(&row);
            row.scale.on_event(signal, move || {
                if let Some(r) = w.upgrade() {
                    r.dragging.set(down);
                }
                false
            });
        }
        let w = Rc::downgrade(&row);
        row.mute.on("toggled", move || {
            if let Some(r) = w.upgrade().filter(|r| !r.updating.get()) {
                on_mute(r.mute.active());
            }
        });
        row
    }

    /// (ses, sessiz mi); None: aygıt yok. Kaydırıcı elde olduğu için atlandıysa false.
    fn show(&self, level: Option<(u32, bool)>) -> bool {
        self.updating.set(true);
        self.root.enable(level.is_some());
        let muted = level.is_some_and(|(_, m)| m);
        self.mute.set_active(muted);
        self.mute.tooltip(if muted { "Sesi aç" } else { "Sustur" });
        self.icon.set_icon(&format!("{}-{}", self.icon_name, if muted { "muted" } else { "high" }));
        let busy = self.dragging.get() || self.touched.get().is_some_and(|t| t.elapsed() < SETTLE);
        if !busy {
            self.scale.set_scale(level.map_or(0.0, |(v, _)| v as f64));
            self.value.text(&level.map_or("–".to_owned(), |(v, _)| format!("%{v}")));
        }
        self.updating.set(false);
        !busy
    }
}

/// Etiket + açılır liste satırı; seçilecek bir şey yoksa gizlenir.
struct Field {
    label: Obj,
    combo: Rc<Combo>,
}

impl Field {
    fn new(grid: Obj, y: i32, label: &str, tip: &str, on_pick: impl Fn(&str) + 'static) -> Field {
        let combo = Combo::new(on_pick);
        combo.obj.tooltip(tip).accessible_name(label.trim_end_matches(':'));
        let label = gtk::label(label).align(1.0);
        grid.attach(label, 0, y, 1);
        grid.attach(combo.obj, 1, y, 1);
        Field { label, combo }
    }

    fn show(&self, items: Vec<(String, String)>, current: Option<&str>) {
        let useful = items.len() > 1;
        self.combo.fill(items, current);
        self.label.show(useful);
        self.combo.obj.show(useful);
    }
}

fn group(title: &str) -> (Obj, Obj) {
    let body = gtk::vbox(8).border(10);
    body.pack(gtk::label("").bold(title), false);
    (gtk::frame().add(body), body)
}

struct Ui {
    tx: Sender<Cmd>,
    state: RefCell<State>,
    status: Obj,
    out: Rc<Row>,
    out_device: Field,
    profile: Field,
    mic: Rc<Row>,
    mic_device: Field,
    mic_input: Field,
    boost: Field,
    app_area: Obj,
    app_box: Obj,
    app_width: SizeGroup,
    no_apps: Obj,
    apps: RefCell<BTreeMap<String, Rc<Row>>>,
}

thread_local! {
    static UI: OnceCell<Ui> = const { OnceCell::new() };
}

/// Arayüz kurulmadan gelen işler atlanır.
fn ui(f: impl FnOnce(&Ui)) {
    UI.with(|u| u.get().map(f));
}

impl Ui {
    fn build(tx: Sender<Cmd>) -> Ui {
        let status = gtk::label("Ses sunucusuna ulaşılamıyor, yeniden deneniyor…");

        let (out_frame, body) = group("Kulaklık");
        let out = device_row("audio-volume", Kind::Sink);
        let grid = gtk::grid(6, 8);
        body.pack(out.root, false).pack(grid, false);
        let out_device = Field::new(grid, 0, "Çıkış:", "", |v| send(Cmd::Default(Kind::Sink, v.to_owned())));
        let profile = Field::new(grid, 1, "Profil:", "", |v| {
            ui(|u| {
                if let Some(card) = u.state.borrow().card.clone() {
                    u.send(Cmd::Profile { card, profile: v.to_owned() });
                }
            })
        });

        let (mic_frame, body) = group("Mikrofon");
        let mic = device_row("microphone-sensitivity", Kind::Source);
        let grid = gtk::grid(6, 8);
        body.pack(mic.root, false).pack(grid, false);
        let mic_device = Field::new(grid, 0, "Aygıt:", "", |v| send(Cmd::Default(Kind::Source, v.to_owned())));
        let mic_input = Field::new(grid, 1, "Takılı yer:", "", |v| ui(|u| u.set_mixer(Some("Input Source".to_owned()), v)));
        let boost = Field::new(grid, 2, "Güçlendirme:", "Sesin karşı tarafa cızırtılı veya patlayarak gidiyorsa düşür", |v| {
            ui(|u| {
                let control = u.state.borrow().boost.as_ref().map(|b| b.control.clone());
                u.set_mixer(control, v);
            })
        });

        let (app_frame, body) = group("Uygulamalar");
        let no_apps = gtk::label("Şu an ses çalan uygulama yok");
        no_apps.enable(false);
        let app_box = gtk::vbox(6);
        let app_area = gtk::scrolled(app_box, Some(320));
        body.pack(no_apps, false).pack(app_area, true);

        let root = gtk::vbox(8).border(10).min_width(430);
        root.pack(status, false).pack(out_frame, false).pack(mic_frame, false).pack(app_frame, false);
        let win = gtk::window("Ses Mikseri", "multimedia-volume-control", None);
        win.on("destroy", gtk::quit);
        // amixer değişikliğini pactl duyurmaz; pencere öne gelince yeniden oku
        win.on_notify("is-active", move || {
            if win.bool_property("is-active") {
                send(Cmd::Refresh);
            }
        });
        win.add(root);
        root.show_all();

        let u = Ui {
            tx, state: RefCell::default(), status, out, out_device, profile, mic, mic_device, mic_input, boost,
            app_area, app_box, app_width: SizeGroup::horizontal(), no_apps, apps: RefCell::default(),
        };
        u.show(audio::read()); // pencere ilk açılışta doğru boyda olsun
        win.show(true);
        u
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    fn set_mixer(&self, control: Option<String>, value: &str) {
        if let (Some(card), Some(control)) = (self.state.borrow().alsa_card.clone(), control) {
            self.send(Cmd::Mixer(card, control, value.to_owned()));
        }
    }

    fn show(&self, st: State) {
        self.status.show(!st.online);
        let level = |n: &Option<Node>| n.as_ref().map(|n| (n.volume, n.mute));
        let mut settled = self.out.show(level(&st.sink)) & self.mic.show(level(&st.source));

        let devices = |nodes: &[Node]| nodes.iter().map(|n| (n.description.clone(), n.name.clone())).collect();
        let name = |n: &Option<Node>| n.as_ref().map(|n| n.name.clone());
        self.out_device.show(devices(&st.sinks), name(&st.sink).as_deref());
        self.mic_device.show(devices(&st.sources), name(&st.source).as_deref());

        let profiles = st.profiles.iter().map(|(text, name)| (profile_name(name).unwrap_or(text).to_owned(), name.clone())).collect();
        self.profile.show(profiles, st.profile.as_deref());

        let inputs = st.inputs.iter().map(|i| (input_name(i).to_owned(), i.clone())).collect();
        self.mic_input.show(inputs, st.input.as_deref());

        let boost = st.boost.clone().unwrap_or_default();
        let levels = (0..=boost.max).map(|n| (if n == 0 { "Kapalı".to_owned() } else { format!("+{} dB", n * 10) }, n.to_string())).collect();
        self.boost.show(levels, Some(&boost.level.to_string()));

        settled &= self.show_apps(&st.apps);
        self.state.replace(st);
        if !settled {
            gtk::after(SETTLE.as_millis() as u32 + 50, || send(Cmd::Refresh));
        }
    }

    fn show_apps(&self, apps: &[App]) -> bool {
        let mut rows = self.apps.borrow_mut();
        rows.retain(|name, row| {
            let keep = apps.iter().any(|a| a.name == *name);
            if !keep {
                row.root.destroy();
            }
            keep
        });
        let mut settled = true;
        for a in apps {
            let row = rows.entry(a.name.clone()).or_insert_with(|| {
                let (n1, n2) = (a.name.clone(), a.name.clone());
                let row = Row::new("audio-volume", Some((&a.name, &self.app_width)),
                    move |v| each_stream(&n1, |id| Cmd::Volume(Kind::App, id, v)),
                    move |on| each_stream(&n2, |id| Cmd::Mute(Kind::App, id, on)));
                self.app_box.pack(row.root, false);
                row.root.show_all();
                row
            });
            settled &= row.show(Some((a.volume, a.mute)));
        }
        self.no_apps.show(apps.is_empty());
        self.app_area.show(!apps.is_empty());
        settled
    }
}

fn send(cmd: Cmd) {
    ui(|u| u.send(cmd));
}

fn device_row(icon: &'static str, kind: Kind) -> Rc<Row> {
    let current = move |make: &dyn Fn(String) -> Cmd| ui(|u| {
        let st = u.state.borrow();
        if let Some(n) = if kind == Kind::Sink { &st.sink } else { &st.source } {
            u.send(make(n.name.clone()));
        }
    });
    Row::new(icon, None, move |v| current(&|n| Cmd::Volume(kind, n, v)), move |on| current(&|n| Cmd::Mute(kind, n, on)))
}

fn each_stream(app: &str, make: impl Fn(String) -> Cmd) {
    ui(|u| {
        for id in u.state.borrow().apps.iter().filter(|a| a.name == app).flat_map(|a| &a.ids) {
            u.send(make(id.clone()));
        }
    });
}

fn profile_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "output:analog-stereo+input:analog-stereo" => "Normal (Analog Stereo Duplex)",
        "output:analog-stereo" => "Sadece kulaklık, mikrofon kapalı",
        "pro-audio" => "Pro Audio",
        _ => return None,
    })
}

fn input_name(name: &str) -> &str {
    match name {
        "Rear Mic" => "Arka panel",
        "Front Mic" => "Ön panel",
        "Line" => "Line In (mavi giriş)",
        _ => name,
    }
}

fn main() {
    gtk::init("sound-mixer", "Ses Mikseri");
    let tx = audio::start(|st| gtk::post(move || ui(|u| u.show(st))));
    let u = Ui::build(tx);
    UI.with(|cell| assert!(cell.set(u).is_ok()));
    gtk::run();
}
