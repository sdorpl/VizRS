//! Aplikacje natywne pakietu VizRS i ich paczki w wydaniach GitHuba.
//! Nazwy plików różnią się między aplikacjami (bundler Tauri, własne skrypty CG System), więc każda paczka jest
//! wpisana jawnie jako wzór z `{v}` = wersja wydania bez „v”. Zmiana nazwy paczki w wydaniu aplikacji = zmiana tutaj.

use crate::lang::{self, t};
use crate::platform::{Arch, LinuxPkg, Os, Platform};

/// Zakres instalacji: dla wszystkich (systemowo, hasło / UAC) albo tylko dla bieżącego użytkownika.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    System,
    User,
}

impl Scope {
    pub fn label(self) -> String {
        match self {
            Scope::System => t("dla wszystkich"),
            Scope::User => t("tylko dla mnie"),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Scope::System => "system",
            Scope::User => "user",
        }
    }

    pub fn from_key(k: &str) -> Option<Scope> {
        [Scope::System, Scope::User].into_iter().find(|s| s.key() == k)
    }

    fn bit(self) -> u8 {
        match self {
            Scope::System => SYS,
            Scope::User => USR,
        }
    }
}

/// Paczka instaluje dla wszystkich.
const SYS: u8 = 1;
/// Paczka instaluje dla bieżącego użytkownika.
const USR: u8 = 2;
const BOTH: u8 = SYS | USR;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// pakiet Debian/Ubuntu – `apt-get install`
    Deb,
    /// pakiet Fedora/openSUSE – `dnf` / `zypper`
    Rpm,
    /// AppImage – do `/opt/vizrs/<id>.AppImage` (dla wszystkich) albo `~/Applications/<id>.AppImage` (dla mnie),
    /// z wpisem w menu
    AppImage,
    /// instalator Inno Setup (okno Trio) – `/ALLUSERS` albo `/CURRENTUSER`
    InnoSetup,
    /// pakiet Windows Installer – `msiexec /i`
    Msi,
    /// instalator NSIS z bundlera Tauri (tryb ustalony w paczce: okno panelu – dla wszystkich, Artist – dla użytkownika)
    Nsis,
    /// obraz macOS z aplikacją `.app` – do `/Applications` albo `~/Applications`
    Dmg,
}

