//! Samoaktualizacja AppManagera z wydań centrum (`sdorpl/VizRS`, znacznik `appmanager-v<wersja>`) – ta sama droga co
//! aplikacje pakietu: paczka w formacie, w którym AppManager jest zainstalowany, sprawdzona sumą z `SHA256SUMS.txt`,
//! instalacja bez okien instalatora, potem ponowne uruchomienie.
//!
//! - AppImage (`$APPIMAGE`) i archiwum `.tar.gz` – podmiana pliku na miejscu (działający program zostaje przy starym);
//! - `.deb` / `.rpm` – `pkexec apt-get|dnf|zypper install` (okno hasła systemu, jak przy aplikacjach dla wszystkich);
//! - Windows – działającego `.exe` nie da się nadpisać, więc ukryty PowerShell czeka na zamknięcie AppManagera,
//!   uruchamia instalator Inno Setup z `/VERYSILENT` (instalacja dla wszystkich – okno UAC) albo podmienia program
//!   z `.zip` i uruchamia nową wersję;
//! - macOS – `.app` z obrazu `.dmg` do tej samej ścieżki.
//!
//! AppManager zbudowany ze źródeł (`target/`) się nie aktualizuje. Nazwy paczek – jak w `packaging/linux.sh`,
//! `packaging/macos.sh`, `packaging/windows.ps1` i `.github/workflows/appmanager-release.yml`; zmiana tam = zmiana tu.

use std::path::{Path, PathBuf};

use crate::lang::{t, tf};
use crate::platform::{LinuxPkg, Platform};
use crate::system::{self, cmd, run};
use crate::version::Version;

/// Repozytorium wydań AppManagera i początek znacznika.
pub const REPO: &str = "sdorpl/VizRS";
pub const TAG_PREFIX: &str = "appmanager-v";
/// Nazwa pakietu `.deb` / `.rpm` i programu.
const PKG: &str = "vizrs-appmanager";
const MAC_APP: &str = "VizRS AppManager.app";

/// Sposób instalacji tego AppManagera.
#[derive(Debug, Clone, PartialEq)]
pub enum Install {
    AppImage(PathBuf),
    Deb,
    Rpm,
    /// program z archiwum `.tar.gz`
    Tar(PathBuf),
    /// instalator Inno Setup (obok programu `unins000.exe`); `user` – w `%LOCALAPPDATA%` (bez administratora)
    WinSetup {
        exe: PathBuf,
        user: bool,
    },
    /// program z archiwum `.zip`
    WinZip(PathBuf),
    /// `.app` z obrazu `.dmg`
    MacApp(PathBuf),
}

/// Architektura w nazwie obrazu `.dmg` AppManagera (ta, na którą zbudowano program): Apple Silicon albo Intel.
const MAC_ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "x86_64"
};

impl Install {
    /// Plik w wydaniu dla wersji `v`.
    pub fn asset(&self, v: &str) -> String {
        match self {
            Install::AppImage(_) => format!("VizRS-AppManager-{v}-x86_64.AppImage"),
            Install::Deb => format!("{PKG}_{v}_amd64.deb"),
            Install::Rpm => format!("{PKG}-{v}-1.x86_64.rpm"),
            Install::Tar(_) => format!("VizRS-AppManager-{v}-linux-x86_64.tar.gz"),
            Install::WinSetup { .. } => format!("VizRS-AppManager-{v}-windows-x86_64-setup.exe"),
            Install::WinZip(_) => format!("VizRS-AppManager-{v}-windows-x86_64.zip"),
            Install::MacApp(_) => format!("VizRS-AppManager-{v}-macos-{MAC_ARCH}.dmg"),
        }
    }

    /// Instalacja wymaga hasła administratora / zgody UAC.
    pub fn needs_admin(&self) -> bool {
        match self {
            Install::Deb | Install::Rpm => true,
            Install::WinSetup { user, .. } => !user,
            _ => false,
        }
    }
}

pub fn current_version() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("wersja w Cargo.toml")
}

/// Program zbudowany ze źródeł (`…/target/debug|release/…`) – bez samoaktualizacji.
fn from_source(exe: &Path) -> bool {
    exe.ancestors().any(|a| {
        a.file_name().is_some_and(|n| n == "debug" || n == "release")
            && a.parent().and_then(Path::file_name).is_some_and(|n| n == "target")
    })
}

