//! Klavyeleri evdev'den okur (KDE kısayolları tuşun bırakıldığını bildirmediği için), tıklamaları
//! uinput sanal faresinden gönderir. Kendi thread'inde, tek bir ppoll döngüsüyle çalışır.
use crate::config::{Config, Hotkey, Mode, mod_mask};
use crate::keys;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{c_int, c_short, c_ulong};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, PipeReader, PipeWriter, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Tuşun basılı kalma süresi; bazı oyunlar çok kısa tıkları kaçırır
const HOLD: Duration = Duration::from_millis(15);
/// Yeni takılan klavyeler için tarama aralığı
const RESCAN: Duration = Duration::from_secs(2);
const MOUSE_NAME: &str = "autoclicker virtual mouse";

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const SYN_DROPPED: u16 = 3;
const KEY_ESC: u16 = 1;
const KEY_1: u16 = 2;
/// Sol ve sağ tık (BTN_LEFT, BTN_RIGHT)
const BUTTON_CODES: [u16; 2] = [0x110, 0x111];
const KEY_BYTES: usize = 0x300 / 8;

const O_NONBLOCK: c_int = 0o4000;
const POLLIN: c_short = 1;

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: c_short,
    revents: c_short,
}

#[repr(C)]
struct Timespec {
    sec: i64,
    nsec: i64,
}

unsafe extern "C" {
    fn ioctl(fd: c_int, req: c_ulong, ...) -> c_int;
    fn ppoll(fds: *mut PollFd, n: c_ulong, timeout: *const Timespec, sigmask: *const u8) -> c_int;
}

const fn ioc(dir: c_ulong, kind: u8, nr: c_ulong, size: usize) -> c_ulong {
    dir << 30 | (size as c_ulong) << 16 | (kind as c_ulong) << 8 | nr
}

fn check(r: c_int) -> io::Result<c_int> {
    if r < 0 { Err(io::Error::last_os_error()) } else { Ok(r) }
}

// ----------------------------------------------------------------------- aygıtlar

/// struct input_event (64 bit): zaman (16 bayt), tür, kod, değer
const EVENT: usize = 24;

fn encode(kind: u16, code: u16, value: i32) -> [u8; EVENT] {
    let mut b = [0; EVENT];
    b[16..18].copy_from_slice(&kind.to_ne_bytes());
    b[18..20].copy_from_slice(&code.to_ne_bytes());
    b[20..24].copy_from_slice(&value.to_ne_bytes());
    b
}

fn decode(b: &[u8]) -> (u16, u16, i32) {
    (u16::from_ne_bytes([b[16], b[17]]), u16::from_ne_bytes([b[18], b[19]]), i32::from_ne_bytes([b[20], b[21], b[22], b[23]]))
}

/// uinput'ta bir aygıt oluşturur; dosya kapanınca aygıt da kaybolur.
fn create_device(name: &str, keys: &[u16], rel: &[u16]) -> io::Result<File> {
    const SET_EVBIT: c_ulong = ioc(1, b'U', 100, 4);
    const SET_KEYBIT: c_ulong = ioc(1, b'U', 101, 4);
    const SET_RELBIT: c_ulong = ioc(1, b'U', 102, 4);
    const DEV_SETUP: c_ulong = ioc(1, b'U', 3, 92);
    const DEV_CREATE: c_ulong = ioc(0, b'U', 1, 0);
    let f = OpenOptions::new().write(true).open("/dev/uinput")?;
    let fd = f.as_raw_fd();
    let set = |req, bit: u16| check(unsafe { ioctl(fd, req, bit as c_int) });
    set(SET_EVBIT, EV_KEY)?;
    for k in keys {
        set(SET_KEYBIT, *k)?;
    }
    if !rel.is_empty() {
        set(SET_EVBIT, EV_REL)?;
    }
    for r in rel {
        set(SET_RELBIT, *r)?;
    }
    // struct uinput_setup: input_id (veri yolu USB, satıcı, ürün, sürüm), ad[80], ff_effects_max.
    // KDE aygıt ayarlarını bu kimlikle eşler, değiştirme.
    let mut setup = [0u8; 92];
    for (i, v) in [3u16, 1, 1, 1].into_iter().enumerate() {
        setup[i * 2..i * 2 + 2].copy_from_slice(&v.to_ne_bytes());
    }
    setup[8..8 + name.len()].copy_from_slice(name.as_bytes());
    check(unsafe { ioctl(fd, DEV_SETUP, setup.as_ptr()) })?;
    check(unsafe { ioctl(fd, DEV_CREATE) })?;
    Ok(f)
}