impl Kind {
    pub fn label(self) -> String {
        match self {
            Kind::Deb => ".deb".into(),
            Kind::Rpm => ".rpm".into(),
            Kind::AppImage => "AppImage".into(),
            Kind::InnoSetup | Kind::Nsis => t("instalator .exe"),
            Kind::Msi => ".msi".into(),
            Kind::Dmg => ".dmg".into(),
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
    /// dawne nazwy (wpisy w menu AppImage z wcześniejszych wersji: „VizRS Live”, „VizRS Artist”)
    pub aliases: &'static [&'static str],
    /// krótki opis na karcie – wyciąg z dokumentacji aplikacji (README centrum §2); przekład w słowniku `i18n/`
    pub about: &'static str,
    /// `właściciel/repo` na GitHubie
    pub repo: &'static str,
    /// pełna dokumentacja dla użytkownika: (język, ścieżka w repozytorium, gałąź `main`); pierwsza – polska
    pub docs: &'static [(&'static str, &'static str)],
    /// paczki: rodzaj, wzór nazwy, zakresy instalacji (`SYS`, `USR`, `BOTH`); `.dmg` – na Apple Silicon
    pub packages: &'static [(Kind, &'static str, u8)],
    /// wzór nazwy `.dmg` na Maca z Intelem (od 26.12.1 aplikacji; zakresy jak `.dmg` z `packages`)
    pub dmg_x64: &'static str,
    /// nazwa pakietu `.deb`
    pub deb: Option<&'static str>,
    /// nazwa pakietu `.rpm`
    pub rpm: Option<&'static str>,
    /// dawne nazwy pakietów `.deb` / `.rpm` (okno panelu jako VizRS Live: `viz-rs-live`) – wykrywane, a przy
    /// aktualizacji usuwane w tej samej transakcji co instalacja pakietu pod bieżącą nazwą
    pub old_pkgs: &'static [&'static str],
    /// identyfikatory `.app` (`CFBundleIdentifier` z `tauri.conf.json` aplikacji): bieżący, potem dawne –
    /// rozpoznanie `.app` przemianowanej albo poza `/Applications`
    pub mac_ids: &'static [&'static str],
    /// nazwa `.app` w obrazie `.dmg` i w `/Applications`
    pub mac_app: &'static str,
    /// początek `DisplayName` w rejestrze Windows (Programy i funkcje)
    pub win_name: &'static str,
    /// plik programu w katalogu instalacji Windows
    pub win_exe: &'static str,
    /// dawne pliki programu na Windows (VizRS Live: `vizrs-live-desktop.exe`)
    pub old_exes: &'static [&'static str],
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
        aliases: &[],
        about: "Stanowisko operatora grafiki na żywo z VizRS CG System w oknie natywnym. Wybór i wypełnianie stron, TAKE / CONTINUE / OUT, rundown, karuzele i makra oraz podgląd przezroczystego wyjścia 1920×1080 dla OBS i vMix. Bez serwera zdalnego uruchamia lokalny serwer grafiki, ze zdalnym łączy się tokenem albo kontem panelu; skróty globalne, ikona w zasobniku, wiele monitorów.",
        repo: "sdorpl/VizRS-CG-System",
        docs: &[("pl", "docs/INSTRUKCJA-poczatkujacy.md"), ("en", "docs/GUIDE-beginner.md")],
        packages: &[
            (Kind::Deb, "vizrs_{v}_amd64.deb", SYS),
            (Kind::Rpm, "vizrs-{v}-1.x86_64.rpm", SYS),
            (Kind::AppImage, "VizRS-Trio-{v}-x86_64.AppImage", BOTH),
            (Kind::InnoSetup, "VizRS-Trio-{v}-windows-x86_64-setup.exe", BOTH),
            (Kind::Dmg, "VizRS-Trio-{v}-macos-arm64.dmg", BOTH),
        ],
        dmg_x64: "VizRS-Trio-{v}-macos-x86_64.dmg",
        deb: Some("vizrs"),
        rpm: Some("vizrs"),
        old_pkgs: &[],
        mac_ids: &["pl.vizrs.Trio"],
        mac_app: "VizRS Trio.app",
        win_name: "VizRS Trio",
        win_exe: "vizrs-shell.exe",
        old_exes: &[],
        linux_cmd: &["/usr/lib/vizrs/vizrs-window", "trio"],
        args: &["trio"],
        process: "vizrs-shell",
        icon: include_bytes!("../assets/icons/trio.png"),
        badge: "T",
    },
    App {
        id: "vizrs-cg-artist",
        name: "VizRS CG Artist",
        aliases: &["VizRS Artist"],
        about: "Edytor scen i animacji grafiki, którą potem gra VizRS Trio. Kanwa 1:1 z prowadnicami i bezpiecznymi strefami, drzewo sceny, oś czasu z presetami ruchu i kluczami, reguły dock. Działa lokalnie bez serwera albo na serwerze zdalnym; gotowe sceny wysyła na serwer albo eksportuje w paczce .cgpack.",
        repo: "sdorpl/VizRS-CG-Artist",
        docs: &[("pl", "docs/DOKUMENTACJA.md"), ("en", "README.md")],
        packages: &[
            (Kind::Deb, "VizRS.CG.Artist_{v}_amd64.deb", SYS),
            (Kind::Rpm, "VizRS.CG.Artist-{v}-1.x86_64.rpm", SYS),
            (Kind::AppImage, "VizRS.CG.Artist_{v}_amd64.AppImage", BOTH),
            (Kind::Msi, "VizRS.CG.Artist_{v}_x64_en-US.msi", SYS),
            // instalator NSIS z bundlera Tauri w trybie domyślnym – dla bieżącego użytkownika
            (Kind::Nsis, "VizRS-CG-Artist-{v}-windows-x86_64-setup.exe", USR),
            (Kind::Dmg, "VizRS.CG.Artist_{v}_aarch64.dmg", BOTH),
        ],
        dmg_x64: "VizRS.CG.Artist_{v}_x64.dmg",
        deb: Some("viz-rs-cg-artist"),
        rpm: Some("viz-rs-cg-artist"),
        old_pkgs: &[],
        mac_ids: &["pl.vizrs.CgArtist"],
        mac_app: "VizRS CG Artist.app",
        win_name: "VizRS CG Artist",
        win_exe: "vizrs-cg-artist.exe",
        old_exes: &[],
        linux_cmd: &["/usr/bin/vizrs-cg-artist"],
        args: &[],
        process: "vizrs-cg-artist",
        icon: include_bytes!("../assets/icons/artist.png"),
        badge: "A",
    },
    App {
        id: "vizrs-cg-playout",
        name: "VizRS CG Playout",
        aliases: &["VizRS Live"],
        about: "Okno panelu kanału VizRS CG Playout – automatyki emisji nad ErsatzTV – na serwerze, z logowaniem tokenem albo kontem operatora. Co leci i co następne, warstwy grafiki VizRS, przejęcia anteny przez studio, mozaika podglądów; ramówka, media, EPG, as-run i konta. Podgląd strumieni i grafiki kanału przez lokalnego pośrednika.",
        repo: "sdorpl/VizRS-CG-Playout",
        docs: &[("pl", "docs/INSTRUKCJA.md"), ("en", "docs/GUIDE.md")],
        packages: &[
            (Kind::Deb, "VizRS-CG-Playout-{v}-amd64.deb", SYS),
            (Kind::Rpm, "VizRS-CG-Playout-{v}-x86_64.rpm", SYS),
            (Kind::AppImage, "VizRS-CG-Playout-{v}-x86_64.AppImage", BOTH),
            // installMode perMachine (od 26.11.41) – tylko dla wszystkich
            (Kind::Nsis, "VizRS-CG-Playout-{v}-windows-x86_64-setup.exe", SYS),
            (Kind::Dmg, "VizRS-CG-Playout-{v}-macos-arm64.dmg", BOTH),
        ],
        dmg_x64: "VizRS-CG-Playout-{v}-macos-x86_64.dmg",
        deb: Some("viz-rs-cg-playout"),
        rpm: Some("viz-rs-cg-playout"),
        // VizRS Live (do 2026-11-15 osobne repo; paczki z bundlera Tauri: nazwa z productName „VizRS Live”)
        old_pkgs: &["viz-rs-live"],
        mac_ids: &["pl.vizrs.CgPlayout", "pl.vizrs.Live"],
        mac_app: "VizRS CG Playout.app",
        win_name: "VizRS CG Playout",
        win_exe: "vizrs-cg-playout.exe",
        old_exes: &["vizrs-live-desktop.exe"],
        linux_cmd: &["/usr/bin/vizrs-cg-playout"],
        args: &[],
        process: "vizrs-cg-playout",
        icon: include_bytes!("../assets/icons/playout.png"),
        badge: "P",
    },
];

