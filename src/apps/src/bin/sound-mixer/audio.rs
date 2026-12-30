//! Ses sunucusu ve ses kartı: pactl ile okunur/ayarlanır, mikrofonun girişi ve donanım
//! kazancı (boost) kartın mikserinde olduğundan amixer ile.
//!
//! Hepsi kendi thread'inde çalışır; ses sunucusu takılsa da pencere donmaz.
use dotfiles_apps::json::Json;
use std::collections::VecDeque;
use std::ffi::{c_int, c_ulong};
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Sink,
    Source,
    App,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Sink => "sink",
            Kind::Source => "source",
            Kind::App => "sink-input",
        }
    }
}

#[derive(Debug)]
pub enum Cmd {
    Refresh,
    Volume(Kind, String, u32),
    Mute(Kind, String, bool),
    Default(Kind, String),
    Profile { card: String, profile: String },
    /// Kart mikserindeki bir ayar: kart, ad, değer
    Mixer(String, String, String),
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Node {
    pub name: String,
    pub description: String,
    pub volume: u32,
    pub mute: bool,
    device: String,
    alsa_card: Option<String>,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct App {
    pub name: String,
    /// Aynı uygulamanın bütün akışları birlikte ayarlanır
    pub ids: Vec<String>,
    pub volume: u32,
    pub mute: bool,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct State {
    /// Ses sunucusuna ulaşılabildi mi
    pub online: bool,
    pub sinks: Vec<Node>,
    pub sources: Vec<Node>,
    pub sink: Option<Node>,
    pub source: Option<Node>,
    pub card: Option<String>,
    /// (açıklama, ad)
    pub profiles: Vec<(String, String)>,
    pub profile: Option<String>,
    pub alsa_card: Option<String>,
    pub inputs: Vec<String>,
    pub input: Option<String>,
    pub boost: Option<Boost>,
    pub apps: Vec<App>,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Boost {
    pub control: String,
    pub level: u32,
    pub max: u32,
}

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn read() -> State {
    let json = |what| Json::parse(&run("pactl", &["--format=json", what])?).ok();
    let mut st = match (json("list"), json("info")) {
        (Some(list), Some(info)) => parse(&list, &info),
        _ => return State::default(),
    };
    if let Some(card) = st.alsa_card.clone() {
        read_mixer(&card, &mut st);
    }
    st
}

fn volume(node: &Json) -> u32 {
    let max = node.get("volume").obj().iter().filter_map(|(_, c)| c.get("value").num()).fold(0.0, f64::max);
    (max * 100.0 / 65536.0).round() as u32
}

fn parse(list: &Json, info: &Json) -> State {
    let nodes = |key: &str| -> Vec<Node> {
        list.get(key).arr().iter()
            .filter(|n| n.get("monitor_source").str().unwrap_or("").is_empty() || key == "sinks")
            .map(|n| Node {
                name: n.get("name").string(),
                description: n.get("description").string(),
                volume: volume(n),
                mute: n.get("mute").is_true(),
                device: n.get("properties").get("device.name").string(),
                alsa_card: n.get("properties").get("alsa.card").str().map(str::to_owned),
            })
            .collect()
    };
    let (sinks, sources) = (nodes("sinks"), nodes("sources"));
    let default = |nodes: &[Node], key: &str| nodes.iter().find(|n| Some(n.name.as_str()) == info.get(key).str()).cloned();
    let sink = default(&sinks, "default_sink_name");
    let source = default(&sources, "default_source_name");

    let device = [&sink, &source].into_iter().flatten().map(|n| &n.device).find(|d| !d.is_empty());
    let card = list.get("cards").arr().iter().find(|c| c.get("name").str() == device.map(String::as_str) && device.is_some());
    let profile = card.map(|c| c.get("active_profile").string());
    let profiles = card.map_or(&[][..], |c| c.get("profiles").obj()).iter()
        .filter(|(name, p)| {
            Some(name) == profile.as_ref() || p.get("available").is_true() && p.get("sinks").num() > Some(0.0)
        })
        .map(|(name, p)| (p.get("description").string(), name.clone()))
        .collect();

    let mut apps: Vec<App> = Vec::new();
    for s in list.get("sink_inputs").arr() {
        let p = s.get("properties");
        if p.get("media.role").str() == Some("event") {
            continue; // bildirim sesleri bir an görünüp kaybolmasın
        }
        let name = [p.get("application.name"), p.get("media.name")].into_iter()
            .filter_map(Json::str).find(|n| !n.is_empty()).unwrap_or("Bilinmeyen").to_owned();
        let id = s.get("index").num().unwrap_or(0.0).to_string();
        match apps.iter_mut().find(|a| a.name == name) {
            Some(a) => a.ids.push(id),
            None => apps.push(App { name, ids: vec![id], volume: volume(s), mute: s.get("mute").is_true() }),
        }
    }

    State {
        online: true,
        alsa_card: source.as_ref().and_then(|s| s.alsa_card.clone()),
        card: card.map(|c| c.get("name").string()),
        sinks, sources, sink, source, profile, profiles, apps,
        ..State::default()
    }
}

fn quoted(s: &str) -> Vec<String> {
    s.split('\'').skip(1).step_by(2).map(str::to_owned).collect()
}

/// `amixer sget` çıktısında "  <ad>:" ile başlayan satırın devamı
fn field<'a>(out: &'a str, name: &str) -> Option<&'a str> {
    out.lines().find_map(|l| l.trim_start().strip_prefix(name)?.strip_prefix(':'))
}

fn parse_boost(control: &str, out: &str) -> Option<Boost> {
    let max = field(out, "Limits")?.split('-').next_back()?.trim().parse().ok()?;
    let level = field(out, "Front Left").or_else(|| field(out, "Mono"))?.split_whitespace().find_map(|w| w.parse().ok())?;
    Some(Boost { control: control.to_owned(), level, max })
}

fn read_mixer(card: &str, st: &mut State) {
    let get = |control: &str| run("amixer", &["-c", card, "sget", control]);
    if let Some(out) = get("Input Source") {
        st.inputs = field(&out, "Items").map(quoted).unwrap_or_default();
        st.input = field(&out, "Item0").and_then(|s| quoted(s).into_iter().next());
    }
    let control = st.input.as_ref().map_or("Mic Boost".to_owned(), |i| format!("{i} Boost"));
    st.boost = get(&control).and_then(|out| parse_boost(&control, &out));
}

/// Üst üste gelen kaydırıcı değerlerinden yalnızca sonuncusu uygulanır.
fn coalesce(cmds: impl Iterator<Item = Cmd>) -> Vec<Cmd> {
    let mut out: Vec<Cmd> = Vec::new();
    for cmd in cmds {
        match &cmd {
            Cmd::Refresh => continue, // her turun sonunda zaten okunur
            Cmd::Volume(kind, id, _) => out.retain(|c| !matches!(c, Cmd::Volume(k, i, _) if k == kind && i == id)),
            _ => {}
        }
        out.push(cmd);
    }
    out
}

fn set_volume(kind: Kind, id: &str, v: u32) {
    run("pactl", &[&format!("set-{}-volume", kind.word()), id, &format!("{v}%")]);
}

fn set_mute(kind: Kind, id: &str, on: bool) {
    run("pactl", &[&format!("set-{}-mute", kind.word()), id, if on { "1" } else { "0" }]);
}

struct Worker<F: Fn(State)> {
    rx: Receiver<Cmd>,
    queue: VecDeque<Cmd>,
    show: F,
}

impl<F: Fn(State)> Worker<F> {
    fn drain(&mut self) {
        self.queue.extend(self.rx.try_iter());
    }

    fn run(mut self) {
        loop {
            if self.queue.is_empty() {
                match self.rx.recv() {
                    Ok(cmd) => self.queue.push_back(cmd),
                    Err(_) => return,
                }
            }
            if matches!(self.queue[0], Cmd::Refresh) {
                thread::sleep(Duration::from_millis(30)); // olaylar kümeler hâlinde gelir
            }
            self.drain();
            for cmd in coalesce(std::mem::take(&mut self.queue).into_iter()) {
                match cmd {
                    Cmd::Refresh => {}
                    Cmd::Volume(kind, id, v) => set_volume(kind, &id, v),
                    Cmd::Mute(kind, id, on) => set_mute(kind, &id, on),
                    Cmd::Default(kind, name) => {
                        run("pactl", &[&format!("set-default-{}", kind.word()), &name]);
                    }
                    Cmd::Profile { card, profile } => self.switch_profile(&card, &profile),
                    Cmd::Mixer(card, control, value) => {
                        run("amixer", &["-q", "-c", &card, "sset", &control, &value]);
                    }
                }
            }
            (self.show)(read());
        }
    }

    /// Profili değiştirir, sesi yeni profile taşır. WirePlumber yeni profilin kayıtlı sesini
    /// aygıt belirdikten biraz sonra yükler; o yüzden eski ses 1,5 saniye boyunca, değiştikçe
    /// yeniden yazılır. Bu arada kullanıcı bir şeye dokunursa bırakılır.
    fn switch_profile(&mut self, card: &str, profile: &str) {
        let before = read();
        if before.card.as_deref() != Some(card) || before.profile.as_deref() == Some(profile) {
            return;
        }
        run("pactl", &["set-card-profile", card, profile]);
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(150));
            self.drain();
            if self.queue.iter().any(|c| !matches!(c, Cmd::Refresh)) {
                return;
            }
            let mut st = read();
            if st.card.as_deref() == Some(card) && st.profile.as_deref() == Some(profile) {
                carry(Kind::Sink, &before.sink, &mut st.sink, card);
                carry(Kind::Source, &before.source, &mut st.source, card);
            }
            (self.show)(st);
        }
    }
}

