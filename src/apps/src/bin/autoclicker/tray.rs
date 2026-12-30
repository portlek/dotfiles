//! Sistem tepsisi simgesi: StatusNotifierItem + menüsü (com.canonical.dbusmenu), D-Bus üzerinden.
use dotfiles_apps::gtk::{self, Bus, Service, Variant, quote};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const ITEM_PATH: &str = "/StatusNotifierItem";
const ITEM: &str = "org.kde.StatusNotifierItem";
const MENU_PATH: &str = "/MenuBar";
const MENU: &str = "com.canonical.dbusmenu";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";

const XML: &str = r#"<node>
<interface name="org.kde.StatusNotifierItem">
  <property name="Category" type="s" access="read"/><property name="Id" type="s" access="read"/>
  <property name="Title" type="s" access="read"/><property name="Status" type="s" access="read"/>
  <property name="WindowId" type="i" access="read"/><property name="IconThemePath" type="s" access="read"/>
  <property name="IconName" type="s" access="read"/><property name="IconPixmap" type="a(iiay)" access="read"/>
  <property name="OverlayIconName" type="s" access="read"/><property name="OverlayIconPixmap" type="a(iiay)" access="read"/>
  <property name="AttentionIconName" type="s" access="read"/><property name="AttentionIconPixmap" type="a(iiay)" access="read"/>
  <property name="AttentionMovieName" type="s" access="read"/><property name="ToolTip" type="(sa(iiay)ss)" access="read"/>
  <property name="ItemIsMenu" type="b" access="read"/><property name="Menu" type="o" access="read"/>
  <method name="ProvideXdgActivationToken"><arg type="s" direction="in"/></method>
  <method name="ContextMenu"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
  <method name="Activate"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
  <method name="SecondaryActivate"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
  <method name="Scroll"><arg type="i" direction="in"/><arg type="s" direction="in"/></method>
  <signal name="NewIcon"/><signal name="NewToolTip"/>
</interface>
<interface name="com.canonical.dbusmenu">
  <property name="Version" type="u" access="read"/><property name="TextDirection" type="s" access="read"/>
  <property name="Status" type="s" access="read"/><property name="IconThemePath" type="as" access="read"/>
  <method name="GetLayout"><arg type="i" direction="in"/><arg type="i" direction="in"/><arg type="as" direction="in"/>
    <arg type="u" direction="out"/><arg type="(ia{sv}av)" direction="out"/></method>
  <method name="GetGroupProperties"><arg type="ai" direction="in"/><arg type="as" direction="in"/><arg type="a(ia{sv})" direction="out"/></method>
  <method name="GetProperty"><arg type="i" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
  <method name="Event"><arg type="i" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="in"/><arg type="u" direction="in"/></method>
  <method name="EventGroup"><arg type="a(isvu)" direction="in"/><arg type="ai" direction="out"/></method>
  <method name="AboutToShow"><arg type="i" direction="in"/><arg type="b" direction="out"/></method>
  <method name="AboutToShowGroup"><arg type="ai" direction="in"/><arg type="ai" direction="out"/><arg type="ai" direction="out"/></method>
  <signal name="LayoutUpdated"><arg type="u"/><arg type="i"/></signal>
</interface>
</node>"#;

pub enum Action {
    /// Pencereyi aç; Wayland'de öne gelebilmesi için plasmashell'in verdiği xdg-activation anahtarı
    Show(String),
    ToggleEnabled,
    Quit,
}

const SHOW: i32 = 1;
const ENABLED: i32 = 2;
const SEPARATOR: i32 = 3;
const QUIT: i32 = 4;

struct Shared {
    icon: &'static str,
    /// Duraklatılmışken gösterilen soluk simge, IconPixmap yazımında
    faded: String,
    enabled: Cell<bool>,
    tooltip: RefCell<String>,
    revision: Cell<u32>,
    token: RefCell<String>,
    act: Box<dyn Fn(Action)>,
}

pub struct Tray {
    bus: Bus,
    shared: Rc<Shared>,
}

const NO_PIXMAP: &str = "@a(iiay) []";

impl Tray {
    /// `on_host`: sistem tepsisi var mı; başta ve her değiştiğinde çağrılır.
    pub fn new(icon: &'static str, act: impl Fn(Action) + 'static, on_host: impl Fn(bool) + 'static) -> Result<Tray, String> {
        let bus = Bus::session()?;
        let faded = gtk::faded_icon(icon, 48).map_or(NO_PIXMAP.to_owned(), |(w, h, px)| {
            let bytes: Vec<String> = px.iter().map(u8::to_string).collect();
            format!("[({w}, {h}, @ay [{}])]", bytes.join(","))
        });
        let shared = Rc::new(Shared {
            icon, faded, enabled: Cell::new(true), tooltip: RefCell::default(), revision: Cell::new(1),
            token: RefCell::default(), act: Box::new(act),
        });
        bus.export(ITEM_PATH, ITEM, XML, Item(shared.clone()))?;
        bus.export(MENU_PATH, MENU, XML, Menu(shared.clone()))?;
        // plasmashell yeniden başlarsa simge yeniden kaydedilir
        bus.watch(WATCHER, move |up| {
            if up {
                let name = Variant::parse(&format!("({},)", quote(&bus.name())));
                bus.send(WATCHER, "/StatusNotifierWatcher", WATCHER, "RegisterStatusNotifierItem", name);
            }
            on_host(up);
        });
        Ok(Tray { bus, shared })
    }