/// Rodzaje paczek dla systemu i zakresu w kolejności pierwszeństwa. Tylko dla mnie: `.deb` / `.rpm` / `.msi`
/// instalują zawsze systemowo, więc na Linuksie zostaje AppImage w katalogu domowym.
pub fn kinds_for(p: &Platform, scope: Scope) -> &'static [Kind] {
    match (p.os, p.arch, scope) {
        (Os::Linux, Arch::X86_64, Scope::System) => match p.pkg {
            LinuxPkg::Apt => &[Kind::Deb, Kind::AppImage],
            LinuxPkg::Dnf | LinuxPkg::Zypper => &[Kind::Rpm, Kind::AppImage],
            LinuxPkg::None => &[Kind::AppImage],
        },
        (Os::Linux, Arch::X86_64, Scope::User) => &[Kind::AppImage],
        (Os::Windows, Arch::X86_64, Scope::System) => &[Kind::Msi, Kind::InnoSetup, Kind::Nsis],
        (Os::Windows, Arch::X86_64, Scope::User) => &[Kind::InnoSetup, Kind::Nsis],
        // Apple Silicon i Intel (Intel – wydania aplikacji od 26.12.1)
        (Os::Macos, _, _) => &[Kind::Dmg],
        // Linux arm64, Windows arm64 – pakiet nie wydaje okien na te procesory
        _ => &[],
    }
}

