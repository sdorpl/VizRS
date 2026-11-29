//! Aplikacje natywne pakietu VizRS i ich paczki w wydaniach GitHuba.
//! Nazwy plików różnią się między aplikacjami (bundler Tauri, własne skrypty CG System), więc każda paczka jest
//! wpisana jawnie jako wzór z `{v}` = wersja wydania bez „v”. Zmiana nazwy paczki w wydaniu aplikacji = zmiana tutaj.

use crate::platform::{Arch, LinuxPkg, Os, Platform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// pakiet Debian/Ubuntu – `apt-get install`
    Deb,
    /// pakiet Fedora/openSUSE – `dnf` / `zypper`
    Rpm,
    /// AppImage – do `/opt/vizrs/<id>.AppImage` z wpisem w menu
    AppImage,
    /// instalator Inno Setup (okno Trio) – `/ALLUSERS`
    InnoSetup,
    /// pakiet Windows Installer – `msiexec /i`
    Msi,
    /// instalator NSIS z bundlera Tauri
    Nsis,
    /// obraz macOS z aplikacją `.app` – do `/Applications`
    Dmg,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Deb => ".deb",
            Kind::Rpm => ".rpm",
            Kind::AppImage => "AppImage",
            Kind::InnoSetup | Kind::Nsis => "instalator .exe",
            Kind::Msi => ".msi",
            Kind::Dmg => ".dmg",
        }
    }

    /// Zapis w ustawieniach (wybór formatu na Linuksie).
    pub fn key(self) -> &'static str {
        match self {
            Kind::Deb => "deb",
            Kind::Rpm => "rpm",
            Kind::AppImage => "appimage",
            Kind::InnoSetup => "inno",
            Kind::Msi => "msi",
            Kind::Nsis => "nsis",
            Kind::Dmg => "dmg",
        }
    }
}

pub struct App {
    /// identyfikator: litery, cyfry i `-` (nazwa pliku AppImage w `/opt/vizrs`, wpis menu)
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// `właściciel/repo` na GitHubie
    pub repo: &'static str,
    /// paczki w kolejności pierwszeństwa dla danego systemu
    pub packages: &'static [(Kind, &'static str)],
    /// nazwa pakietu `.deb`
    pub deb: Option<&'static str>,
    /// nazwa pakietu `.rpm`
    pub rpm: Option<&'static str>,
    /// nazwa `.app` w obrazie `.dmg` i w `/Applications`
    pub mac_app: &'static str,
    /// początek `DisplayName` w rejestrze Windows (Programy i funkcje)
    pub win_name: &'static str,
    /// plik programu w katalogu instalacji Windows
    pub win_exe: &'static str,
    /// program na Linuksie po instalacji z `.deb` / `.rpm` i jego argumenty
    pub linux_cmd: &'static [&'static str],
    /// argumenty przy uruchomieniu (Windows, AppImage)
    pub args: &'static [&'static str],
    /// nazwa procesu (sprawdzenie, czy aplikacja działa – działającej nie podmieniamy)
    pub process: &'static str,
    pub icon: &'static [u8],
    /// litera na ikonie – trzy aplikacje mają dziś ten sam obrazek VizRS
    pub badge: &'static str,
}

