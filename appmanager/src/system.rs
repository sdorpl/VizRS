//! Instalacja systemowa, wykrywanie zainstalowanych aplikacji i uruchamianie.
//!
//! Instalacja idzie tą samą drogą co ręczna, więc aplikacja zainstalowana przez AppManagera nie różni się od
//! zainstalowanej samodzielnie (i AppManager widzi te zainstalowane ręcznie):
//! - Linux: `.deb` przez `pkexec apt-get install`, `.rpm` przez `pkexec dnf|zypper install`, AppImage przez
//!   `pkexec` do `/opt/vizrs/<id>.AppImage` z wpisem w menu i ikoną;
//! - Windows: instalator okna Trio z `/ALLUSERS` (pyta o zgodę administratora), `.msi` przez `msiexec` dla wszystkich;
//!   instalator NSIS okna panelu CG Playout ma tylko tryb dla bieżącego użytkownika;
//! - macOS: `.app` z obrazu `.dmg` do `/Applications` (bez uprawnień – przez okno hasła systemu).
//!
//! Polecenia dostają ścieżki jako osobne argumenty (bez składania powłoki z danych); identyfikatory i nazwy plików
//! pochodzą z katalogu wbudowanego w program, nie z sieci.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::catalog::{App, Kind};
use crate::platform::{LinuxPkg, Os, Platform};
use crate::version::Version;

#[derive(Debug, Clone, PartialEq)]
pub struct Installed {
    pub version: Option<Version>,
    /// skąd wiemy: „pakiet deb”, „/opt/vizrs”, „Programy i funkcje”…
    pub how: String,
    /// program do uruchomienia (Windows, AppImage, macOS – `.app`)
    pub path: Option<PathBuf>,
    /// format instalacji na Linuksie (aktualizacja domyślnie tym samym formatem)
    pub kind: Option<Kind>,
}

const OPT: &str = "/opt/vizrs";

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

// ---------- wykrywanie ----------

pub fn detect(app: &App, p: &Platform) -> Option<Installed> {
    match p.os {
        Os::Linux => detect_linux(app),
        Os::Windows => detect_windows(app),
        Os::Macos => detect_macos(app),
    }
}

fn detect_linux(app: &App) -> Option<Installed> {
    if let Some(pkg) = app.deb {
        if let Some(v) = output("dpkg-query", &["-W", "-f=${Status}\t${Version}", pkg]) {
            if let Some(ver) = v.strip_prefix("install ok installed\t") {
                return Some(Installed {
                    version: Version::parse(ver),
                    how: "pakiet .deb".into(),
                    path: None,
                    kind: Some(Kind::Deb),
                });
            }
        }
    }
    if let Some(pkg) = app.rpm {
        if let Some(v) = output("rpm", &["-q", "--qf", "%{VERSION}", pkg]) {
            return Some(Installed {
                // wydanie wstępne w rpm: 26.12.1~rc1
                version: Version::parse(&v.replace('~', "-")),
                how: "pakiet .rpm".into(),
                path: None,
                kind: Some(Kind::Rpm),
            });
        }
    }
    let img = Path::new(OPT).join(format!("{}.AppImage", app.id));
    img.is_file().then(|| {
        let ver = std::fs::read_to_string(Path::new(OPT).join(format!("{}.version", app.id))).ok();
        Installed {
            version: ver.as_deref().and_then(Version::parse),
            how: format!("AppImage w {OPT}"),
            path: Some(img),
            kind: Some(Kind::AppImage),
        }
    })
}