fn carry(kind: Kind, old: &Option<Node>, new: &mut Option<Node>, card: &str) {
    let (Some(old), Some(new)) = (old, new) else { return };
    if new.device != card {
        return;
    }
    if new.volume != old.volume {
        set_volume(kind, &new.name, old.volume);
        new.volume = old.volume;
    }
    if new.mute != old.mute {
        set_mute(kind, &new.name, old.mute);
        new.mute = old.mute;
    }
}

/// `pactl subscribe` satırı pencereyi ilgilendiriyor mu? "client" olayları atlanır: kendi
/// pactl çağrılarımız da onları üretir, sonsuz döngü olurdu.
fn relevant(event: &str) -> bool {
    let what = event.split(" on ").nth(1).and_then(|s| s.split([' ', '#']).next());
    matches!(what, Some("sink" | "source" | "sink-input" | "server" | "card"))
}

/// Değişiklikleri dinler; ses sunucusu yeniden başlarsa bağlantı kopar, tekrar bağlanır.
fn listen(tx: Sender<Cmd>) {
    unsafe extern "C" {
        fn prctl(op: c_int, ...) -> c_int;
    }
    const PR_SET_PDEATHSIG: c_int = 1;
    const SIGTERM: c_ulong = 15;
    loop {
        let mut cmd = Command::new("pactl");
        cmd.arg("subscribe").env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        // Uygulama nasıl kapanırsa kapansın pactl arkada kalmasın
        unsafe {
            cmd.pre_exec(|| {
                prctl(PR_SET_PDEATHSIG, SIGTERM);
                Ok(())
            })
        };
        if let Ok(mut child) = cmd.spawn() {
            // Bağlanana kadar olanlar kaçmış olabilir
            if tx.send(Cmd::Refresh).is_err() {
                return;
            }
            for line in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
                if relevant(&line) && tx.send(Cmd::Refresh).is_err() {
                    return;
                }
            }
            let _ = child.wait();
        }
        if tx.send(Cmd::Refresh).is_err() {
            return;
        }
        thread::sleep(Duration::from_secs(1));
    }
}