pub const APPS: &[App] = &[
    App {
        id: "vizrs-trio",
        name: "VizRS Trio",
        about: "Playout grafiki na żywo: strony, rundown, TAKE / CONTINUE / OUT, podgląd wyjścia dla OBS.",
        repo: "sdorpl/VizRS-CG-System",
        packages: &[
            (Kind::Deb, "vizrs_{v}_amd64.deb"),
            (Kind::Rpm, "vizrs-{v}-1.x86_64.rpm"),
            (Kind::AppImage, "VizRS-Trio-{v}-x86_64.AppImage"),
            (Kind::InnoSetup, "VizRS-Trio-{v}-windows-x86_64-setup.exe"),
            (Kind::Dmg, "VizRS-Trio-{v}-macos-arm64.dmg"),
        ],
        deb: Some("vizrs"),
        rpm: Some("vizrs"),
        mac_app: "VizRS Trio.app",
        win_name: "VizRS Trio",
        win_exe: "vizrs-shell.exe",
        linux_cmd: &["/usr/lib/vizrs/vizrs-window", "trio"],
        args: &["trio"],
        process: "vizrs-shell",
        icon: include_bytes!("../assets/icons/trio.png"),
        badge: "T",
    },
    App {
        id: "vizrs-cg-artist",
        name: "VizRS CG Artist",
        about: "Edytor scen i animacji grafiki: kanwa, oś czasu, paczki .cgpack, wysyłka na serwer VizRS.",
        repo: "sdorpl/VizRS-CG-Artist",
        packages: &[
            (Kind::Deb, "VizRS.CG.Artist_{v}_amd64.deb"),
            (Kind::Rpm, "VizRS.CG.Artist-{v}-1.x86_64.rpm"),
            (Kind::AppImage, "VizRS.CG.Artist_{v}_amd64.AppImage"),
            (Kind::Msi, "VizRS.CG.Artist_{v}_x64_en-US.msi"),
            (Kind::Dmg, "VizRS.CG.Artist_{v}_aarch64.dmg"),
        ],
        deb: Some("viz-rs-cg-artist"),
        rpm: Some("viz-rs-cg-artist"),
        mac_app: "VizRS CG Artist.app",
        win_name: "VizRS CG Artist",
        win_exe: "vizrs-cg-artist.exe",
        linux_cmd: &["/usr/bin/vizrs-cg-artist"],
        args: &[],
        process: "vizrs-cg-artist",
        icon: include_bytes!("../assets/icons/artist.png"),
        badge: "A",
    },
    App {
        id: "vizrs-cg-playout",
        name: "VizRS CG Playout",
        about: "Okno panelu kanału: ramówka, grafika VizRS, sloty na żywo i podgląd emisji na serwerze.",
        repo: "sdorpl/VizRS-CG-Playout",
        packages: &[
            (Kind::Deb, "VizRS-CG-Playout-{v}-amd64.deb"),
            (Kind::Rpm, "VizRS-CG-Playout-{v}-x86_64.rpm"),
            (Kind::AppImage, "VizRS-CG-Playout-{v}-x86_64.AppImage"),
            (Kind::Nsis, "VizRS-CG-Playout-{v}-windows-x86_64-setup.exe"),
            (Kind::Dmg, "VizRS-CG-Playout-{v}-macos-arm64.dmg"),
        ],
        deb: Some("viz-rs-cg-playout"),
        rpm: Some("viz-rs-cg-playout"),
        mac_app: "VizRS CG Playout.app",
        win_name: "VizRS CG Playout",
        win_exe: "vizrs-cg-playout.exe",
        linux_cmd: &["/usr/bin/vizrs-cg-playout"],
        args: &[],
        process: "vizrs-cg-playout",
        icon: include_bytes!("../assets/icons/playout.png"),
        badge: "P",
    },
];

/// Rodzaje paczek dla systemu w kolejności pierwszeństwa (instalacja systemowa).
pub fn kinds_for(p: &Platform) -> &'static [Kind] {
    match (p.os, p.arch) {
        (Os::Linux, Arch::X86_64) => match p.pkg {
            LinuxPkg::Apt => &[Kind::Deb, Kind::AppImage],
            LinuxPkg::Dnf | LinuxPkg::Zypper => &[Kind::Rpm, Kind::AppImage],
            LinuxPkg::None => &[Kind::AppImage],
        },
        (Os::Windows, Arch::X86_64) => &[Kind::Msi, Kind::InnoSetup, Kind::Nsis],
        (Os::Macos, Arch::Aarch64) => &[Kind::Dmg],
        // Linux arm64, Windows arm64, Mac z Intelem – pakiet nie wydaje okien na te procesory
        _ => &[],
    }
}

impl App {
    /// Paczka dla systemu: (rodzaj, nazwa pliku) z wersją `v` (bez „v”).
    #[cfg(test)]
    pub fn package_for(&self, p: &Platform, v: &str) -> Option<(Kind, String)> {
        self.packages_for(p, v).into_iter().next()
    }

