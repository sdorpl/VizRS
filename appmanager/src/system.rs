//! Instalacja systemowa, wykrywanie zainstalowanych aplikacji i uruchamianie.
//!
//! Instalacja idzie tą samą drogą co ręczna, więc aplikacja zainstalowana przez AppManagera nie różni się od
//! zainstalowanej samodzielnie (i AppManager widzi te zainstalowane ręcznie):
//! - Linux: `.deb` przez `pkexec apt-get install`, `.rpm` przez `pkexec dnf|zypper install`, AppImage przez
//!   `pkexec` do `/opt/vizrs/<id>.AppImage` z wpisem w menu i ikoną;
//! - Windows: instalator okna Trio z `/ALLUSERS` i `.msi` przez `msiexec` dla wszystkich (oba z oknem UAC);
//!   instalator NSIS okna panelu CG Playout ma tylko tryb dla bieżącego użytkownika;
//! - macOS: `.app` z obrazu `.dmg` do `/Applications` (bez uprawnień – przez okno hasła systemu).
//!
//! AppImage spoza AppManagera (Gear Lever, AppImageLauncher, pobrany ręcznie) rozpoznaje po nazwie albo informacji
//! o aktualizacji (`.upd_info`, [`crate::appimage`]) i aktualizuje na miejscu – jak menedżer AppImage, bez drugiej kopii.
//! Podobnie pozostałe formaty:
//! - `.deb` / `.rpm`: pakiet pod dawną nazwą (`viz-rs-live`) albo inny pakiet z programem aplikacji (`dpkg -S`,
//!   `rpm -qf`) – aktualizacja instaluje pakiet pod bieżącą nazwą i usuwa tamten w tym samym kroku;
//! - Windows: wpis „Programy i funkcje” pod dawną nazwą (VizRS Live) albo program w typowym katalogu instalacji bez
//!   wpisu (wersja z zasobu VERSIONINFO pliku `.exe`);
//! - macOS: `.app` przemianowana albo poza `/Applications` – po `CFBundleIdentifier` (Spotlight i znane katalogi);
//!   z bieżącym identyfikatorem aktualizowana na miejscu, pod dawnym – nowa obok.
//!
//! Polecenia dostają ścieżki jako osobne argumenty (bez składania powłoki z danych); identyfikatory i nazwy plików
//! pochodzą z katalogu wbudowanego w program, nie z sieci.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::appimage;
use crate::catalog::{App, Kind, Scope};
use crate::lang::{t, tf};
use crate::platform::{LinuxPkg, Os, Platform};
use crate::release::{self, Release};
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
    /// instalacja tylko dla bieżącego użytkownika (katalog domowy, `HKCU`, `~/Applications`)
    pub user: bool,
    /// AppImage spoza AppManagera (pobrany ręcznie, Gear Lever, AppImageLauncher) – aktualizacja podmienia ten plik
    /// na miejscu, bez drugiej kopii
    pub foreign: bool,
    /// wersja nieznana, a plik różni się od AppImage najnowszego wydania (suma SHA-256) – jest aktualizacja
    pub outdated: bool,
    /// instalacja pod dawną albo obcą nazwą: pakiet `.deb` / `.rpm` (aktualizacja go zastępuje), nazwa w „Programach
    /// i funkcjach” albo identyfikator `.app` (nowa wersja staje obok)
    pub legacy: Option<String>,
}

const OPT: &str = "/opt/vizrs";

/// Polecenie bez okna: na Windows program konsolowy (`reg`, `tasklist`, `powershell`, `msiexec`) uruchomiony z okna
/// AppManagera otwierałby na chwilę własne okno konsoli – `CREATE_NO_WINDOW` (instalatory okienkowe idą w trybie
/// cichym, więc nie pokazują nic).
pub(crate) fn cmd(prog: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(prog);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

fn output(prog: &str, args: &[&str]) -> Option<String> {
    let o = cmd(prog)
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
        if let Some(ver) = deb_version(pkg) {
            return Some(Installed {
                version: Version::parse(&ver),
                how: t("pakiet .deb"),
                path: None,
                kind: Some(Kind::Deb),
                user: false,
                foreign: false,
                outdated: false,
                legacy: None,
            });
        }
    }
    if let Some(pkg) = app.rpm {
        if let Some(v) = rpm_version(pkg) {
            return Some(Installed {
                // wydanie wstępne w rpm: 26.12.1~rc1
                version: Version::parse(&v.replace('~', "-")),
                how: t("pakiet .rpm"),
                path: None,
                kind: Some(Kind::Rpm),
                user: false,
                foreign: false,
                outdated: false,
                legacy: None,
            });
        }
    }
    if let Some(x) = legacy_package(app) {
        return Some(x);
    }
    // AppImage zainstalowany przez AppManagera: dla wszystkich (/opt/vizrs) albo dla mnie (~/Applications)
    let managed = [(PathBuf::from(OPT), PathBuf::from(OPT), false)]
        .into_iter()
        .chain(home().map(|h| (h.join("Applications"), data_home().join("vizrs-appmanager"), true)));
    for (dir, verdir, user) in managed {
        let img = dir.join(format!("{}.AppImage", app.id));
        if img.is_file() {
            let ver = std::fs::read_to_string(verdir.join(format!("{}.version", app.id))).ok();
            return Some(Installed {
                version: ver.as_deref().and_then(Version::parse),
                how: tf("AppImage w {dir}", &[("dir", &tilde(&dir))]),
                path: Some(img),
                kind: Some(Kind::AppImage),
                user,
                foreign: false,
                outdated: false,
                legacy: None,
            });
        }
    }
    foreign_appimage(app)
}

/// Wersja zainstalowanego pakietu `.deb` (`None` – nie ma go albo został tylko po nim konfig).
pub(crate) fn deb_version(pkg: &str) -> Option<String> {
    let v = output("dpkg-query", &["-W", "-f=${Status}\t${Version}", pkg])?;
    v.strip_prefix("install ok installed\t").map(str::to_string)
}

pub(crate) fn rpm_version(pkg: &str) -> Option<String> {
    output("rpm", &["-q", "--qf", "%{VERSION}", pkg])
}

/// Nazwa pakietu bezpieczna jako argument `apt-get` / `dnf` (bez opcji, spacji i wzorców).
fn pkg_name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"+-.".contains(&b))
}

/// Pakiet z `dpkg-query -S <ścieżka>`: `viz-rs-x:amd64, inny: /usr/bin/x` → `viz-rs-x` (bez architektury).
fn parse_dpkg_owner(text: &str) -> Option<String> {
    let line = text
        .lines()
        .find(|l| !l.starts_with("diversion ") && !l.starts_with("dpkg"))?;
    let (pkgs, _) = line.split_once(": ")?;
    let first = pkgs.split(',').next()?.trim();
    let name = first.split(':').next()?;
    pkg_name_ok(name).then(|| name.to_string())
}