/// Wpisy „Programy i funkcje”: `reg query` dla komputera (64 i 32 bity) i bieżącego użytkownika.
fn detect_windows(app: &App) -> Option<Installed> {
    const ROOTS: [&str; 3] = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    for root in ROOTS {
        let Some(text) = output("reg", &["query", root, "/s", "/f", app.win_name, "/d"]) else {
            continue;
        };
        for entry in parse_reg(&text) {
            let name = entry.get("DisplayName").map(String::as_str).unwrap_or("");
            if !name.starts_with(app.win_name) {
                continue;
            }
            let key = entry.get("").cloned().unwrap_or_default();
            let full = output("reg", &["query", &key])
                .map(|t| parse_reg(&t))
                .and_then(|mut e| e.pop())
                .unwrap_or(entry);
            let dir = full
                .get("InstallLocation")
                .map(|s| s.trim_matches('"').to_string())
                .filter(|s| !s.is_empty());
            let exe = dir
                .map(PathBuf::from)
                .or_else(|| {
                    full.get("DisplayIcon").and_then(|i| {
                        Path::new(i.trim_matches('"').split(',').next()?)
                            .parent()
                            .map(Path::to_path_buf)
                    })
                })
                .map(|d| d.join(app.win_exe))
                .filter(|p| p.is_file());
            let how = if root.starts_with("HKCU") {
                "dla użytkownika"
            } else {
                "dla wszystkich"
            };
            return Some(Installed {
                version: full.get("DisplayVersion").and_then(|v| Version::parse(v)),
                how: format!("Programy i funkcje ({how})"),
                path: exe,
                kind: None,
            });
        }
    }
    None
}

/// Wynik `reg query`: klucz w polu `""`, potem wartości `nazwa → dane`.
fn parse_reg(text: &str) -> Vec<std::collections::HashMap<String, String>> {
    let mut out: Vec<std::collections::HashMap<String, String>> = Vec::new();
    for line in text.lines() {
        if line.starts_with("HKEY_") {
            let mut m = std::collections::HashMap::new();
            m.insert(String::new(), line.trim().to_string());
            out.push(m);
        } else if let (Some(cur), true) = (out.last_mut(), line.starts_with("    ")) {
            let parts: Vec<&str> = line.trim().splitn(3, "    ").collect();
            if parts.len() == 3 && parts[1].starts_with("REG_") {
                cur.insert(parts[0].to_string(), parts[2].trim().to_string());
            }
        }
    }
    out
}

fn mac_dirs() -> Vec<PathBuf> {
    let mut d = vec![PathBuf::from("/Applications")];
    if let Some(h) = std::env::var_os("HOME") {
        d.push(PathBuf::from(h).join("Applications"));
    }
    d
}

fn detect_macos(app: &App) -> Option<Installed> {
    mac_dirs()
        .into_iter()
        .map(|d| d.join(app.mac_app))
        .find(|p| p.is_dir())
        .map(|p| {
            let plist = p.join("Contents/Info");
            let v = output(
                "defaults",
                &["read", &plist.to_string_lossy(), "CFBundleShortVersionString"],
            );
            Installed {
                version: v.as_deref().and_then(Version::parse),
                how: format!("{}", p.parent().unwrap_or(&p).display()),
                path: Some(p),
                kind: None,
            }
        })
}

// ---------- działa? ----------

pub fn running(app: &App, p: &Platform) -> bool {
    match p.os {
        Os::Windows => output("tasklist", &["/FI", &format!("IMAGENAME eq {}", app.win_exe), "/NH"])
            .is_some_and(|t| t.to_ascii_lowercase().contains(&app.win_exe.to_ascii_lowercase())),
        _ => Command::new("pgrep")
            .args(["-x", app.process])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success()),
    }
}

// ---------- instalacja ----------

fn run(cmd: &mut Command) -> Result<(), String> {
    let o = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{:?}: {e}", cmd.get_program()))?;
    if o.status.success() {
        return Ok(());
    }
    // pkexec: 126 – odmowa / anulowane okno hasła, 127 – brak uprawnień
    if o.status.code() == Some(126) || o.status.code() == Some(127) {
        return Err("instalacja anulowana albo bez zgody administratora".into());
    }
    let err = String::from_utf8_lossy(&o.stderr);
    let tail: String = err
        .lines()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(" · ");
    Err(format!(
        "{:?} zakończył się kodem {}: {}",
        cmd.get_program(),
        o.status.code().unwrap_or(-1),
        tail.chars().take(400).collect::<String>()
    ))
}

