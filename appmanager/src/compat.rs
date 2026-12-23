//! Zgodność wersji aplikacji zainstalowanych na tym komputerze (PLAN-appmanager E4).
//! Reguły to wiersze tabeli „Minimalne wersje sąsiadów” z `ZGODNOSC.md`, w których obie strony są programami z paczek.
//! Wymagania wobec serwerów (panel, ErsatzTV, obrazy Dockera) tu nie trafiają – AppManager ich wersji nie zna.
//! VizRS Trio jest z paczki VizRS CG System, więc jego wersja to wersja serwera `vizrs` na tym komputerze.
//! Nowe wymaganie = wiersz w `ZGODNOSC.md` i reguła tutaj; test niżej pilnuje, żeby się nie rozeszły.

use crate::lang::t;
use crate::version::Version;

struct Rule {
    /// aplikacja (`App::id`) i najstarsza jej wersja z tym wymaganiem
    app: &'static str,
    since: &'static str,
    /// sąsiad i jego najstarsza wystarczająca wersja
    needs: &'static str,
    min: &'static str,
    /// co nie działa ze starszym sąsiadem
    why: fn() -> String,
}

const RULES: &[Rule] = &[
    Rule {
        app: "vizrs-cg-artist",
        since: "26.11.10",
        needs: "vizrs-trio",
        min: "26.11.9",
        why: || t("powiązania scen (dock) działają w uproszczeniu"),
    },
    Rule {
        app: "vizrs-cg-artist",
        since: "26.11.12",
        needs: "vizrs-trio",
        min: "26.11.11",
        why: || t("bez logowania kontem panelu"),
    },
    Rule {
        app: "vizrs-cg-artist",
        since: "26.12.12",
        needs: "vizrs-trio",
        min: "26.12.10",
        why: || t("wysyłka nie nadpisze zmienionego pliku"),
    },
];

/// Za stary sąsiad: `App::id`, wersja, od której wszystko działa, i skutki.
pub struct Old {
    pub needs: &'static str,
    pub min: &'static str,
    pub why: Vec<String>,
}

/// Sąsiedzi za starzy dla `app` w wersji `have`; `installed` – wersja zainstalowanej aplikacji (`None` – nie ma jej tutaj).
pub fn too_old(app: &str, have: &Version, installed: impl Fn(&str) -> Option<Version>) -> Vec<Old> {
    let mut out: Vec<Old> = vec![];
    for r in RULES.iter().filter(|r| r.app == app) {
        let (Some(since), Some(min)) = (Version::parse(r.since), Version::parse(r.min)) else {
            continue;
        };
        if *have < since || !installed(r.needs).is_some_and(|v| v < min) {
            continue;
        }
        match out.iter_mut().find(|o| o.needs == r.needs) {
            Some(o) => {
                if Version::parse(o.min).is_some_and(|m| m < min) {
                    o.min = r.min;
                }
                o.why.push((r.why)());
            }
            None => out.push(Old {
                needs: r.needs,
                min: r.min,
                why: vec![(r.why)()],
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::APPS;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn warns_only_about_installed_older_neighbour() {
        let check = |have: &str, cg: Option<&str>| {
            too_old("vizrs-cg-artist", &v(have), |id| {
                assert_eq!(id, "vizrs-trio");
                cg.map(v)
            })
        };
        assert!(check("26.12.12", None).is_empty(), "sąsiada nie ma na tym komputerze");
        assert!(check("26.12.12", Some("26.12.10")).is_empty());
        assert!(check("26.11.9", Some("26.11.1")).is_empty(), "Artist sprzed wymagania");
        let o = check("26.12.10", Some("26.11.10"));
        assert_eq!((o.len(), o[0].min, o[0].why.len()), (1, "26.11.11", 1));
        // kilka wymagań naraz: jedna uwaga z najwyższą wersją
        let o = check("26.12.12", Some("26.11.8"));
        assert_eq!((o.len(), o[0].min, o[0].why.len()), (1, "26.12.10", 3));
        assert!(too_old("vizrs-trio", &v("26.12.12"), |_| Some(v("1.0"))).is_empty());
    }

    /// Każda reguła ma wiersz w `ZGODNOSC.md` z tymi samymi aplikacjami i wersjami.
    #[test]
    fn rules_match_zgodnosc() {
        let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../ZGODNOSC.md")).unwrap();
        let table = doc.split("## Minimalne wersje sąsiadów").nth(1).unwrap();
        let name = |id: &str| match APPS.iter().find(|a| a.id == id).expect(id).name {
            "VizRS Trio" => "VizRS CG System",
            n => n,
        };
        for r in RULES {
            assert!(
                table.lines().any(|l| {
                    let c: Vec<&str> = l.split('|').map(str::trim).collect();
                    c.len() > 3
                        && c[1].contains(name(r.app))
                        && c[1].contains(r.since)
                        && c[2].contains(name(r.needs))
                        && c[2].contains(&format!("≥ {}", r.min))
                }),
                "brak wiersza: {} {} → {} {}",
                r.app,
                r.since,
                r.needs,
                r.min
            );
        }
    }
}