/// Pakiet `.deb` / `.rpm` pod dawną albo obcą nazwą: dawne nazwy z katalogu (VizRS Live), potem właściciel programu
/// aplikacji (`dpkg -S`, `rpm -qf` – paczka zbudowana lokalnie pod inną nazwą). Program do uruchomienia – z listy
/// plików pakietu (`/usr/bin/…`), bo dawny pakiet ma dawną nazwę programu.
fn legacy_package(app: &App) -> Option<Installed> {
    let current = |k: Kind, n: &str| match k {
        Kind::Deb => app.deb == Some(n),
        _ => app.rpm == Some(n),
    };
    let mut cands: Vec<(Kind, String)> = Vec::new();
    for old in app.old_pkgs {
        cands.push((Kind::Deb, old.to_string()));
        cands.push((Kind::Rpm, old.to_string()));
    }
    if let Some(prog) = app.linux_cmd.first().filter(|p| Path::new(p).exists()) {
        if let Some(n) = output("dpkg-query", &["-S", prog])
            .as_deref()
            .and_then(parse_dpkg_owner)
        {
            cands.push((Kind::Deb, n));
        }
        if let Some(n) = output("rpm", &["-qf", "--qf", "%{NAME}\n", prog]) {
            let n = n.lines().next().unwrap_or("").trim().to_string();
            if pkg_name_ok(&n) {
                cands.push((Kind::Rpm, n));
            }
        }
    }
    cands
        .into_iter()
        .filter(|(k, n)| !current(*k, n))
        .find_map(|(kind, pkg)| {
            let (ver, files) = match kind {
                Kind::Deb => (deb_version(&pkg)?, output("dpkg-query", &["-L", &pkg])),
                _ => (rpm_version(&pkg)?, output("rpm", &["-ql", &pkg])),
            };
            let path = files.and_then(|f| {
                f.lines()
                    .map(str::trim)
                    .find(|l| l.starts_with("/usr/bin/") && Path::new(l).is_file())
                    .map(PathBuf::from)
            });
            Some(Installed {
                version: Version::parse(&ver.replace('~', "-")),
                how: tf(
                    "pakiet {kind} pod dawną nazwą: {pkg}",
                    &[("kind", &kind.label()), ("pkg", &pkg)],
                ),
                path,
                kind: Some(kind),
                user: false,
                foreign: false,
                outdated: false,
                legacy: Some(pkg),
            })
        })
}

pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// `$XDG_DATA_HOME` albo `~/.local/share`.
fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".local/share")))
        .unwrap_or_else(std::env::temp_dir)
}

fn tilde(p: &Path) -> String {
    match home().and_then(|h| p.strip_prefix(&h).ok().map(Path::to_path_buf)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    }
}

/// Katalogi, w których ludzie trzymają pobrane AppImage: `~/Applications`, `~/.local/bin`, `~/Downloads`
/// i katalog pobranych z `user-dirs.dirs` (np. `~/Pobrane`), `~/Desktop`, `/opt`.
/// Ranga: 1 – katalogi programów (`~/Applications`, `~/AppImages`, `~/.local/bin`, `/opt`), 2 – pobrane i pulpit
/// (luźne pliki, częściej stare wersje niż używana instalacja).
fn appimage_dirs() -> Vec<(PathBuf, u8)> {
    let Some(h) = home() else {
        return vec![(PathBuf::from("/opt"), 1)];
    };
    // ~/AppImages – Gear Lever i podobne menedżery AppImage
    let mut d = vec![
        (h.join("Applications"), 1),
        (h.join("AppImages"), 1),
        (h.join(".local/bin"), 1),
        (PathBuf::from("/opt"), 1),
        (h.join("Downloads"), 2),
        (h.join("Desktop"), 2),
    ];
    let cfg = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| h.join(".config"));
    if let Ok(text) = std::fs::read_to_string(cfg.join("user-dirs.dirs")) {
        d.extend(parse_user_dirs(&text, &h).into_iter().map(|p| (p, 2)));
    }
    d.dedup_by(|a, b| a.0 == b.0);
    d
}

/// `XDG_DOWNLOAD_DIR="$HOME/Pobrane"` i `XDG_DESKTOP_DIR=…` z `user-dirs.dirs`.
fn parse_user_dirs(text: &str, home: &Path) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|l| {
            let (k, v) = l.trim().split_once('=')?;
            if k != "XDG_DOWNLOAD_DIR" && k != "XDG_DESKTOP_DIR" {
                return None;
            }
            let v = v.trim().trim_matches('"');
            let rest = v.strip_prefix("$HOME/")?;
            (!rest.is_empty() && !rest.contains("..")).then(|| home.join(rest))
        })
        .collect()
}