fn bit(bits: &[u8], code: u16) -> bool {
    bits[code as usize / 8] >> (code % 8) & 1 != 0
}

fn device_name(f: &File) -> String {
    let mut b = [0u8; 256];
    let n = unsafe { ioctl(f.as_raw_fd(), ioc(2, b'E', 0x06, b.len()), b.as_mut_ptr()) };
    let end = b.iter().position(|c| *c == 0).unwrap_or(0).min(n.max(0) as usize);
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// Klavye mi: "1" tuşu ve en az bir değiştirici tuşu var
fn is_keyboard(f: &File) -> bool {
    let mut b = [0u8; KEY_BYTES];
    let ok = unsafe { ioctl(f.as_raw_fd(), ioc(2, b'E', 0x20 + EV_KEY as c_ulong, b.len()), b.as_mut_ptr()) } >= 0;
    ok && bit(&b, KEY_1) && (0..256).any(|c| mod_mask(c) != 0 && bit(&b, c))
}

/// Şu an basılı tuşlar
fn pressed_keys(f: &File) -> HashSet<u16> {
    let mut b = [0u8; KEY_BYTES];
    unsafe { ioctl(f.as_raw_fd(), ioc(2, b'E', 0x18, b.len()), b.as_mut_ptr()) };
    (0..KEY_BYTES as u16 * 8).filter(|c| bit(&b, *c)).collect()
}

// ------------------------------------------------------------------- karar mantığı

/// Basılı tuşlardan hangi düğmenin tıklanacağını çıkarır; aygıtlardan ve saatten habersizdir.
struct Logic {
    cfg: Config,
    enabled: bool,
    /// Aç/kapa modunda tıklanan düğme
    active: Option<usize>,
    /// Son eşleşen kısayolun düğmesi (yeni basışı ayırt etmek için)
    last: Option<usize>,
    recording: bool,
    recorded: Option<Hotkey>,
}

impl Logic {
    fn new(cfg: Config) -> Logic {
        Logic { cfg, enabled: true, active: None, last: None, recording: false, recorded: None }
    }

    fn mods(held: &HashSet<u16>) -> u8 {
        held.iter().fold(0, |m, c| m | mod_mask(*c))
    }

    /// Basılı tuşlara uyan kısayolun düğmesi; birden çok uyarsa en çok değiştiricili olan
    fn matching(&self, held: &HashSet<u16>) -> Option<usize> {
        let mods = Self::mods(held);
        let mut best: Option<(u32, usize)> = None;
        for (i, hk) in self.cfg.bindings.iter().enumerate() {
            let Some(hk) = hk.filter(|h| held.contains(&h.key) && h.mods & !mods == 0) else { continue };
            if best.is_none_or(|(n, _)| hk.mods.count_ones() > n) {
                best = Some((hk.mods.count_ones(), i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn reset(&mut self, held: &HashSet<u16>) {
        self.active = None;
        self.last = self.matching(held);
    }

    /// Şu an tıklanacak düğme
    fn button(&self, held: &HashSet<u16>) -> Option<usize> {
        if !self.enabled || self.recording {
            None
        } else if self.cfg.mode == Mode::Toggle {
            self.active
        } else {
            self.matching(held)
        }
    }

    /// `held` olaydan sonraki durumdur. Kısayol kaydı bittiyse Some(kısayol), iptalse Some(None).
    fn key(&mut self, code: u16, down: bool, held: &HashSet<u16>) -> Option<Option<Hotkey>> {
        if self.recording {
            return self.record_key(code, down, held);
        }
        let now = self.matching(held);
        if self.cfg.mode == Mode::Toggle && self.enabled && now.is_some() && now != self.last {
            self.active = if self.active == now { None } else { now };
        }
        self.last = now;
        None
    }

    /// Kayıt: değiştiriciler + bir tuş basılır, hepsi bırakılınca biter; Esc iptal eder.
    fn record_key(&mut self, code: u16, down: bool, held: &HashSet<u16>) -> Option<Option<Hotkey>> {
        if down && code == KEY_ESC {
            self.record(false, held);
            return Some(None);
        }
        if down && mod_mask(code) == 0 && keys::name(code).is_some() {
            self.recorded = Some(Hotkey { mods: Self::mods(held), key: code });
        } else if !down && held.is_empty() && self.recorded.is_some() {
            let hk = self.recorded;
            self.record(false, held);
            return Some(hk);
        }
        None
    }

    fn record(&mut self, on: bool, held: &HashSet<u16>) {
        self.recording = on;
        self.recorded = None;
        self.reset(held);
    }
}

// --------------------------------------------------------------------------- döngü

pub enum Cmd {
    Configure(Config),
    Enable(bool),
    Record(bool),
}

pub enum Event {
    /// Dinlenen klavyelerin adları
    Keyboards(Vec<String>),
    /// Kaydedilen kısayol, iptalde None
    Recorded(Option<Hotkey>),
    Failed(String),
}

/// Arayüz tarafının tutamağı: işi kuyruğa koyup döngüyü borudan uyandırır.
#[derive(Clone)]
pub struct Handle(Arc<(Mutex<Vec<Cmd>>, PipeWriter)>);

impl Handle {
    pub fn send(&self, cmd: Cmd) {
        self.0.0.lock().unwrap().push(cmd);
        let _ = (&self.0.1).write_all(b"!");
    }
}

struct Keyboard {
    file: File,
    name: String,
    pressed: HashSet<u16>,
}

struct Clicker<F: Fn(Event)> {
    logic: Logic,
    mouse: File,
    wake: PipeReader,
    handle: Handle,
    emit: F,
    keyboards: BTreeMap<PathBuf, Keyboard>,
    /// Klavye olmadığı görülen aygıtlar (yol -> inode); her taramada yeniden açılmaz
    others: HashMap<PathBuf, u64>,
    scanned: bool,
    /// Basılı tutulan düğme ve bırakılacağı an
    down: Option<(u16, Instant)>,
    /// Bir sonraki tıkın en erken anı
    next: Instant,
}

/// Sanal fareyi oluşturur ve döngüyü başlatır; olaylar döngünün thread'inde bildirilir.
pub fn start(cfg: Config, emit: impl Fn(Event) + Send + 'static) -> io::Result<Handle> {
    spawn(cfg, create_device(MOUSE_NAME, &BUTTON_CODES, &[0, 1])?, emit)
}

fn spawn(cfg: Config, mouse: File, emit: impl Fn(Event) + Send + 'static) -> io::Result<Handle> {
    let (wake, waker) = io::pipe()?;
    let handle = Handle(Arc::new((Mutex::default(), waker)));
    let mut c = Clicker {
        logic: Logic::new(cfg), mouse, wake, handle: handle.clone(), emit, keyboards: BTreeMap::new(),
        others: HashMap::new(), scanned: false, down: None, next: Instant::now(),
    };
    thread::Builder::new().name("clicker".into()).spawn(move || {
        if let Err(e) = c.run() {
            (c.emit)(Event::Failed(e.to_string()));
        }
    })?;
    Ok(handle)
}

impl<F: Fn(Event)> Clicker<F> {
    fn held(&self) -> HashSet<u16> {
        self.keyboards.values().flat_map(|k| &k.pressed).copied().collect()
    }

    fn write_button(&mut self, code: u16, value: i32) -> io::Result<()> {
        let mut b = encode(EV_KEY, code, value).to_vec();
        b.extend(encode(EV_SYN, 0, 0));
        self.mouse.write_all(&b)
    }

    fn run(&mut self) -> io::Result<()> {
        let mut rescan = Instant::now();
        loop {
            let now = Instant::now();
            if now >= rescan {
                self.scan();
                rescan = now + RESCAN;
            }
            if let Some((code, until)) = self.down
                && now >= until
            {
                self.write_button(code, 0)?;
                self.down = None;
            }
            let mut deadline = rescan;
            if let Some((_, until)) = self.down {
                deadline = deadline.min(until);
            } else if let Some(i) = self.logic.button(&self.held()) {
                if now >= self.next {
                    self.write_button(BUTTON_CODES[i], 1)?;
                    self.down = Some((BUTTON_CODES[i], now + HOLD));
                    // Saniyede en fazla `cps` tık: her tık bir periyodun tamamını kullanır,
                    // bırakıp hemen yeniden basmak da hızı aşamaz.
                    self.next = now + Duration::from_secs_f64(1.0 / self.logic.cfg.cps);
                    deadline = deadline.min(now + HOLD);
                } else {
                    deadline = deadline.min(self.next);
                }
            }
            self.wait(deadline.saturating_duration_since(Instant::now()))?;
        }
    }

    /// Süre dolana ya da bir olay gelene kadar bekler, gelen olayları işler.
    fn wait(&mut self, timeout: Duration) -> io::Result<()> {
        let paths: Vec<PathBuf> = self.keyboards.keys().cloned().collect();
        let mut fds: Vec<PollFd> = std::iter::once(self.wake.as_raw_fd())
            .chain(self.keyboards.values().map(|k| k.file.as_raw_fd()))
            .map(|fd| PollFd { fd, events: POLLIN, revents: 0 })
            .collect();
        let ts = Timespec { sec: timeout.as_secs() as i64, nsec: timeout.subsec_nanos() as i64 };
        if let Err(e) = check(unsafe { ppoll(fds.as_mut_ptr(), fds.len() as c_ulong, &ts, std::ptr::null()) }) {
            return if e.kind() == ErrorKind::Interrupted { Ok(()) } else { Err(e) };
        }
        if fds[0].revents != 0 {
            self.commands()?;
        }
        for (path, fd) in paths.iter().zip(&fds[1..]) {
            if fd.revents != 0 {
                self.read_keyboard(path);
            }
        }
        Ok(())
    }

    fn commands(&mut self) -> io::Result<()> {
        let _ = self.wake.read(&mut [0; 64])?;
        let cmds = std::mem::take(&mut *self.handle.0.0.lock().unwrap());
        let held = self.held();
        for cmd in cmds {
            match cmd {
                Cmd::Configure(cfg) => {
                    self.logic.cfg = cfg;
                    self.logic.reset(&held);
                }
                Cmd::Enable(on) => {
                    self.logic.enabled = on;
                    self.logic.active = None;
                }
                Cmd::Record(on) => self.logic.record(on, &held),
            }
        }
        Ok(())
    }

    fn read_keyboard(&mut self, path: &PathBuf) {
        let mut buf = [0u8; EVENT * 64];
        loop {
            let Some(k) = self.keyboards.get_mut(path) else { return };
            let n = match k.file.read(&mut buf) {
                Ok(n) if n >= EVENT => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                _ => {
                    // Aygıt çıkarıldı
                    self.keyboards.remove(path);
                    self.logic.last = self.logic.matching(&self.held());
                    self.announce();
                    return;
                }
            };
            for ev in buf[..n].chunks_exact(EVENT) {
                let (kind, code, value) = decode(ev);
                let Some(k) = self.keyboards.get_mut(path) else { return };
                if kind == EV_SYN && code == SYN_DROPPED {
                    k.pressed = pressed_keys(&k.file); // çekirdek olay atladı, durumu baştan oku
                    self.logic.last = self.logic.matching(&self.held());
                    continue;
                }
                if kind != EV_KEY || value == 2 {
                    continue; // 2 = otomatik tekrar
                }
                if value == 1 { k.pressed.insert(code) } else { k.pressed.remove(&code) };
                if let Some(hk) = self.logic.key(code, value == 1, &self.held()) {
                    (self.emit)(Event::Recorded(hk));
                }
            }
        }
    }

    fn scan(&mut self) {
        let paths: Vec<(PathBuf, u64)> = fs::read_dir("/dev/input").into_iter().flatten().flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("event"))
            .filter_map(|e| Some((e.path(), e.metadata().ok()?.ino())))
            .collect();
        self.others.retain(|p, ino| paths.iter().any(|(q, i)| p == q && ino == i));
        let mut changed = !self.scanned;
        self.scanned = true;
        for (path, ino) in paths {
            if self.keyboards.contains_key(&path) || self.others.contains_key(&path) {
                continue;
            }
            // Açılamayan (izni olmayan) aygıt sonraki taramada yeniden denenir
            let Ok(file) = OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(&path) else { continue };
            let name = device_name(&file);
            if name == MOUSE_NAME || !is_keyboard(&file) {
                self.others.insert(path, ino);
                continue;
            }
            println!("klavye: {name} ({})", path.display());
            self.keyboards.insert(path, Keyboard { file, name, pressed: HashSet::new() });
            changed = true;
        }
        if changed {
            self.announce();
        }
    }

    fn announce(&self) {
        let mut names: Vec<String> = self.keyboards.values().map(|k| k.name.clone()).collect();
        names.sort();
        (self.emit)(Event::Keyboards(names));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    const CTRL: u16 = 29;
    const SHIFT: u16 = 42;

    /// Tuş dizisini uygular: +kod basış, -kod bırakış
    fn press(l: &mut Logic, held: &mut HashSet<u16>, seq: &[i32]) -> Option<Option<Hotkey>> {
        let mut out = None;
        for k in seq {
            let code = k.unsigned_abs() as u16;
            if *k > 0 { held.insert(code) } else { held.remove(&code) };
            out = l.key(code, *k > 0, held).or(out);
        }
        out
    }

    #[test]
    fn hold_mode() {
        let (mut l, mut h) = (Logic::new(Config::default()), HashSet::new());
        press(&mut l, &mut h, &[2]);
        assert_eq!(l.button(&h), None); // Ctrl yok
        press(&mut l, &mut h, &[97]); // sağ Ctrl de olur
        assert_eq!(l.button(&h), Some(0));
        press(&mut l, &mut h, &[-2, 3]);
        assert_eq!(l.button(&h), Some(1));
        l.enabled = false;
        assert_eq!(l.button(&h), None);
    }

    #[test]
    fn more_modifiers_win() {
        let hk = |mods, key| Some(Hotkey { mods, key });
        let (mut l, mut h) = (Logic::new(Config { bindings: [hk(1, 2), hk(3, 2)], ..Config::default() }), HashSet::new());
        press(&mut l, &mut h, &[CTRL as i32, 2]);
        assert_eq!(l.button(&h), Some(0));
        press(&mut l, &mut h, &[SHIFT as i32]);
        assert_eq!(l.button(&h), Some(1));
    }

    #[test]
    fn toggle_mode() {
        let (mut l, mut h) = (Logic::new(Config { mode: Mode::Toggle, ..Config::default() }), HashSet::new());
        press(&mut l, &mut h, &[29, 2, -2, -29]);
        assert_eq!(l.button(&h), Some(0)); // bırakınca sürer
        press(&mut l, &mut h, &[29, 3, -3]);
        assert_eq!(l.button(&h), Some(1)); // ötekine geçer
        press(&mut l, &mut h, &[3, -3, -29]);
        assert_eq!(l.button(&h), None);
    }

    #[test]
    fn recording() {
        let (mut l, mut h) = (Logic::new(Config::default()), HashSet::new());
        l.record(true, &h);
        assert_eq!(press(&mut l, &mut h, &[29, 42, -42, -29]), None); // yalnız değiştirici olmaz
        assert_eq!(press(&mut l, &mut h, &[29, 2]), None);
        assert_eq!(l.button(&h), None); // kayıtta tıklamaz
        assert_eq!(press(&mut l, &mut h, &[-2, -29]), Some(Some(Hotkey { mods: 1, key: 2 })));
        assert!(!l.recording);
        l.record(true, &h);
        assert_eq!(press(&mut l, &mut h, &[1]), Some(None));
        assert!(!l.recording);
    }

    /// Gerçek bir sanal klavyeyle uçtan uca; tıklar masaüstü yerine boruya gider.
    /// /dev/uinput izni ister:  cargo test -- --ignored
    #[test]
    #[ignore]
    fn real_keyboard() {
        const F24: u16 = 194;
        let (mut clicks, out) = io::pipe().unwrap();
        let (tx, rx) = channel();
        let cfg = Config { cps: 20.0, mode: Mode::Hold, bindings: [Some(Hotkey { mods: 0, key: F24 }), None] };
        let handle = spawn(cfg, File::from(std::os::fd::OwnedFd::from(out)), move |e| tx.send(e).unwrap()).unwrap();
        let name = "autoclicker test keyboard";
        // udev ancak ilk 31 tuşun hepsi olan aygıtı klavye sayıp izin verir
        let mut all: Vec<u16> = (1..=120).collect();
        all.push(F24);
        let mut kb = create_device(name, &all, &[]).unwrap();
        let wait_for = |present: bool| loop {
            match rx.recv_timeout(Duration::from_secs(8)).expect("klavye olayı gelmedi") {
                Event::Keyboards(k) if k.iter().any(|n| n == name) == present => break,
                _ => {}
            }
        };
        wait_for(true);
        let mut key = |v| kb.write_all(&[encode(EV_KEY, F24, v), encode(EV_SYN, 0, 0)].concat()).unwrap();
        key(1);
        thread::sleep(Duration::from_millis(1000));
        key(0);
        thread::sleep(Duration::from_millis(200));
        handle.send(Cmd::Enable(false));
        key(1);
        thread::sleep(Duration::from_millis(200));
        key(0);
        drop(kb);
        wait_for(false);

        let mut buf = vec![0; 1 << 16];
        let n = clicks.read(&mut buf).unwrap();
        let events: Vec<_> = buf[..n].chunks_exact(EVENT).map(decode).filter(|e| e.0 == EV_KEY).collect();
        println!("{} tık", events.len() / 2);
        assert!((19..=21).contains(&(events.len() / 2)), "{} tık", events.len() / 2);
        for pair in events.chunks(2) {
            assert_eq!(pair, [(EV_KEY, BUTTON_CODES[0], 1), (EV_KEY, BUTTON_CODES[0], 0)]);
        }
    }
}