pub fn install(app: &App, p: &Platform, kind: Kind, file: &Path, version: &Version, work: &Path) -> Result<(), String> {
    let f = file.to_str().ok_or("ścieżka paczki nie jest UTF-8")?;
    match kind {
        Kind::Deb => run(Command::new("pkexec").args(["apt-get", "install", "-y", "--allow-downgrades", f])),
        Kind::Rpm => match p.pkg {
            // paczki pakietu nie są podpisane kluczem RPM
            LinuxPkg::Zypper => {
                run(Command::new("pkexec").args(["zypper", "--non-interactive", "install", "--allow-unsigned-rpm", f]))
            }
            _ => run(Command::new("pkexec").args(["dnf", "install", "-y", "--nogpgcheck", f])),
        },
        Kind::AppImage => install_appimage(app, f, version, work),
        // instalatory proszą o zgodę administratora (UAC) – uruchomienie z podniesieniem uprawnień
        Kind::InnoSetup => run_elevated(f, &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/ALLUSERS"]),
        Kind::Msi => run(Command::new("msiexec").args(["/i", f, "/passive", "/norestart", "ALLUSERS=1"])),
        Kind::Nsis => run_elevated(f, &["/S"]),
        Kind::Dmg => install_dmg(app, f, work),
    }
}

/// Windows: program z podniesieniem uprawnień (okno UAC) przez `Start-Process -Verb RunAs`, czekanie na koniec
/// i jego kod. Ścieżka i argumenty to stałe z katalogu albo ścieżka pobrania – w apostrofach PowerShella (`'` → `''`).
fn run_elevated(file: &str, args: &[&str]) -> Result<(), String> {
    let q = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let list = args.iter().map(|a| q(a)).collect::<Vec<_>>().join(",");
    let script = format!(
        "$ErrorActionPreference='Stop'; try {{ $p = Start-Process -FilePath {} -ArgumentList {list} -Verb RunAs -Wait -PassThru; exit $p.ExitCode }} catch {{ Write-Error $_; exit 1223 }}",
        q(file)
    );
    let r = run(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]));
    match r {
        Err(e) if e.contains("kodem 1223") => Err("instalacja anulowana albo bez zgody administratora".into()),
        other => other,
    }
}

fn install_appimage(app: &App, file: &str, version: &Version, work: &Path) -> Result<(), String> {
    let desktop = work.join(format!("{}.desktop", app.id));
    let icon = work.join(format!("{}.png", app.id));
    let exec = format!("{OPT}/{}.AppImage", app.id);
    let args = app.args.join(" ");
    std::fs::write(
        &desktop,
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={exec} {args}\nIcon={}\nTerminal=false\nCategories=AudioVideo;Video;\n",
            app.name, app.about, app.id
        ),
    )
    .map_err(|e| format!("{}: {e}", desktop.display()))?;
    std::fs::write(&icon, app.icon).map_err(|e| format!("{}: {e}", icon.display()))?;
    let ver = work.join(format!("{}.version", app.id));
    std::fs::write(&ver, version.as_str()).map_err(|e| format!("{}: {e}", ver.display()))?;
    // jedno okno hasła: skrypt stały, dane wyłącznie jako argumenty pozycyjne ($1…)
    let script = r#"set -e
install -Dm755 "$1" "/opt/vizrs/$2.AppImage"
install -Dm644 "$3" "/opt/vizrs/$2.version"
install -Dm644 "$4" "/usr/share/applications/$2.desktop"
install -Dm644 "$5" "/usr/share/icons/hicolor/128x128/apps/$2.png"
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true"#;
    run(Command::new("pkexec")
        .args(["sh", "-c", script, "sh", file, app.id])
        .arg(&ver)
        .arg(&desktop)
        .arg(&icon))
}