/// Nazwa w postaci porównawczej: małe litery, `_` zamiast spacji, `-` i `.` (`VizRS CG Artist` → `vizrs_cg_artist`).
fn norm(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == ' ' || c == '-' || c == '.' {
                '_'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect()
}

/// Plik AppImage tej aplikacji: nazwa z wydania (`VizRS-Trio-26.11.17-…`) albo nadana przez menedżer AppImage
/// (`vizrs_trio.appimage`, `VizRS_CG_Artist-x86_64.AppImage`).
fn appimage_file_of(app: &App, file: &str, prefix: &str) -> bool {
    if !file.to_ascii_lowercase().ends_with(".appimage") {
        return false;
    }
    if file.starts_with(prefix) {
        return true;
    }
    let f = norm(file);
    app.names().any(|n| {
        let n = norm(n);
        f.strip_prefix(&n).is_some_and(|rest| rest.starts_with('_'))
    })
}

/// Wersja z nazwy AppImage z wydania: `VizRS-Trio-26.11.17-x86_64.AppImage` → 26.11.17 (także z dopiskiem
/// po wersji, np. sumą AppImageLauncher).
pub fn version_from_name(name: &str, prefix: &str) -> Option<Version> {
    let rest = name.strip_prefix(prefix)?;
    let v: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    Version::parse(v.trim_end_matches('.'))
}

/// AppImage pobrany ręcznie: wpis w menu użytkownika (`~/.local/share/applications`, np. z AppImageLauncher,
/// Gear Lever) wskazujący AppImage tej aplikacji – to ten, którego operator używa – albo plik w znanych katalogach.
/// Pierwszeństwo: wpis w menu, katalogi programów, pobrane; w tej samej randze – nowsza wersja.
fn foreign_appimage(app: &App) -> Option<Installed> {
    let (prefix, _) = app.appimage_name()?;
    let mut found: Vec<(u8, Option<Version>, PathBuf)> = Vec::new();
    for (dir, rank) in appimage_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten().take(2000) {
            let name = e.file_name().to_string_lossy().into_owned();
            let p = e.path();
            let by_name = appimage_file_of(app, &name, prefix);
            // nazwa nadana przez menedżer AppImage bez nazwy aplikacji – po informacji o aktualizacji
            let by_info =
                !by_name && name.to_ascii_lowercase().ends_with(".appimage") && appimage::is_of_repo(&p, app.repo);
            if (by_name || by_info) && p.is_file() {
                found.push((rank, version_from_name(&name, prefix), e.path()));
            }
        }
    }
    let apps = data_home().join("applications");
    if let Ok(rd) = std::fs::read_dir(&apps) {
        for e in rd.flatten().take(2000) {
            let p = e.path();
            if p.extension().is_none_or(|x| x != "desktop") {
                continue;
            }
            let Ok(meta) = e.metadata() else { continue };
            if meta.len() > 64 * 1024 {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else {
                continue;
            };
            if let Some(img) = desktop_appimage(&text, app, prefix) {
                if img.is_file() {
                    let v = img
                        .file_name()
                        .and_then(|n| version_from_name(&n.to_string_lossy(), prefix));
                    found.push((0, v, img));
                }
            }
        }
    }
    // ranga rosnąco, w niej wersja malejąco (nieznana – na końcu)
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
    found.into_iter().next().map(|(_, version, path)| Installed {
        version,
        how: tf("AppImage spoza AppManagera: {path}", &[("path", &tilde(&path))]),
        user: !path.starts_with("/opt"),
        path: Some(path),
        kind: Some(Kind::AppImage),
        foreign: true,
        outdated: false,
        legacy: None,
    })
}

/// Ścieżka AppImage z wpisu `.desktop`, jeśli to ta aplikacja (nazwa wpisu – także dawna – albo nazwa pliku).
/// `Exec` bywa poprzedzony `env NAZWA=wartość` (Gear Lever: `env DESKTOPINTEGRATION=1 /…/x.appimage %f`).
fn desktop_appimage(text: &str, app: &App, prefix: &str) -> Option<PathBuf> {
    let mut exec = None;
    let mut name_ok = false;
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("Exec=") {
            exec.get_or_insert(v.trim().to_string());
        } else if let Some(v) = l.strip_prefix("Name=") {
            let v = v.trim();
            name_ok |= app.names().any(|n| v == n || v.starts_with(&format!("{n} ")));
        }
    }
    let exec = exec?;
    let mut rest = exec.as_str();
    let prog = loop {
        rest = rest.trim_start();
        let (tok, tail) = if let Some(q) = rest.strip_prefix('"') {
            let end = q.find('"')?;
            (&q[..end], &q[end + 1..])
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (&rest[..end], &rest[end..])
        };
        if tok.is_empty() {
            return None;
        }
        if tok == "env" || (tok.contains('=') && !tok.starts_with('/')) {
            rest = tail;
            continue;
        }
        break tok.to_string();
    };
    let path = PathBuf::from(&prog);
    let file_ok = path
        .file_name()
        .is_some_and(|n| appimage_file_of(app, &n.to_string_lossy(), prefix));
    (path.is_absolute()
        && prog.to_ascii_lowercase().ends_with(".appimage")
        && (name_ok || file_ok || appimage::is_of_repo(&path, app.repo)))
    .then_some(path)
}

/// Wpisy „Programy i funkcje” (bieżąca nazwa, potem dawne), a bez wpisu – program w typowym katalogu instalacji.
fn detect_windows(app: &App) -> Option<Installed> {
    std::iter::once(app.win_name)
        .chain(app.aliases.iter().copied())
        .find_map(|name| windows_entry(app, name))
        .or_else(|| windows_dirs(app))
}

/// Pliki programu: bieżący, potem dawne (VizRS Live: `vizrs-live-desktop.exe`).
fn win_exes(app: &App) -> impl Iterator<Item = &'static str> + '_ {
    std::iter::once(app.win_exe).chain(app.old_exes.iter().copied())
}

/// Wpis „Programy i funkcje” o nazwie zaczynającej się od `name`: `reg query` dla komputera (64 i 32 bity)
/// i bieżącego użytkownika.
fn windows_entry(app: &App, name: &str) -> Option<Installed> {
    const ROOTS: [&str; 3] = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let legacy = name != app.win_name;
    for root in ROOTS {
        let Some(text) = output("reg", &["query", root, "/s", "/f", name, "/d"]) else {
            continue;
        };
        for entry in parse_reg(&text) {
            let display = entry.get("DisplayName").map(String::as_str).unwrap_or("");
            if !display.starts_with(name) {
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
                .and_then(|d| win_exes(app).map(|x| d.join(x)).find(|p| p.is_file()));
            let how = if root.starts_with("HKCU") {
                t("dla użytkownika")
            } else {
                t("dla wszystkich")
            };
            return Some(Installed {
                version: full.get("DisplayVersion").and_then(|v| Version::parse(v)),
                how: if legacy {
                    tf(
                        "Programy i funkcje ({how}) pod dawną nazwą: {name}",
                        &[("how", &how), ("name", name)],
                    )
                } else {
                    tf("Programy i funkcje ({how})", &[("how", &how)])
                },
                path: exe,
                kind: None,
                user: root.starts_with("HKCU"),
                foreign: false,
                outdated: false,
                legacy: legacy.then(|| name.to_string()),
            });
        }
    }
    None
}

/// Miejsca programu bez wpisu w „Programach i funkcjach” (wpis usunięty, kopia przeniesiona z innego komputera):
/// katalogi instalatorów pakietu – NSIS z Tauri (`%ProgramFiles%\<nazwa>`, `%LOCALAPPDATA%\<nazwa>`), Inno Setup
/// okna Trio (`{autopf}\VizRS` – też `%LOCALAPPDATA%\Programs`), MSI (`%ProgramFiles%\<nazwa>`).
/// Wynik: (plik, dla użytkownika, dawna nazwa programu).
fn windows_candidates(app: &App, program_files: Option<PathBuf>, local: Option<PathBuf>) -> Vec<(PathBuf, bool, bool)> {
    let bases = [
        (program_files, false),
        (local.as_ref().map(|l| l.join("Programs")), true),
        (local, true),
    ];
    let mut out = Vec::new();
    for (base, user) in bases {
        let Some(base) = base else { continue };
        for sub in app.names().chain(["VizRS"]) {
            for (i, exe) in win_exes(app).enumerate() {
                out.push((base.join(sub).join(exe), user, i > 0));
            }
        }
    }
    out
}

fn windows_dirs(app: &App) -> Option<Installed> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let (path, user, old) = windows_candidates(app, env("ProgramFiles"), env("LOCALAPPDATA"))
        .into_iter()
        .find(|(p, _, _)| p.is_file())?;
    Some(Installed {
        version: exe_version(&path),
        how: tf(
            "bez wpisu w Programach i funkcjach: {path}",
            &[("path", &path.display().to_string())],
        ),
        legacy: old.then(|| path.file_name().unwrap_or_default().to_string_lossy().into_owned()),
        path: Some(path),
        kind: None,
        user,
        foreign: false,
        outdated: false,
    })
}

