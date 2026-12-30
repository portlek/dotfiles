//! Kısayollar ve ayar dosyası (~/.config/autoclicker/config.json).
use crate::keys;
use dotfiles_apps::json::Json;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub const CPS_MIN: f64 = 0.5;
/// Üst sınır HOLD yüzünden en fazla 1/HOLD ≈ 66 olabilir
pub const CPS_MAX: f64 = 60.0;

/// (ayar dosyasındaki ad, görünen ad, sol tuş, sağ tuş); maskedeki bit = sıra
pub const MODS: [(&str, &str, u16, u16); 4] =
    [("CTRL", "Ctrl", 29, 97), ("SHIFT", "Shift", 42, 54), ("ALT", "Alt", 56, 100), ("META", "Meta", 125, 126)];

/// Değiştirici tuşun maskesi; değiştirici değilse 0
pub fn mod_mask(code: u16) -> u8 {
    MODS.iter().position(|m| code == m.2 || code == m.3).map_or(0, |i| 1 << i)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hotkey {
    pub mods: u8,
    pub key: u16,
}

impl Hotkey {
    fn mod_names(self, pick: impl Fn(usize) -> &'static str) -> impl Iterator<Item = &'static str> {
        (0..MODS.len()).filter(move |i| self.mods >> i & 1 != 0).map(pick)
    }

    pub fn label(self) -> String {
        let mut parts: Vec<String> = self.mod_names(|i| MODS[i].1).map(str::to_owned).collect();
        parts.push(keys::label(self.key));
        parts.join("+")
    }
}

pub fn label(hk: Option<Hotkey>) -> String {
    hk.map_or("Yok".to_owned(), Hotkey::label)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Kısayol basılıyken
    Hold,
    /// Bir bas başlat, tekrar bas durdur
    Toggle,
}

impl Mode {
    pub fn name(self) -> &'static str {
        if self == Mode::Hold { "hold" } else { "toggle" }
    }

    pub fn from_name(s: &str) -> Option<Mode> {
        [Mode::Hold, Mode::Toggle].into_iter().find(|m| m.name() == s)
    }
}

pub const BUTTONS: [&str; 2] = ["left", "right"];

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    pub cps: f64,
    pub mode: Mode,
    /// Sol ve sağ tıkın kısayolu
    pub bindings: [Option<Hotkey>; 2],
}

impl Default for Config {
    fn default() -> Self {
        let ctrl = |key| Some(Hotkey { mods: 1, key });
        Config { cps: 10.0, mode: Mode::Hold, bindings: [ctrl(2), ctrl(3)] }
    }
}

pub fn path() -> PathBuf {
    let dir = env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&env::var_os("HOME").unwrap_or_default()).join(".config"));
    dir.join("autoclicker/config.json")
}

fn hotkey(j: &Json) -> Option<Hotkey> {
    let key = keys::code(j.get("key").str()?).filter(|c| mod_mask(*c) == 0)?;
    let Json::Arr(names) = j.get("mods") else { return None };
    let mut mods = 0;
    for m in names {
        mods |= 1 << MODS.iter().position(|(n, ..)| Some(*n) == m.str())?;
    }
    Some(Hotkey { mods, key })
}

impl Config {
    /// Geçersiz alanlar varsayılanda kalır.
    fn from_json(j: &Json) -> Config {
        let mut c = Config::default();
        if let Some(cps) = j.get("cps").num().filter(|n| (CPS_MIN..=CPS_MAX).contains(n)) {
            c.cps = cps;
        }
        if let Some(m) = j.get("mode").str().and_then(Mode::from_name) {
            c.mode = m;
        }
        for (i, name) in BUTTONS.iter().enumerate() {
            match j.get("bindings").obj().iter().find(|(k, _)| k == name) {
                Some((_, Json::Null)) => c.bindings[i] = None,
                Some((_, v)) => c.bindings[i] = hotkey(v).or(c.bindings[i]),
                None => {}
            }
        }
        c
    }

    fn to_json(&self) -> String {
        let binding = |hk: Option<Hotkey>| match hk {
            None => "null".to_owned(),
            Some(h) => {
                let mods: Vec<String> = h.mod_names(|i| MODS[i].0).map(|m| format!("\"{m}\"")).collect();
                format!("{{\"mods\": [{}], \"key\": \"{}\"}}", mods.join(", "), keys::name(h.key).unwrap_or(""))
            }
        };
        format!(
            "{{\n  \"cps\": {:?},\n  \"mode\": \"{}\",\n  \"bindings\": {{\n    \"left\": {},\n    \"right\": {}\n  }}\n}}\n",
            self.cps, self.mode.name(), binding(self.bindings[0]), binding(self.bindings[1]))
    }

    pub fn load(path: &Path) -> Config {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Config::default(),
            Err(e) => {
                eprintln!("ayar dosyası okunamadı, varsayılanlar kullanılıyor: {e}");
                return Config::default();
            }
        };
        match Json::parse(&text) {
            Ok(j) => Config::from_json(&j),
            Err(e) => {
                eprintln!("ayar dosyası bozuk, varsayılanlar kullanılıyor: {e}");
                Config::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.to_json())?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(s: &str) -> Config {
        Config::from_json(&Json::parse(s).unwrap())
    }

    #[test]
    fn round_trip() {
        let c = Config { cps: 12.5, mode: Mode::Toggle, bindings: [None, Some(Hotkey { mods: 0b1010, key: 66 })] };
        assert_eq!(read(&c.to_json()), c);
        assert_eq!(read(&Config::default().to_json()), Config::default());
        assert_eq!(label(c.bindings[1]), "Shift+Meta+F8");
        assert_eq!(label(None), "Yok");
    }

    #[test]
    fn reads_file_of_python_version() {
        let c = read("{\n \"cps\": 10.0, \"mode\": \"hold\", \"bindings\": {\"left\": {\"mods\": [\"CTRL\"], \"key\": \"KEY_1\"}, \"right\": {\"mods\": [\"CTRL\"], \"key\": \"KEY_2\"}}}");
        assert_eq!(c, Config::default());
    }

    #[test]
    fn invalid_fields_fall_back() {
        let c = read(r#"{"cps": 900, "mode": "x", "bindings": {"left": {"mods": ["HYPER"], "key": "KEY_1"}, "right": {"mods": [], "key": "KEY_LEFTCTRL"}}}"#);
        assert_eq!(c, Config::default());
        assert_eq!(read("[]"), Config::default());
    }
}