    /// Wszystkie paczki dla systemu w kolejności pierwszeństwa.
    pub fn packages_for(&self, p: &Platform, v: &str) -> Vec<(Kind, String)> {
        kinds_for(p)
            .iter()
            .filter_map(|k| {
                self.packages
                    .iter()
                    .find(|(pk, _)| pk == k)
                    .map(|(k, pat)| (*k, pat.replace("{v}", v)))
            })
            .collect()
    }

    /// Paczki dla systemu, które są w wydaniu (wybór na Linuksie: `.deb` / `.rpm` albo AppImage).
    pub fn available(&self, p: &Platform, v: &str, has: impl Fn(&str) -> bool) -> Vec<(Kind, String)> {
        self.packages_for(p, v).into_iter().filter(|(_, n)| has(n)).collect()
    }

    /// Pierwsza paczka dla systemu, która jest w wydaniu (starsze wydania nie mają np. `.deb` okna panelu);
    /// bez żadnej – pierwsza z listy (do komunikatu „brak pliku w wydaniu”).
    pub fn package_in(&self, p: &Platform, v: &str, has: impl Fn(&str) -> bool) -> Option<(Kind, String)> {
        let all = self.packages_for(p, v);
        all.iter()
            .find(|(_, n)| has(n))
            .cloned()
            .or_else(|| all.into_iter().next())
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(os: Os, arch: Arch, pkg: LinuxPkg) -> Platform {
        Platform { os, arch, pkg }
    }

    #[test]
    fn ids_are_safe_file_names() {
        for a in APPS {
            assert!(
                !a.id.is_empty()
                    && a.id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            );
            assert!(a.mac_app.ends_with(".app") && !a.mac_app.contains('/'));
        }
    }

    #[test]
    fn picks_the_system_package() {
        let trio = &APPS[0];
        let deb = p(Os::Linux, Arch::X86_64, LinuxPkg::Apt);
        assert_eq!(
            trio.package_for(&deb, "26.11.16"),
            Some((Kind::Deb, "vizrs_26.11.16_amd64.deb".into()))
        );
        // Fedora: .rpm wszystkich trzech (Trio od wydania po 26.11.16, okno panelu po 26.11.40)
        let rpm = p(Os::Linux, Arch::X86_64, LinuxPkg::Dnf);
        assert_eq!(
            trio.package_for(&rpm, "26.11.17").unwrap().1,
            "vizrs-26.11.17-1.x86_64.rpm"
        );
        assert_eq!(
            APPS[1].package_for(&rpm, "26.11.14").unwrap().1,
            "VizRS.CG.Artist-26.11.14-1.x86_64.rpm"
        );
        // okno panelu: .deb od wydania po 26.11.40; w starszym wydaniu (bez .deb) – AppImage, który w nim jest
        assert_eq!(
            APPS[2].package_for(&deb, "26.11.41").unwrap().1,
            "VizRS-CG-Playout-26.11.41-amd64.deb"
        );
        let old = ["VizRS-CG-Playout-26.11.40-x86_64.AppImage"];
        assert_eq!(
            APPS[2].package_in(&deb, "26.11.40", |n| old.contains(&n)).unwrap(),
            (Kind::AppImage, old[0].to_string())
        );
        // nic z listy w wydaniu – pierwsza paczka (komunikat o braku)
        assert_eq!(APPS[2].package_in(&deb, "1", |_| false).unwrap().0, Kind::Deb);
        let win = p(Os::Windows, Arch::X86_64, LinuxPkg::None);
        assert_eq!(APPS[1].package_for(&win, "26.11.14").unwrap().0, Kind::Msi);
        assert_eq!(trio.package_for(&win, "26.11.16").unwrap().0, Kind::InnoSetup);
        let mac = p(Os::Macos, Arch::Aarch64, LinuxPkg::None);
        assert_eq!(
            APPS[2].package_for(&mac, "26.11.40").unwrap().1,
            "VizRS-CG-Playout-26.11.40-macos-arm64.dmg"
        );
        // Mac z Intelem: paczki tylko na Apple Silicon
        assert!(trio
            .package_for(&p(Os::Macos, Arch::X86_64, LinuxPkg::None), "1")
            .is_none());
    }
}