impl App {
    /// Paczka dla systemu: (rodzaj, nazwa pliku) z wersją `v` (bez „v”).
    #[cfg(test)]
    pub fn package_for(&self, p: &Platform, scope: Scope, v: &str) -> Option<(Kind, String)> {
        self.packages_for(p, scope, v).into_iter().next()
    }

    /// Wszystkie paczki dla systemu i zakresu w kolejności pierwszeństwa.
    pub fn packages_for(&self, p: &Platform, scope: Scope, v: &str) -> Vec<(Kind, String)> {
        kinds_for(p, scope)
            .iter()
            .filter_map(|k| {
                self.packages
                    .iter()
                    .find(|(pk, _, sc)| pk == k && sc & scope.bit() != 0)
                    .map(|(k, pat, _)| {
                        let pat = if *k == Kind::Dmg && p.arch == Arch::X86_64 {
                            self.dmg_x64
                        } else {
                            pat
                        };
                        (*k, pat.replace("{v}", v))
                    })
            })
            .collect()
    }

    /// Paczki dla systemu i zakresu, które są w wydaniu (wybór na Linuksie: `.deb` / `.rpm` albo AppImage).
    pub fn available(&self, p: &Platform, scope: Scope, v: &str, has: impl Fn(&str) -> bool) -> Vec<(Kind, String)> {
        self.packages_for(p, scope, v)
            .into_iter()
            .filter(|(_, n)| has(n))
            .collect()
    }

    /// Pierwsza paczka dla systemu, która jest w wydaniu (starsze wydania nie mają np. `.deb` okna panelu);
    /// bez żadnej – pierwsza z listy (do komunikatu „brak pliku w wydaniu”).
    pub fn package_in(
        &self,
        p: &Platform,
        scope: Scope,
        v: &str,
        has: impl Fn(&str) -> bool,
    ) -> Option<(Kind, String)> {
        let all = self.packages_for(p, scope, v);
        all.iter()
            .find(|(_, n)| has(n))
            .cloned()
            .or_else(|| all.into_iter().next())
    }

    /// Początek i koniec nazwy AppImage z wydania (wykrywanie AppImage pobranych ręcznie).
    pub fn appimage_name(&self) -> Option<(&'static str, &'static str)> {
        self.packages
            .iter()
            .find(|(k, _, _)| *k == Kind::AppImage)
            .and_then(|(_, pat, _)| pat.split_once("{v}"))
    }

    /// Informacja o aktualizacji wpisywana przez wydanie aplikacji do AppImage (sekcja `.upd_info`; Gear Lever,
    /// AppImageUpdate, `src/appimage.rs`): `gh-releases-zsync|właściciel|repo|latest|<wzór AppImage>.zsync`.
    /// Zmiana wzoru nazwy AppImage w katalogu = zmiana w workflow wydania aplikacji.
    #[cfg(test)]
    pub fn update_info(&self) -> Option<String> {
        let (a, b) = self.appimage_name()?;
        Some(format!(
            "gh-releases-zsync|{}|latest|{a}*{b}.zsync",
            self.repo.replace('/', "|")
        ))
    }