fn install_dmg(app: &App, file: &str, work: &Path) -> Result<(), String> {
    let mnt = work.join("dmg");
    std::fs::create_dir_all(&mnt).map_err(|e| format!("{}: {e}", mnt.display()))?;
    let m = mnt.to_str().ok_or("ścieżka nie jest UTF-8")?;
    run(Command::new("hdiutil").args(["attach", file, "-nobrowse", "-readonly", "-mountpoint", m]))?;
    let res = (|| {
        let src = mnt.join(app.mac_app);
        if !src.is_dir() {
            return Err(format!("w obrazie nie ma {}", app.mac_app));
        }
        let dst = Path::new("/Applications").join(app.mac_app);
        let (s, d) = (src.to_string_lossy().into_owned(), dst.to_string_lossy().into_owned());
        // najpierw zwykłe kopiowanie (konto administratora pisze w /Applications), bez uprawnień – okno hasła systemu
        let direct = (|| {
            if dst.exists() {
                std::fs::remove_dir_all(&dst).map_err(|e| e.to_string())?;
            }
            run(Command::new("ditto").args([&s, &d]))
        })();
        if direct.is_err() {
            run(Command::new("osascript").args([
                "-e",
                "on run argv",
                "-e",
                "do shell script \"/bin/rm -rf \" & quoted form of item 2 of argv & \" && /usr/bin/ditto \" & quoted form of item 1 of argv & \" \" & quoted form of item 2 of argv with administrator privileges",
                "-e",
                "end run",
                &s,
                &d,
            ]))?;
        }
        Ok(())
    })();
    let _ = Command::new("hdiutil").args(["detach", m, "-quiet"]).status();
    res
}

// ---------- uruchamianie ----------

pub fn launch(app: &App, p: &Platform, inst: &Installed) -> Result<(), String> {
    let mut cmd = match (p.os, &inst.path) {
        (Os::Macos, Some(path)) => {
            let mut c = Command::new("open");
            c.arg("-a").arg(path);
            c
        }
        (Os::Linux, None) => {
            // z paczki .deb / .rpm
            let (prog, args) = app.linux_cmd.split_first().ok_or("brak programu do uruchomienia")?;
            let prog = if Path::new(prog).exists() {
                prog.to_string()
            } else {
                app.process.to_string()
            };
            let mut c = Command::new(prog);
            c.args(args);
            c
        }
        (_, Some(path)) => {
            let mut c = Command::new(path);
            c.args(app.args);
            c
        }
        (_, None) => return Err("nie znam ścieżki programu – otwórz go z menu systemu".into()),
    };
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{}: {e}", app.name))?;
    // proces potomny żyje dalej sam; wątek tylko go zbiera po zakończeniu (bez procesu-zombie)
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Powiadomienie systemowe (Linux – `notify-send`, macOS – Centrum powiadomień). Bez narzędzia – nic
/// (Windows: okno prosi o uwagę w pasku zadań – robi to interfejs). Tekst idzie jako argument, nie przez powłokę.
pub fn notify(title: &str, body: &str) {
    let r = if cfg!(target_os = "macos") {
        Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)",
                "-e",
                "end run",
                title,
                body,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    } else if cfg!(target_os = "linux") {
        Command::new("notify-send")
            .args(["-a", "VizRS AppManager", "-i", "vizrs-appmanager", title, body])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    } else {
        return;
    };
    if let Ok(mut c) = r {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
}

/// Strona w przeglądarce systemowej – tylko adresy `https://github.com/sdorpl/…` z katalogu.
pub fn open_url(url: &str) {
    if !url.starts_with("https://github.com/sdorpl/") || url.chars().any(|c| c.is_whitespace() || c == '"') {
        return;
    }
    let r = if cfg!(windows) {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if let Ok(mut c) = r {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
}

/// Katalog roboczy pobrań (usuwany po instalacji).
pub fn cache_dir() -> PathBuf {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        env("LOCALAPPDATA").map(|d| d.join("VizRS").join("AppManager"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Caches/VizRS AppManager"))
    } else {
        env("XDG_CACHE_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".cache")))
            .map(|d| d.join("vizrs-appmanager"))
    };
    base.unwrap_or_else(|| std::env::temp_dir().join("vizrs-appmanager"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_reg_query() {
        let t = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{5E6A}_is1\r\n    DisplayName    REG_SZ    VizRS Trio 26.11.16\r\n    DisplayVersion    REG_SZ    26.11.16\r\n    InstallLocation    REG_SZ    C:\\Program Files\\VizRS\\\r\n\r\nKoniec wyszukiwania: znaleziono 1.\r\n";
        let e = parse_reg(t);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0]["DisplayName"], "VizRS Trio 26.11.16");
        assert_eq!(e[0]["DisplayVersion"], "26.11.16");
        assert_eq!(e[0]["InstallLocation"], "C:\\Program Files\\VizRS\\");
        assert!(e[0][""].ends_with("_is1"));
    }
}