/// Jak zainstalowany jest ten AppManager; `None` – zbudowany ze źródeł albo nieznany sposób.
pub fn current() -> Option<Install> {
    let exe = std::env::current_exe().ok()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    if cfg!(target_os = "linux") {
        // AppImage: runtime podaje ścieżkę obrazu (program działa z punktu montowania)
        if let Some(img) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()) {
            return Some(Install::AppImage(img));
        }
        if from_source(&exe) {
            return None;
        }
        if exe == Path::new("/usr/bin").join(PKG) {
            if system::deb_version(PKG).is_some() {
                return Some(Install::Deb);
            }
            if system::rpm_version(PKG).is_some() {
                return Some(Install::Rpm);
            }
            return None;
        }
        return Some(Install::Tar(exe));
    }
    if from_source(&exe) {
        return None;
    }
    if cfg!(windows) {
        let dir = exe.parent()?;
        if dir.join("unins000.exe").is_file() {
            let local = std::env::var_os("LOCALAPPDATA")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from);
            let user = local.is_some_and(|l| exe.starts_with(std::fs::canonicalize(&l).unwrap_or(l)));
            return Some(Install::WinSetup { exe, user });
        }
        return Some(Install::WinZip(exe));
    }
    if cfg!(target_os = "macos") {
        return exe
            .ancestors()
            .find(|a| a.extension().is_some_and(|x| x == "app"))
            .map(|a| Install::MacApp(a.to_path_buf()));
    }
    None
}

/// Instalacja pobranej paczki `file`. Windows: przygotowanie ukrytego pomocnika, który zrobi to po zamknięciu
/// AppManagera (katalog `work` z paczką musi przetrwać – usuwa go pomocnik).
pub fn apply(inst: &Install, p: &Platform, file: &Path, work: &Path) -> Result<(), String> {
    let f = file.to_str().ok_or_else(|| t("ścieżka paczki nie jest UTF-8"))?;
    match inst {
        Install::AppImage(dst) => system::replace_executable(dst, file),
        Install::Deb => run(cmd("pkexec").args(["apt-get", "install", "-y", "--allow-downgrades", f])),
        Install::Rpm => match p.pkg {
            LinuxPkg::Zypper => {
                run(cmd("pkexec").args(["zypper", "--non-interactive", "install", "--allow-unsigned-rpm", f]))
            }
            _ => run(cmd("pkexec").args(["dnf", "install", "-y", "--nogpgcheck", f])),
        },
        Install::Tar(dst) => {
            let out = work.join("x");
            std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            run(cmd("tar").arg("-xzf").arg(file).arg("-C").arg(&out))?;
            let new = find_file(&out, PKG, 3).ok_or_else(|| tf("w archiwum nie ma {name}", &[("name", PKG)]))?;
            system::replace_executable(dst, &new)
        }
        Install::WinSetup { exe, user } => windows_helper(file, exe, work, Some(*user)),
        Install::WinZip(exe) => windows_helper(file, exe, work, None),
        Install::MacApp(dst) => system::install_dmg(MAC_APP, f, dst, true, work),
    }
}

/// Plik o nazwie `name` w katalogu (do `depth` poziomów) – archiwum ma katalog z wersją w nazwie.
fn find_file(dir: &Path, name: &str, depth: u8) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    let mut sub = Vec::new();
    for e in rd.flatten().take(100) {
        let p = e.path();
        if p.is_file() && e.file_name() == name {
            return Some(p);
        }
        if p.is_dir() {
            sub.push(p);
        }
    }
    (depth > 0)
        .then(|| sub.iter().find_map(|d| find_file(d, name, depth - 1)))
        .flatten()
}

/// Skrypt ukrytego pomocnika Windows: czeka na zamknięcie AppManagera, instaluje (instalator w trybie bardzo cichym
/// albo podmiana programu z `.zip`), uruchamia nową wersję i sprząta. Dane wyłącznie w zmiennych środowiska.
fn windows_script(user: Option<bool>) -> String {
    let install = match user {
        Some(true) => "Start-Process -FilePath $env:VIZRS_AM_FILE -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CURRENTUSER' -Wait".to_string(),
        // dla wszystkich – okno UAC (jedyne okno aktualizacji)
        Some(false) => "Start-Process -FilePath $env:VIZRS_AM_FILE -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/ALLUSERS' -Verb RunAs -WindowStyle Hidden -Wait".to_string(),
        None => "$x = Join-Path $env:VIZRS_AM_WORK 'x'; Expand-Archive -LiteralPath $env:VIZRS_AM_FILE -DestinationPath $x -Force; $n = Get-ChildItem -LiteralPath $x -Recurse -Filter 'vizrs-appmanager.exe' | Select-Object -First 1; Copy-Item -LiteralPath $n.FullName -Destination $env:VIZRS_AM_EXE -Force".to_string(),
    };
    format!(
        "$ErrorActionPreference='Stop'; try {{ Wait-Process -Id $env:VIZRS_AM_PID -Timeout 120 -ErrorAction SilentlyContinue; {install} }} finally {{ Start-Process -FilePath $env:VIZRS_AM_EXE; Start-Sleep -Seconds 2; Remove-Item -LiteralPath $env:VIZRS_AM_WORK -Recurse -Force -ErrorAction SilentlyContinue }}"
    )
}