    /// Nazwy do rozpoznawania AppImage pobranych ręcznie: bieżąca i dawne.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.aliases.iter().copied())
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    /// Opis w języku interfejsu.
    pub fn about(&self) -> String {
        t(self.about)
    }

    /// Pierwsze zdanie opisu w języku interfejsu (komentarz wpisu w menu systemu).
    pub fn summary(&self) -> String {
        let a = self.about();
        a.split_once(". ").map_or(a.clone(), |(s, _)| s.to_string())
    }

    /// Dokumentacja w języku interfejsu; bez niej – angielska (poza polskim), potem polska.
    pub fn docs_url(&self) -> String {
        self.docs_url_for(lang::code())
    }

    fn docs_url_for(&self, code: &str) -> String {
        let find = |c: &str| self.docs.iter().find(|(l, _)| *l == c).map(|(_, p)| *p);
        let path = find(code)
            .or_else(|| (code != "pl").then(|| find("en")).flatten())
            .unwrap_or(self.docs[0].1);
        format!("https://github.com/{}/blob/main/{path}", self.repo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(os: Os, arch: Arch, pkg: LinuxPkg) -> Platform {
        Platform { os, arch, pkg }
    }

    #[test]
    fn every_app_has_description_and_docs() {
        for a in APPS {
            assert!(a.about.len() > 80, "{}: opis za krótki", a.id);
            assert!(!a.about.contains("  "), "{}: podwójna spacja w opisie", a.id);
            assert_eq!(a.docs[0].0, "pl", "{}: pierwsza dokumentacja – polska", a.id);
            assert!(a.docs.iter().all(|(_, p)| p.ends_with(".md")), "{}", a.id);
            let base = format!("https://github.com/{}/blob/main/", a.repo);
            assert_eq!(a.docs_url_for("pl"), format!("{base}{}", a.docs[0].1));
            assert_ne!(a.docs_url_for("en"), a.docs_url_for("pl"), "{}: brak angielskiej", a.id);
            assert_eq!(a.docs_url_for("de"), a.docs_url_for("en"), "brak języka – angielska");
            assert!(!a.summary().is_empty() && a.summary().len() < a.about.len(), "{}", a.id);
        }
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
            // identyfikatory i nazwy idą jako argumenty `mdfind` / `apt-get` – bez cudzysłowów i spacji
            assert!(!a.mac_ids.is_empty());
            let safe = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-.+".contains(&b));
            assert!(a.mac_ids.iter().chain(a.old_pkgs).all(|s| safe(s)), "{}", a.id);
        }
    }

    #[test]
    fn picks_the_system_package() {
        let trio = &APPS[0];
        let deb = p(Os::Linux, Arch::X86_64, LinuxPkg::Apt);
        assert_eq!(
            trio.package_for(&deb, Scope::System, "26.11.16"),
            Some((Kind::Deb, "vizrs_26.11.16_amd64.deb".into()))
        );
        // Fedora: .rpm wszystkich trzech (Trio od wydania po 26.11.16, okno panelu po 26.11.40)
        let rpm = p(Os::Linux, Arch::X86_64, LinuxPkg::Dnf);
        assert_eq!(
            trio.package_for(&rpm, Scope::System, "26.11.17").unwrap().1,
            "vizrs-26.11.17-1.x86_64.rpm"
        );
        assert_eq!(
            APPS[1].package_for(&rpm, Scope::System, "26.11.14").unwrap().1,
            "VizRS.CG.Artist-26.11.14-1.x86_64.rpm"
        );
        // okno panelu: .deb od wydania po 26.11.40; w starszym wydaniu (bez .deb) – AppImage, który w nim jest
        assert_eq!(
            APPS[2].package_for(&deb, Scope::System, "26.11.41").unwrap().1,
            "VizRS-CG-Playout-26.11.41-amd64.deb"
        );
        let old = ["VizRS-CG-Playout-26.11.40-x86_64.AppImage"];
        assert_eq!(
            APPS[2]
                .package_in(&deb, Scope::System, "26.11.40", |n| old.contains(&n))
                .unwrap(),
            (Kind::AppImage, old[0].to_string())
        );
        // nic z listy w wydaniu – pierwsza paczka (komunikat o braku)
        assert_eq!(
            APPS[2].package_in(&deb, Scope::System, "1", |_| false).unwrap().0,
            Kind::Deb
        );
        let win = p(Os::Windows, Arch::X86_64, LinuxPkg::None);
        assert_eq!(
            APPS[1].package_for(&win, Scope::System, "26.11.14").unwrap().0,
            Kind::Msi
        );
        assert_eq!(
            trio.package_for(&win, Scope::System, "26.11.16").unwrap().0,
            Kind::InnoSetup
        );
        let mac = p(Os::Macos, Arch::Aarch64, LinuxPkg::None);
        assert_eq!(
            APPS[2].package_for(&mac, Scope::System, "26.11.40").unwrap().1,
            "VizRS-CG-Playout-26.11.40-macos-arm64.dmg"
        );
        // Mac z Intelem: własny obraz .dmg każdej aplikacji
        let intel = p(Os::Macos, Arch::X86_64, LinuxPkg::None);
        let names: Vec<String> = APPS
            .iter()
            .map(|a| a.package_for(&intel, Scope::User, "26.12.1").unwrap().1)
            .collect();
        assert_eq!(
            names,
            [
                "VizRS-Trio-26.12.1-macos-x86_64.dmg",
                "VizRS.CG.Artist_26.12.1_x64.dmg",
                "VizRS-CG-Playout-26.12.1-macos-x86_64.dmg",
            ]
        );
        // Linux arm64: okien na ten procesor pakiet nie wydaje
        assert!(trio
            .package_for(&p(Os::Linux, Arch::Aarch64, LinuxPkg::Apt), Scope::System, "1")
            .is_none());
    }

    #[test]
    fn user_scope() {
        let deb = p(Os::Linux, Arch::X86_64, LinuxPkg::Apt);
        // tylko dla mnie na Linuksie – AppImage w katalogu domowym
        assert_eq!(APPS[0].package_for(&deb, Scope::User, "1").unwrap().0, Kind::AppImage);
        let win = p(Os::Windows, Arch::X86_64, LinuxPkg::None);
        assert_eq!(APPS[0].package_for(&win, Scope::User, "1").unwrap().0, Kind::InnoSetup);
        // Artist: dla wszystkich .msi, dla mnie instalator NSIS
        assert_eq!(APPS[1].package_for(&win, Scope::System, "1").unwrap().0, Kind::Msi);
        assert_eq!(
            APPS[1].package_for(&win, Scope::User, "26.11.14").unwrap().1,
            "VizRS-CG-Artist-26.11.14-windows-x86_64-setup.exe"
        );
        // okno panelu: instalator tylko dla wszystkich
        assert!(APPS[2].package_for(&win, Scope::User, "1").is_none());
        assert_eq!(APPS[0].appimage_name(), Some(("VizRS-Trio-", "-x86_64.AppImage")));
    }

    #[test]
    fn update_info_matches_release_workflows() {
        // te same napisy wpisują workflow wydań (update-info.sh) – zmiana tu = zmiana tam
        let want = [
            "gh-releases-zsync|sdorpl|VizRS-CG-System|latest|VizRS-Trio-*-x86_64.AppImage.zsync",
            "gh-releases-zsync|sdorpl|VizRS-CG-Artist|latest|VizRS.CG.Artist_*_amd64.AppImage.zsync",
            "gh-releases-zsync|sdorpl|VizRS-CG-Playout|latest|VizRS-CG-Playout-*-x86_64.AppImage.zsync",
        ];
        for (app, w) in APPS.iter().zip(want) {
            let info = app.update_info().unwrap();
            assert_eq!(info, w);
            assert_eq!(crate::appimage::github_repo(&info).as_deref(), Some(app.repo));
        }
        assert_eq!(Scope::from_key("user"), Some(Scope::User));
    }
}