/// `show` her yeni durumda, ses thread'inde çağrılır.
pub fn start(show: impl Fn(State) + Send + 'static) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let events = tx.clone();
    thread::spawn(move || listen(events));
    thread::spawn(move || Worker { rx, queue: VecDeque::new(), show }.run());
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events() {
        assert!(relevant("Event 'new' on sink-input #7613"));
        assert!(relevant("Event 'change' on server #0"));
        assert!(relevant("Event 'change' on server"));
        assert!(!relevant("Event 'new' on client #7425"));
        assert!(!relevant("Event 'new' on source-output #7425"));
    }

    #[test]
    fn amixer() {
        let src = "Simple mixer control 'Input Source',0\n  Capabilities: cenum\n  Items: 'Rear Mic' 'Front Mic' 'Line'\n  Item0: 'Front Mic'\n";
        assert_eq!(field(src, "Items").map(quoted).unwrap(), ["Rear Mic", "Front Mic", "Line"]);
        assert_eq!(field(src, "Item0").map(quoted).unwrap(), ["Front Mic"]);
        let boost = "Simple mixer control 'Rear Mic Boost',0\n  Capabilities: volume\n  Playback channels: Front Left - Front Right\n  Limits: 0 - 3\n  Front Left: 2 [67%] [20.00dB]\n  Front Right: 2 [67%] [20.00dB]\n";
        assert_eq!(parse_boost("x", boost), Some(Boost { control: "x".into(), level: 2, max: 3 }));
        assert_eq!(parse_boost("x", src), None);
    }

    #[test]
    fn last_volume_wins() {
        let v = |n| Cmd::Volume(Kind::Sink, "a".into(), n);
        let out = coalesce([v(1), Cmd::Refresh, Cmd::Mute(Kind::Sink, "a".into(), true), v(2), Cmd::Volume(Kind::Sink, "b".into(), 9), v(3)].into_iter());
        assert_eq!(format!("{out:?}"), r#"[Mute(Sink, "a", true), Volume(Sink, "b", 9), Volume(Sink, "a", 3)]"#);
    }

    #[test]
    fn state() {
        let node = |name: &str, extra: &str| format!(r#"{{"name":"{name}","description":"D","mute":false,"volume":{{"l":{{"value":32768}},"r":{{"value":45875}}}},"properties":{{"device.name":"kart","alsa.card":"1"}}{extra}}}"#);
        let list = format!(
            r#"{{"sinks":[{}],"sources":[{},{}],"cards":[{{"name":"kart","active_profile":"pro","profiles":{{
                "off":{{"description":"Off","sinks":0,"available":true}},"pro":{{"description":"Pro","sinks":1,"available":true}},
                "yok":{{"description":"Yok","sinks":1,"available":false}}}}}}],
                "sink_inputs":[{{"index":1,"mute":true,"properties":{{"application.name":"A"}}}},{{"index":2,"properties":{{"application.name":"A"}}}},
                {{"index":3,"properties":{{"application.name":"B","media.role":"event"}}}}]}}"#,
            node("out", r#","monitor_source":"out.monitor""#), node("out.monitor", r#","monitor_source":"out""#), node("mic", r#","monitor_source":"""#));
        let st = parse(&Json::parse(&list).unwrap(), &Json::parse(r#"{"default_sink_name":"out","default_source_name":"mic"}"#).unwrap());
        assert_eq!(st.sink.unwrap().volume, 70);
        assert_eq!(st.sources.len(), 1);
        assert_eq!(st.profiles, [("Pro".to_owned(), "pro".to_owned())]);
        assert_eq!(st.apps, [App { name: "A".into(), ids: vec!["1".into(), "2".into()], volume: 0, mute: true }]);
        assert_eq!(st.alsa_card.as_deref(), Some("1"));
    }
}