    pub fn update(&self, enabled: bool, tooltip: &str) {
        let s = &self.shared;
        if s.enabled.replace(enabled) != enabled {
            s.revision.set(s.revision.get() + 1);
            self.bus.emit(ITEM_PATH, ITEM, "NewIcon", None);
            let args = Variant::parse(&format!("(uint32 {}, 0)", s.revision.get()));
            self.bus.emit(MENU_PATH, MENU, "LayoutUpdated", Some(args));
        }
        if s.tooltip.replace(tooltip.to_owned()) != tooltip {
            self.bus.emit(ITEM_PATH, ITEM, "NewToolTip", None);
        }
    }

    pub fn notify(&self, text: &str) {
        let args = format!("(\"Autoclicker\", uint32 0, {}, \"Autoclicker\", {}, @as [], @a{{sv}} {{}}, -1)", quote(self.shared.icon), quote(text));
        self.bus.send("org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "Notify", Variant::parse(&args));
    }
}

struct Item(Rc<Shared>);

impl Item {
    fn property_text(&self, name: &str) -> Option<String> {
        let s = &self.0;
        Some(match name {
            "Category" => quote("ApplicationStatus"),
            "Id" => quote("autoclicker"),
            "Title" => quote("Autoclicker"),
            "Status" => quote("Active"),
            "WindowId" => "0".into(),
            // Ad doluysa Plasma onu kullanır; soluk simge için boş bırakılır
            "IconName" if s.enabled.get() || s.faded == NO_PIXMAP => quote(s.icon),
            "IconPixmap" if !s.enabled.get() => s.faded.clone(),
            "OverlayIconPixmap" | "AttentionIconPixmap" | "IconPixmap" => NO_PIXMAP.into(),
            "IconName" | "IconThemePath" | "OverlayIconName" | "AttentionIconName" | "AttentionMovieName" => quote(""),
            "ToolTip" => format!("(\"\", {NO_PIXMAP}, \"Autoclicker\", {})", quote(&s.tooltip.borrow())),
            "ItemIsMenu" => "false".into(),
            "Menu" => format!("objectpath {}", quote(MENU_PATH)),
            _ => return None,
        })
    }
}

impl Service for Item {
    fn call(&self, method: &str, args: &[Variant]) -> Option<Variant> {
        match method {
            "ProvideXdgActivationToken" => {
                self.0.token.replace(args.first()?.string()?);
            }
            "Activate" => (self.0.act)(Action::Show(self.0.token.take())),
            "SecondaryActivate" | "ContextMenu" | "Scroll" => {}
            _ => return None,
        }
        Some(Variant::parse("()"))
    }

    fn property(&self, name: &str) -> Option<Variant> {
        self.property_text(name).map(|t| Variant::parse(&t))
    }
}

struct Menu(Rc<Shared>);

impl Menu {
    fn item(&self, id: i32) -> Option<String> {
        Some(match id {
            0 => r#"{"children-display": <"submenu">}"#.into(),
            SHOW => r#"{"label": <"Ayarlar…">, "icon-name": <"configure">}"#.into(),
            ENABLED => format!(r#"{{"label": <"Etkin">, "toggle-type": <"checkmark">, "toggle-state": <{}>}}"#, self.0.enabled.get() as i32),
            SEPARATOR => r#"{"type": <"separator">}"#.into(),
            QUIT => r#"{"label": <"Çıkış">, "icon-name": <"application-exit">}"#.into(),
            _ => return None,
        })
    }

    fn event(&self, args: &[Variant]) {
        if args.get(1).and_then(Variant::string).as_deref() != Some("clicked") {
            return;
        }
        match args[0].int() {
            Some(SHOW) => (self.0.act)(Action::Show(self.0.token.take())),
            Some(ENABLED) => (self.0.act)(Action::ToggleEnabled),
            Some(QUIT) => (self.0.act)(Action::Quit),
            _ => {}
        }
    }
}

impl Service for Menu {
    fn call(&self, method: &str, args: &[Variant]) -> Option<Variant> {
        let reply = match method {
            "GetLayout" => {
                let parent = args.first()?.int()?;
                let children: Vec<String> = if parent == 0 {
                    (SHOW..=QUIT).filter_map(|i| Some(format!("<({i}, {}, @av [])>", self.item(i)?))).collect()
                } else {
                    Vec::new()
                };
                format!("(uint32 {}, ({parent}, {}, @av [{}]))", self.0.revision.get(), self.item(parent)?, children.join(", "))
            }
            "GetGroupProperties" => {
                let mut ids: Vec<i32> = args.first()?.children().iter().filter_map(Variant::int).collect();
                if ids.is_empty() {
                    ids = (0..=QUIT).collect();
                }
                let items: Vec<String> = ids.into_iter().filter_map(|i| Some(format!("({i}, {})", self.item(i)?))).collect();
                format!("(@a(ia{{sv}}) [{}],)", items.join(", "))
            }
            "Event" => {
                self.event(args);
                "()".into()
            }
            "EventGroup" => {
                for e in args.first()?.children() {
                    self.event(&e.children());
                }
                "(@ai [],)".into()
            }
            "AboutToShow" => "(false,)".into(),
            "AboutToShowGroup" => "(@ai [], @ai [])".into(),
            _ => return None,
        };
        Some(Variant::parse(&reply))
    }

    fn property(&self, name: &str) -> Option<Variant> {
        Some(Variant::parse(match name {
            "Version" => "uint32 3",
            "TextDirection" => "\"ltr\"",
            "Status" => "\"normal\"",
            "IconThemePath" => "@as []",
            _ => return None,
        }))
    }
}
