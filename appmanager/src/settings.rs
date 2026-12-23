//! Ustawienia AppManagera w `appmanager.json` katalogu konfiguracji pakietu (Linux `~/.config/vizrs`,
//! Windows `%APPDATA%\VizRS`, macOS `~/Library/Application Support/VizRS`): wybrany format paczki na Linuksie
//! wersje, o których już powiadomiliśmy, i zostawanie w zasobniku. Zapis atomowy (plik tymczasowy, `fsync`, `rename`); uszkodzony plik
//! = ustawienia domyślne (nie nadpisujemy go, dopóki użytkownik czegoś nie zmieni).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

use serde_json::{json, Value};

const MAX: u64 = 64 * 1024;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Settings {
    /// id aplikacji → klucz formatu (`deb`, `rpm`, `appimage`)
    pub linux_kind: BTreeMap<String, String>,
    /// id aplikacji → wersja, o której było powiadomienie
    pub notified: BTreeMap<String, String>,
    /// zakres instalacji: `system` (dla wszystkich) albo `user` (tylko dla mnie)
    pub scope: Option<String>,
    /// po zamknięciu okna program zostaje w zasobniku
    pub stay_in_tray: bool,
}

/// Katalog ustawień (`VIZRS_CONFIG` albo katalog konfiguracji użytkownika) – też w oknie „O programie”.
pub fn dir() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(p) = env("VIZRS_CONFIG") {
        return Some(p);
    }
    if cfg!(windows) {
        Some(env("APPDATA")?.join("VizRS"))
    } else if cfg!(target_os = "macos") {
        Some(env("HOME")?.join("Library/Application Support/VizRS"))
    } else {
        Some(
            env("XDG_CONFIG_HOME")
                .or_else(|| env("HOME").map(|h| h.join(".config")))?
                .join("vizrs"),
        )
    }
}

fn safe(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_~".contains(&b))
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return Settings::default();
        };
        let map = |k: &str| -> BTreeMap<String, String> {
            v[k].as_object()
                .map(|o| {
                    o.iter()
                        .take(32)
                        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                        .filter(|(k, v)| safe(k) && safe(v))
                        .collect()
                })
                .unwrap_or_default()
        };
        Settings {
            linux_kind: map("linuxKind"),
            notified: map("notified"),
            scope: v["scope"]
                .as_str()
                .filter(|s| *s == "system" || *s == "user")
                .map(str::to_string),
            stay_in_tray: v["stayInTray"].as_bool().unwrap_or(false),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(
            &json!({ "linuxKind": self.linux_kind, "notified": self.notified, "scope": self.scope, "stayInTray": self.stay_in_tray }),
        )
        .unwrap_or_default()
    }

    pub fn load() -> Settings {
        dir()
            .map(|d| d.join("appmanager.json"))
            .and_then(|p| std::fs::File::open(p).ok())
            .and_then(|f| {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::Read::take(f, MAX), &mut s).ok()?;
                Some(Settings::parse(&s))
            })
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let d = dir().ok_or_else(|| crate::lang::t("brak katalogu konfiguracji użytkownika"))?;
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        let p = d.join("appmanager.json");
        let tmp = d.join("appmanager.json.tmp");
        std::fs::File::create(&tmp)
            .and_then(|mut f| {
                f.write_all(self.to_json().as_bytes())?;
                f.sync_all()
            })
            .and_then(|_| std::fs::rename(&tmp, &p))
            .map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                format!("{}: {e}", p.display())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_garbage() {
        let mut s = Settings::default();
        s.linux_kind.insert("vizrs-trio".into(), "appimage".into());
        s.notified.insert("vizrs-cg-artist".into(), "26.11.14".into());
        s.scope = Some("user".into());
        s.stay_in_tray = true;
        assert_eq!(Settings::parse(&s.to_json()), s);
        assert_eq!(Settings::parse("nie json"), Settings::default());
        let bad = Settings::parse(r#"{"linuxKind":{"a b":"deb","ok":"x/y","dobre":"rpm"},"notified":{"x":5}}"#);
        assert_eq!(bad.linux_kind.len(), 1);
        assert_eq!(bad.linux_kind["dobre"], "rpm");
        assert!(bad.notified.is_empty());
        assert_eq!(Settings::parse(r#"{"scope":"root"}"#).scope, None);
    }
}