/// Wersja z zasobu VERSIONINFO pliku `.exe` (PowerShell; ścieżka przez zmienną środowiska, nie w tekście polecenia).
fn exe_version(path: &Path) -> Option<Version> {
    let o = cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-Item -LiteralPath $env:VIZRS_AM_EXE).VersionInfo.ProductVersion",
        ])
        .env("VIZRS_AM_EXE", path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
    // FileVersion bywa czteroczęściowa (26.11.45.0) – czwarta zero to nie część numeru pakietu
    Version::parse(
        v.strip_suffix(".0")
            .filter(|c| c.matches('.').count() == 2)
            .unwrap_or(&v),
    )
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
    if let Some(h) = home() {
        d.push(h.join("Applications"));
    }
    d
}

fn mac_version(app_dir: &Path) -> Option<Version> {
    let plist = app_dir.join("Contents/Info");
    output(
        "defaults",
        &["read", &plist.to_string_lossy(), "CFBundleShortVersionString"],
    )
    .as_deref()
    .and_then(Version::parse)
}

/// `.app` pod bieżącą nazwą w `/Applications` albo `~/Applications` (tak instaluje AppManager i ręczne
/// przeciągnięcie z obrazu), a bez niej – przemianowana, w innym katalogu albo pod dawną nazwą (po identyfikatorze).
fn detect_macos(app: &App) -> Option<Installed> {
    mac_dirs()
        .into_iter()
        .map(|d| d.join(app.mac_app))
        .find(|p| p.is_dir())
        .map(|p| Installed {
            version: mac_version(&p),
            user: !p.starts_with("/Applications"),
            how: format!("{}", p.parent().unwrap_or(&p).display()),
            path: Some(p),
            kind: Some(Kind::Dmg),
            foreign: false,
            outdated: false,
            legacy: None,
        })
        .or_else(|| foreign_app(app))
}

/// `CFBundleIdentifier` z `Info.plist` w postaci XML (Tauri); binarny – przez `defaults read`.
fn plist_id(xml: &str) -> Option<&str> {
    let rest = &xml[xml.find("<key>CFBundleIdentifier</key>")? + 29..];
    let rest = &rest[rest.find("<string>")? + 8..];
    Some(rest[..rest.find("</string>")?].trim())
}

fn bundle_id(app_dir: &Path) -> Option<String> {
    let info = app_dir.join("Contents/Info.plist");
    if std::fs::metadata(&info).ok()?.len() > 256 * 1024 {
        return None;
    }
    let bytes = std::fs::read(&info).ok()?;
    if bytes.starts_with(b"bplist") {
        let plist = app_dir.join("Contents/Info");
        return output("defaults", &["read", &plist.to_string_lossy(), "CFBundleIdentifier"])
            .map(|s| s.trim().to_string());
    }
    plist_id(&String::from_utf8_lossy(&bytes)).map(str::to_string)
}

/// Ścieżka `.app` do pominięcia: zamontowany obraz (`/Volumes`), kosz, katalog pobrań AppManagera, `.app`
/// zagnieżdżona w innej `.app` (pomocnicze).
fn mac_skip(p: &Path, home: Option<&Path>, cache: &Path) -> bool {
    p.starts_with("/Volumes")
        || p.starts_with(cache)
        || home.is_some_and(|h| p.starts_with(h.join(".Trash")))
        || p.ancestors().skip(1).any(|a| a.extension().is_some_and(|x| x == "app"))
}

/// `.app` tej aplikacji spoza miejsca instalacji AppManagera, rozpoznana po identyfikatorze: Spotlight
/// (`mdfind`), a bez indeksu – katalogi programów, pobrane i pulpit. Pierwszeństwo: bieżący identyfikator,
/// katalogi programów, nowsza wersja. Z bieżącym identyfikatorem aktualizacja podmienia tę `.app` na miejscu;
/// pod dawnym (VizRS Live) nowa wersja staje obok.
fn foreign_app(app: &App) -> Option<Installed> {
    let h = home();
    let cache = cache_dir();
    let mut paths: Vec<PathBuf> = Vec::new();
    for id in app.mac_ids {
        if let Some(found) = output("mdfind", &[&format!("kMDItemCFBundleIdentifier == '{id}'")]) {
            paths.extend(found.lines().take(50).map(PathBuf::from));
        }
    }
    let mut dirs = mac_dirs();
    if let Some(h) = &h {
        dirs.extend([h.join("Downloads"), h.join("Desktop")]);
    }
    for d in &dirs {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        paths.extend(
            rd.flatten()
                .take(2000)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "app")),
        );
    }
    paths.sort();
    paths.dedup();
    let mut found: Vec<(usize, u8, Option<Version>, PathBuf)> = paths
        .into_iter()
        .filter(|p| p.is_dir() && !mac_skip(p, h.as_deref(), &cache))
        .filter_map(|p| {
            let id = bundle_id(&p)?;
            let idx = app.mac_ids.iter().position(|x| *x == id)?;
            let rank = u8::from(!mac_dirs().iter().any(|d| p.parent() == Some(d.as_path())));
            Some((idx, rank, mac_version(&p), p))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then_with(|| b.2.cmp(&a.2)));
    let (idx, _, version, path) = found.into_iter().next()?;
    Some(Installed {
        version,
        how: tf(".app spoza AppManagera: {path}", &[("path", &tilde(&path))]),
        user: !path.starts_with("/Applications"),
        path: Some(path),
        kind: Some(Kind::Dmg),
        foreign: idx == 0,
        outdated: false,
        legacy: (idx > 0).then(|| app.mac_ids[idx].to_string()),
    })
}

// ---------- działa? ----------

pub fn running(app: &App, p: &Platform) -> bool {
    match p.os {
        Os::Windows => output("tasklist", &["/FI", &format!("IMAGENAME eq {}", app.win_exe), "/NH"])
            .is_some_and(|t| t.to_ascii_lowercase().contains(&app.win_exe.to_ascii_lowercase())),
        _ => cmd("pgrep")
            .args(["-x", app.process])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success()),
    }
}