fn windows_helper(file: &Path, exe: &Path, work: &Path, user: Option<bool>) -> Result<(), String> {
    let mut c = cmd("powershell");
    c.args([
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        &windows_script(user),
    ])
    .env("VIZRS_AM_PID", std::process::id().to_string())
    .env("VIZRS_AM_FILE", file)
    .env("VIZRS_AM_EXE", exe)
    .env("VIZRS_AM_WORK", work)
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null());
    // pomocnik żyje dalej po zamknięciu AppManagera
    c.spawn()
        .map(|_| ())
        .map_err(|e| tf("nie uruchomiono pomocnika aktualizacji: {e}", &[("e", &e.to_string())]))
}

/// Ponowne uruchomienie po aktualizacji: nowa wersja startuje, ta się kończy. Windows – nową uruchamia pomocnik.
pub fn restart(inst: &Install) -> Result<(), String> {
    let spawned = match inst {
        Install::AppImage(p) | Install::Tar(p) => cmd(p).spawn().map(|_| ()),
        Install::Deb | Install::Rpm => cmd(Path::new("/usr/bin").join(PKG)).spawn().map(|_| ()),
        Install::MacApp(p) => cmd("open").arg("-n").arg(p).spawn().map(|_| ()),
        Install::WinSetup { .. } | Install::WinZip(_) => Ok(()),
    };
    spawned.map_err(|e| tf("nie uruchomiono nowej wersji: {e}", &[("e", &e.to_string())]))?;
    std::process::exit(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_asset_names() {
        // te same nazwy co w wydaniu appmanager-v26.12.2 (packaging/*, appmanager-release.yml)
        let v = "26.12.2";
        let names = [
            Install::AppImage(PathBuf::new()).asset(v),
            Install::Deb.asset(v),
            Install::Rpm.asset(v),
            Install::Tar(PathBuf::new()).asset(v),
            Install::WinSetup {
                exe: PathBuf::new(),
                user: true,
            }
            .asset(v),
            Install::WinZip(PathBuf::new()).asset(v),
            Install::MacApp(PathBuf::new()).asset(v),
        ];
        assert_eq!(
            names,
            [
                "VizRS-AppManager-26.12.2-x86_64.AppImage",
                "vizrs-appmanager_26.12.2_amd64.deb",
                "vizrs-appmanager-26.12.2-1.x86_64.rpm",
                "VizRS-AppManager-26.12.2-linux-x86_64.tar.gz",
                "VizRS-AppManager-26.12.2-windows-x86_64-setup.exe",
                "VizRS-AppManager-26.12.2-windows-x86_64.zip",
                "VizRS-AppManager-26.12.2-macos-arm64.dmg",
            ]
            .map(|n| if cfg!(target_arch = "aarch64") {
                n.to_string()
            } else {
                n.replace("macos-arm64", "macos-x86_64")
            })
        );
        assert!(Install::Deb.needs_admin() && !Install::Tar(PathBuf::new()).needs_admin());
    }

    #[test]
    fn source_builds_do_not_update() {
        assert!(from_source(Path::new(
            "/home/o/VizRS/appmanager/target/release/vizrs-appmanager"
        )));
        assert!(from_source(Path::new("/x/target/debug/deps/vizrs_appmanager-ab12")));
        assert!(!from_source(Path::new("/usr/bin/vizrs-appmanager")));
        assert!(!from_source(Path::new("/home/o/release/vizrs-appmanager")));
        // ten test sam działa z target/ – bez samoaktualizacji (poza AppImage)
        if std::env::var_os("APPIMAGE").is_none() {
            assert_eq!(current(), None);
        }
    }

    #[test]
    fn windows_helper_is_quiet() {
        let user = windows_script(Some(true));
        assert!(user.contains("/VERYSILENT") && user.contains("/CURRENTUSER") && !user.contains("RunAs"));
        let all = windows_script(Some(false));
        assert!(all.contains("/ALLUSERS") && all.contains("-Verb RunAs"));
        // dane tylko przez zmienne środowiska, nowa wersja startuje także po błędzie
        for s in [user, all, windows_script(None)] {
            assert!(s.contains("Wait-Process -Id $env:VIZRS_AM_PID") && s.contains("finally"));
            assert!(!s.contains("\"") && !s.contains("VizRS-AppManager-"));
        }
    }

    #[test]
    fn finds_program_in_archive() {
        let d = std::env::temp_dir().join(format!("vizrs-am-tar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let sub = d.join("VizRS-AppManager-26.12.3-linux-x86_64");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("THIRD-PARTY.md"), "x").unwrap();
        std::fs::write(sub.join(PKG), "bin").unwrap();
        assert_eq!(find_file(&d, PKG, 3), Some(sub.join(PKG)));
        assert_eq!(find_file(&d, "brak", 3), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