// ---------- instalacja ----------

pub(crate) fn run(cmd: &mut Command) -> Result<(), String> {
    run_code(cmd).map_err(|(_, e)| e)
}

/// Jak [`run`], z kodem wyjścia przy błędzie (komunikat jest w języku interfejsu, więc kodu się z niego nie czyta).
fn run_code(cmd: &mut Command) -> Result<(), (Option<i32>, String)> {
    let o = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| (None, format!("{:?}: {e}", cmd.get_program())))?;
    if o.status.success() {
        return Ok(());
    }
    // pkexec: 126 – odmowa / anulowane okno hasła, 127 – brak uprawnień
    if o.status.code() == Some(126) || o.status.code() == Some(127) {
        return Err((o.status.code(), t("instalacja anulowana albo bez zgody administratora")));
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
    Err((
        o.status.code(),
        tf(
            "{prog} zakończył się kodem {code}: {err}",
            &[
                ("prog", &format!("{:?}", cmd.get_program())),
                ("code", &o.status.code().unwrap_or(-1).to_string()),
                ("err", &tail.chars().take(400).collect::<String>()),
            ],
        ),
    ))
}

// paczka (rodzaj, plik, wersja), miejsce (system, zakres, katalog roboczy) i pakiet zastępowany – bez sztucznej struktury
#[allow(clippy::too_many_arguments)]
pub fn install(
    app: &App,
    p: &Platform,
    kind: Kind,
    scope: Scope,
    file: &Path,
    version: &Version,
    work: &Path,
    replace: Option<&str>,
) -> Result<(), String> {
    let f = file.to_str().ok_or_else(|| t("ścieżka paczki nie jest UTF-8"))?;
    // pakiet pod dawną nazwą (`.deb` / `.rpm`) – usuwany razem z instalacją bieżącego, jedno okno hasła
    let old = replace.filter(|o| pkg_name_ok(o) && matches!(kind, Kind::Deb | Kind::Rpm));
    match kind {
        // apt-get: „nazwa-” usuwa pakiet w tej samej transakcji (także gdy oba mają te same pliki)
        Kind::Deb => run(cmd("pkexec")
            .args(["apt-get", "install", "-y", "--allow-downgrades", f])
            .args(old.map(|o| format!("{o}-")))),
        Kind::Rpm => {
            // paczki pakietu nie są podpisane kluczem RPM
            let (install, remove) = match p.pkg {
                LinuxPkg::Zypper => (
                    "zypper --non-interactive install --allow-unsigned-rpm \"$1\"",
                    "zypper --non-interactive remove \"$2\"",
                ),
                _ => ("dnf install -y --nogpgcheck \"$1\"", "dnf remove -y \"$2\""),
            };
            match old {
                // skrypt stały, dane wyłącznie jako argumenty pozycyjne
                Some(o) => run(cmd("pkexec").args(["sh", "-c", &format!("set -e\n{install}\n{remove}"), "sh", f, o])),
                None => match p.pkg {
                    LinuxPkg::Zypper => {
                        run(cmd("pkexec").args(["zypper", "--non-interactive", "install", "--allow-unsigned-rpm", f]))
                    }
                    _ => run(cmd("pkexec").args(["dnf", "install", "-y", "--nogpgcheck", f])),
                },
            }
        }
        Kind::AppImage if scope == Scope::User => install_appimage_user(app, file, version),
        Kind::AppImage => install_appimage(app, f, version, work),
        // dla wszystkich – instalatory proszą o zgodę administratora (UAC), dla mnie – bez podnoszenia uprawnień
        Kind::InnoSetup if scope == Scope::User => {
            run(cmd(f).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER"]))
        }
        Kind::InnoSetup => run_elevated(f, &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/ALLUSERS"]),
        Kind::Msi => install_msi(f),
        Kind::Nsis if scope == Scope::User => run(cmd(f).arg("/S")),
        Kind::Nsis => run_elevated(f, &["/S"]),
        Kind::Dmg => {
            let base = match scope {
                Scope::User => home().ok_or_else(|| t("brak katalogu domowego"))?.join("Applications"),
                Scope::System => PathBuf::from("/Applications"),
            };
            std::fs::create_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
            install_dmg(app.mac_app, f, &base.join(app.mac_app), scope == Scope::System, work)
        }
    }
}

/// Aktualizacja na miejscu instalacji spoza AppManagera: AppImage (podmiana pliku) albo `.app` z bieżącym
/// identyfikatorem (zawartość obrazu `.dmg` do tej samej ścieżki, także przemianowanej).
pub fn replace_in_place(app: &App, kind: Kind, dst: &Path, file: &Path, work: &Path) -> Result<(), String> {
    match kind {
        Kind::AppImage => replace_executable(dst, file),
        Kind::Dmg => {
            let f = file.to_str().ok_or_else(|| t("ścieżka paczki nie jest UTF-8"))?;
            install_dmg(app.mac_app, f, dst, true, work)
        }
        _ => Err(tf("{kind} nie aktualizuje się na miejscu", &[("kind", &kind.label())])),
    }
}

/// Argumenty `msiexec` dla paczki `.msi` (instalacja dla wszystkich, bez okien). Ścieżka w cudzysłowie – `Start-Process`
/// skleja listę argumentów spacjami, a katalog tymczasowy bywa ze spacją („C:\Users\Jan Kowalski\…”).
fn msi_args(file: &str) -> [String; 5] {
    [
        "/i".into(),
        format!("\"{file}\""),
        "/quiet".into(),
        "/norestart".into(),
        "ALLUSERS=1".into(),
    ]
}

/// `.msi` dla wszystkich: `msiexec /quiet` nie pokazuje okna UAC (w odróżnieniu od dawnego `/passive`), a bez
/// uprawnień administratora instalacja dla komputera kończy się błędem 1603/1625 – więc przez [`run_elevated`].
/// 3010 = zainstalowano, ponowne uruchomienie systemu zalecane.
fn install_msi(file: &str) -> Result<(), String> {
    let args = msi_args(file);
    match run_elevated_code("msiexec", &args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) | Err((Some(3010), _)) => Ok(()),
        Err((Some(1602 | 1223), _)) => Err(t("instalacja anulowana albo bez zgody administratora")),
        Err((Some(1618), _)) => Err(t("trwa inna instalacja w systemie – spróbuj ponownie, gdy się skończy")),
        Err((_, e)) => Err(e),
    }
}

/// Windows: program z podniesieniem uprawnień (okno UAC) przez `Start-Process -Verb RunAs`, czekanie na koniec
/// i jego kod. Ścieżka i argumenty to stałe z katalogu albo ścieżka pobrania – w apostrofach PowerShella (`'` → `''`).
fn run_elevated(file: &str, args: &[&str]) -> Result<(), String> {
    match run_elevated_code(file, args) {
        Err((Some(1223), _)) => Err(t("instalacja anulowana albo bez zgody administratora")),
        r => r.map_err(|(_, e)| e),
    }
}

/// [`run_elevated`] z kodem wyjścia programu (np. 3010 `msiexec`).
fn run_elevated_code(file: &str, args: &[&str]) -> Result<(), (Option<i32>, String)> {
    let q = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let list = args.iter().map(|a| q(a)).collect::<Vec<_>>().join(",");
    let script = format!(
        "$ErrorActionPreference='Stop'; try {{ $p = Start-Process -FilePath {} -ArgumentList {list} -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode }} catch {{ Write-Error $_; exit 1223 }}",
        q(file)
    );
    run_code(cmd("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]))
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
            app.name, app.summary(), app.id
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
    run(cmd("pkexec")
        .args(["sh", "-c", script, "sh", file, app.id])
        .arg(&ver)
        .arg(&desktop)
        .arg(&icon))
}

/// AppImage tylko dla mnie, bez hasła: `~/Applications/<id>.AppImage`, wersja w `~/.local/share/vizrs-appmanager`,
/// wpis w menu `~/.local/share/applications/<id>.desktop`, ikona w `~/.local/share/icons`. Podmiana pliku atomowo.
fn install_appimage_user(app: &App, file: &Path, version: &Version) -> Result<(), String> {
    let h = home().ok_or_else(|| t("brak katalogu domowego"))?;
    let dir = h.join("Applications");
    let data = data_home();
    let verdir = data.join("vizrs-appmanager");
    let appsdir = data.join("applications");
    let icondir = data.join("icons/hicolor/128x128/apps");
    for d in [&dir, &verdir, &appsdir, &icondir] {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let dst = dir.join(format!("{}.AppImage", app.id));
    let tmp = dir.join(format!(".{}.AppImage.tmp", app.id));
    let write = || -> std::io::Result<()> {
        std::fs::copy(file, &tmp)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
        }
        std::fs::File::open(&tmp)?.sync_all()?;
        std::fs::rename(&tmp, &dst)?;
        std::fs::write(verdir.join(format!("{}.version", app.id)), version.as_str())?;
        std::fs::write(icondir.join(format!("{}.png", app.id)), app.icon)?;
        std::fs::write(
            appsdir.join(format!("{}.desktop", app.id)),
            format!(
                "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec=\"{}\" {}\nIcon={}\nTerminal=false\nCategories=AudioVideo;Video;\n",
                app.name,
                app.summary(),
                dst.display(),
                app.args.join(" "),
                app.id
            ),
        )
    };
    write().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", dst.display())
    })?;
    let _ = cmd("update-desktop-database")
        .arg(&appsdir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(())
}

/// AppImage spoza AppManagera wobec najnowszego wydania: ta sama suma co AppImage wydania – to ta wersja;
/// inna suma przy nieznanej wersji – jest aktualizacja (jak menedżery AppImage: po sumie, nie po nazwie pliku,
/// którą Gear Lever zmienia, a podmiana na miejscu zostawia). Zwraca zmieniony opis albo `None` (bez zmian, błąd sieci).
pub fn check_foreign(app: &App, inst: &Installed, rel: &Release) -> Option<Installed> {
    let path = inst
        .path
        .as_ref()
        .filter(|_| inst.foreign && inst.kind == Some(Kind::AppImage))?;
    let (a, b) = app.appimage_name()?;
    let name = format!("{a}{}{b}", rel.version.as_str());
    rel.asset(&name)?;
    let sums = release::sums(rel).ok()?;
    let want = release::sum_for(&sums, &name)?;
    let have = crate::sha256::file_hex(path).ok()?;
    let mut out = inst.clone();
    if have == want {
        out.version = Some(rel.version.clone());
        out.outdated = false;
    } else {
        out.outdated = inst.version.is_none();
    }
    (out != *inst).then_some(out)
}

/// Podmiana pliku wykonywalnego na miejscu – AppImage spoza AppManagera (ścieżka z wpisu w menu Gear Lever /
/// AppImageLauncher zostaje ważna) i sam AppManager z AppImage albo `.tar.gz`: podmiana atomowa w tym samym katalogu
/// (działający program zachowuje stary plik do końca); katalog bez prawa zapisu (np. `/opt`) – przez `pkexec install`.
pub fn replace_executable(dst: &Path, file: &Path) -> Result<(), String> {
    // dowiązanie zostaje – podmieniamy plik, na który wskazuje
    let dst = std::fs::canonicalize(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let (Some(dir), Some(name)) = (dst.parent(), dst.file_name()) else {
        return Err(tf("zła ścieżka: {path}", &[("path", &dst.display().to_string())]));
    };
    let tmp = dir.join(format!(".{}.vizrs-tmp", name.to_string_lossy()));
    let direct = (|| -> std::io::Result<()> {
        std::fs::copy(file, &tmp)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
        }
        std::fs::File::open(&tmp)?.sync_all()?;
        std::fs::rename(&tmp, &dst)
    })();
    match direct {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            if e.kind() != std::io::ErrorKind::PermissionDenied {
                return Err(format!("{}: {e}", dst.display()));
            }
            run(cmd("pkexec").args(["install", "-m755"]).arg(file).arg(&dst))
        }
    }
}

/// `.app` z obrazu `.dmg` do `dst`; bez prawa zapisu i z `admin` – przez okno hasła systemu.
pub(crate) fn install_dmg(app_name: &str, file: &str, dst: &Path, admin: bool, work: &Path) -> Result<(), String> {
    let mnt = work.join("dmg");
    std::fs::create_dir_all(&mnt).map_err(|e| format!("{}: {e}", mnt.display()))?;
    let m = mnt.to_str().ok_or_else(|| t("ścieżka nie jest UTF-8"))?;
    run(cmd("hdiutil").args(["attach", file, "-nobrowse", "-readonly", "-mountpoint", m]))?;
    let res = (|| {
        let src = mnt.join(app_name);
        if !src.is_dir() {
            return Err(tf("w obrazie nie ma {app}", &[("app", app_name)]));
        }
        let (s, d) = (src.to_string_lossy().into_owned(), dst.to_string_lossy().into_owned());
        // najpierw zwykłe kopiowanie (konto administratora pisze w /Applications), bez uprawnień – okno hasła systemu
        let direct = (|| {
            if dst.exists() {
                std::fs::remove_dir_all(dst).map_err(|e| e.to_string())?;
            }
            run(cmd("ditto").args([&s, &d]))
        })();
        if direct.is_err() && admin {
            run(cmd("osascript").args([
                "-e",
                "on run argv",
                "-e",
                "do shell script \"/bin/rm -rf \" & quoted form of item 2 of argv & \" && /usr/bin/ditto \" & quoted form of item 1 of argv & \" \" & quoted form of item 2 of argv with administrator privileges",
                "-e",
                "end run",
                &s,
                &d,
            ]))?;
        } else {
            direct?;
        }
        Ok(())
    })();
    let _ = cmd("hdiutil").args(["detach", m, "-quiet"]).status();
    res
}

// ---------- uruchamianie ----------

pub fn launch(app: &App, p: &Platform, inst: &Installed) -> Result<(), String> {
    let mut cmd = match (p.os, &inst.path) {
        (Os::Macos, Some(path)) => {
            let mut c = cmd("open");
            c.arg("-a").arg(path);
            c
        }
        (Os::Linux, None) => {
            // z paczki .deb / .rpm
            let (prog, args) = app
                .linux_cmd
                .split_first()
                .ok_or_else(|| t("brak programu do uruchomienia"))?;
            let prog = if Path::new(prog).exists() {
                prog.to_string()
            } else {
                app.process.to_string()
            };
            let mut c = cmd(prog);
            c.args(args);
            c
        }
        (_, Some(path)) => {
            let mut c = cmd(path);
            c.args(app.args);
            c
        }
        (_, None) => return Err(t("nie znam ścieżki programu – otwórz go z menu systemu")),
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
        cmd("osascript")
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
        cmd("notify-send")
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
        cmd("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn()
    } else if cfg!(target_os = "macos") {
        cmd("open").arg(url).spawn()
    } else {
        cmd("xdg-open").arg(url).spawn()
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

    #[test]
    fn packages_under_other_names() {
        assert_eq!(
            parse_dpkg_owner("viz-rs-live: /usr/bin/vizrs-live-desktop\n").as_deref(),
            Some("viz-rs-live")
        );
        // architektura, kilka pakietów, przekierowanie
        assert_eq!(
            parse_dpkg_owner("diversion by x from: /usr/bin/a\nvizrs:amd64, inny: /usr/lib/vizrs/vizrs-window\n")
                .as_deref(),
            Some("vizrs")
        );
        assert_eq!(parse_dpkg_owner("dpkg-query: no path found matching pattern"), None);
        assert!(pkg_name_ok("viz-rs-live") && pkg_name_ok("lib+x.y"));
        assert!(!pkg_name_ok("-y") && !pkg_name_ok("a b") && !pkg_name_ok("A") && !pkg_name_ok("a;rm"));
    }

    #[test]
    fn msi_path_quoted_for_start_process() {
        let a = msi_args(r"C:\Users\Jan Kowalski\AppData\Local\Temp\x\VizRS.CG.Artist_1_x64_en-US.msi");
        assert_eq!(a[0], "/i");
        assert_eq!(
            a[1],
            r#""C:\Users\Jan Kowalski\AppData\Local\Temp\x\VizRS.CG.Artist_1_x64_en-US.msi""#
        );
        assert_eq!(&a[2..], ["/quiet", "/norestart", "ALLUSERS=1"]);
    }

    #[test]
    fn windows_install_dirs() {
        let playout = &crate::catalog::APPS[2];
        let c = windows_candidates(playout, Some(PathBuf::from("PF")), Some(PathBuf::from("LA")));
        let has = |p: PathBuf, user: bool, old: bool| c.contains(&(p, user, old));
        // NSIS z Tauri dla wszystkich i dla użytkownika, dawna nazwa (VizRS Live) z dawnym programem
        assert!(has(
            Path::new("PF").join("VizRS CG Playout").join("vizrs-cg-playout.exe"),
            false,
            false
        ));
        assert!(has(
            Path::new("LA").join("VizRS Live").join("vizrs-live-desktop.exe"),
            true,
            true
        ));
        // bieżący program przed dawnym w tym samym katalogu
        let cur = c.iter().position(|x| {
            x.0.ends_with("VizRS Live/vizrs-cg-playout.exe") || x.0.ends_with("VizRS Live\\vizrs-cg-playout.exe")
        });
        let old = c.iter().position(|x| {
            x.0.ends_with("VizRS Live/vizrs-live-desktop.exe") || x.0.ends_with("VizRS Live\\vizrs-live-desktop.exe")
        });
        assert!(cur < old);
        // Inno Setup okna Trio: {autopf}\VizRS, przy instalacji dla mnie – %LOCALAPPDATA%\Programs
        let trio = windows_candidates(&crate::catalog::APPS[0], None, Some(PathBuf::from("LA")));
        assert!(trio.contains(&(
            Path::new("LA").join("Programs").join("VizRS").join("vizrs-shell.exe"),
            true,
            false
        )));
    }

    #[test]
    fn mac_bundle_ids() {
        let xml = "<?xml version=\"1.0\"?>\n<plist><dict>\n<key>CFBundleName</key>\n<string>VizRS Live</string>\n<key>CFBundleIdentifier</key>\n  <string>pl.vizrs.Live</string>\n</dict></plist>";
        assert_eq!(plist_id(xml), Some("pl.vizrs.Live"));
        assert_eq!(plist_id("<key>CFBundleName</key><string>x</string>"), None);
        let playout = &crate::catalog::APPS[2];
        assert_eq!(playout.mac_ids.iter().position(|x| *x == "pl.vizrs.Live"), Some(1));
        let (h, cache) = (
            Path::new("/Users/o"),
            Path::new("/Users/o/Library/Caches/VizRS AppManager"),
        );
        assert!(!mac_skip(
            Path::new("/Users/o/Downloads/VizRS Trio 2.app"),
            Some(h),
            cache
        ));
        assert!(mac_skip(
            Path::new("/Volumes/VizRS Trio/VizRS Trio.app"),
            Some(h),
            cache
        ));
        assert!(mac_skip(Path::new("/Users/o/.Trash/VizRS Trio.app"), Some(h), cache));
        assert!(mac_skip(&cache.join("vizrs-trio/dmg/VizRS Trio.app"), Some(h), cache));
        assert!(mac_skip(
            Path::new("/Applications/X.app/Contents/Helpers/VizRS Trio.app"),
            Some(h),
            cache
        ));
    }

    // AppImage i wpisy .desktop – tylko systemy uniksowe (na Windows „/home/…” nie jest ścieżką bezwzględną)
    #[cfg(unix)]
    #[test]
    fn appimage_names_and_desktop_entries() {
        let p = "VizRS-Trio-";
        let trio = &crate::catalog::APPS[0];
        assert_eq!(
            version_from_name("VizRS-Trio-26.11.17-x86_64.AppImage", p)
                .unwrap()
                .as_str(),
            "26.11.17"
        );
        // AppImageLauncher dopisuje sumę po nazwie
        assert_eq!(
            version_from_name("VizRS-Trio-26.11.16-x86_64_ab12cd.AppImage", p)
                .unwrap()
                .as_str(),
            "26.11.16"
        );
        assert!(version_from_name("VizRS-Trio-.AppImage", p).is_none());
        let a = "VizRS.CG.Artist_";
        assert_eq!(
            version_from_name("VizRS.CG.Artist_26.11.14_amd64.AppImage", a)
                .unwrap()
                .as_str(),
            "26.11.14"
        );
        let d = "[Desktop Entry]\nName=VizRS Trio\nExec=\"/home/o/Applications/VizRS-Trio-26.11.17-x86_64_ab.AppImage\" %U\n";
        assert_eq!(
            desktop_appimage(d, trio, p),
            Some(PathBuf::from(
                "/home/o/Applications/VizRS-Trio-26.11.17-x86_64_ab.AppImage"
            ))
        );
        // inna aplikacja – nie ta nazwa i nie ten plik
        let other = "[Desktop Entry]\nName=Inny\nExec=/home/o/Inny.AppImage\n";
        assert_eq!(desktop_appimage(other, trio, p), None);
        // wpis bez AppImage (np. z .deb)
        assert_eq!(
            desktop_appimage("Name=VizRS Trio\nExec=/usr/lib/vizrs/vizrs-window trio\n", trio, p),
            None
        );
        let dirs = parse_user_dirs(
            "XDG_DOWNLOAD_DIR=\"$HOME/Pobrane\"\nXDG_MUSIC_DIR=\"$HOME/Muzyka\"\nXDG_DESKTOP_DIR=\"/etc\"\n",
            Path::new("/home/o"),
        );
        assert_eq!(dirs, vec![PathBuf::from("/home/o/Pobrane")]);
    }

    // AppImage i wpisy .desktop – tylko systemy uniksowe (na Windows „/home/…” nie jest ścieżką bezwzględną)
    #[cfg(unix)]
    #[test]
    fn appimages_from_managers() {
        let trio = &crate::catalog::APPS[0];
        let artist = &crate::catalog::APPS[1];
        let gl = "Name=VizRS CG Artist\nExec=env DESKTOPINTEGRATION=1 /home/o/AppImages/vizrs_cg_artist.appimage %f\n";
        assert_eq!(
            desktop_appimage(gl, artist, "VizRS.CG.Artist_"),
            Some(PathBuf::from("/home/o/AppImages/vizrs_cg_artist.appimage"))
        );
        // dawna nazwa okna panelu
        let live = "Name=VizRS Live\nExec=env DESKTOPINTEGRATION=1 /home/o/AppImages/vizrs_live.appimage\n";
        assert!(desktop_appimage(live, &crate::catalog::APPS[2], "VizRS-CG-Playout-").is_some());
        assert!(appimage_file_of(trio, "vizrs_trio.appimage", "VizRS-Trio-"));
        assert!(appimage_file_of(
            artist,
            "VizRS_CG_Artist-x86_64.AppImage",
            "VizRS.CG.Artist_"
        ));
        assert!(!appimage_file_of(trio, "vizrs_cg_artist.appimage", "VizRS-Trio-"));
        assert!(!appimage_file_of(trio, "vizrs_trio.deb", "VizRS-Trio-"));
        assert!(!appimage_file_of(trio, "vizrs_triox.appimage", "VizRS-Trio-"));
    }

    /// Instalacja AppImage „tylko dla mnie” w tymczasowym katalogu domowym i wykrycie jej jako zarządzanej.
    #[cfg(target_os = "linux")]
    #[test]
    fn user_appimage_install_and_detect() {
        use std::os::unix::fs::PermissionsExt;
        let home = std::env::temp_dir().join(format!("vizrs-am-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let src = home.join("pobrany.AppImage");
        std::fs::write(&src, b"#!/bin/sh\necho appimage\n").unwrap();
        // jedyny test zmieniający HOME / XDG_DATA_HOME (reszta testów ich nie czyta)
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        // Artist: bez paczki systemowej na komputerze dewelopera (Trio bywa w /opt/vizrs – ma pierwszeństwo)
        let app = &crate::catalog::APPS[1];

        // AppImage z menedżera (Gear Lever: ~/AppImages, nazwa bez nazwy aplikacji) – rozpoznany po `.upd_info`
        let gl = home.join("AppImages/editor.appimage");
        std::fs::create_dir_all(gl.parent().unwrap()).unwrap();
        let info = "gh-releases-zsync|sdorpl|VizRS-CG-Artist|latest|VizRS.CG.Artist_*_amd64.AppImage.zsync";
        std::fs::write(&gl, crate::appimage::tests::elf_with(info)).unwrap();
        let d = detect_linux(app).unwrap();
        assert!(
            d.foreign && d.version.is_none() && d.path.as_deref() == Some(gl.as_path()),
            "{d:?}"
        );
        // innej aplikacji nie przypisujemy
        assert!(foreign_appimage(&crate::catalog::APPS[2]).is_none());
        // aktualizacja na miejscu: ten sam plik, nowa zawartość, wykonywalny
        replace_executable(&gl, &src).unwrap();
        assert_eq!(std::fs::read(&gl).unwrap(), std::fs::read(&src).unwrap());
        assert_eq!(std::fs::metadata(&gl).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(std::fs::read_dir(gl.parent().unwrap()).unwrap().count(), 1);
        std::fs::remove_dir_all(gl.parent().unwrap()).unwrap();

        install_appimage_user(app, &src, &Version::parse("26.11.14").unwrap()).unwrap();
        let img = home.join("Applications/vizrs-cg-artist.AppImage");
        assert!(img.is_file());
        assert_eq!(std::fs::metadata(&img).unwrap().permissions().mode() & 0o777, 0o755);
        let desk = std::fs::read_to_string(home.join(".local/share/applications/vizrs-cg-artist.desktop")).unwrap();
        assert!(desk.contains(&format!("Exec=\"{}\"", img.display())), "{desk}");
        assert!(home
            .join(".local/share/icons/hicolor/128x128/apps/vizrs-cg-artist.png")
            .is_file());
        let d = detect_linux(app).unwrap();
        assert_eq!(d.version.unwrap().as_str(), "26.11.14");
        assert!(d.user && !d.foreign && d.kind == Some(Kind::AppImage));
        let _ = std::fs::remove_dir_all(&home);
    }
}
