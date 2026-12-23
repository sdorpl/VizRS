//! Okno AppManagera: karta na każdą aplikację (stan, wersje, paczka, Zainstaluj / Aktualizuj / Otwórz).
//! Sieć, instalacja i wykrywanie idą w wątkach; okno dostaje wyniki kanałem i nigdy nie czeka.
//!
//! Aktualizacje (E2): sprawdzanie przy starcie i co 6 godzin, powiadomienie systemowe o nowej wersji (raz na wersję),
//! „Aktualizuj wszystko” – kolejka, po jednej instalacji naraz (każda może pytać o hasło administratora); działająca
//! aplikacja jest aktualizowana zaraz po jej zamknięciu (do tego czasu karta czeka, z „Anuluj”).
//! Na Linuksie operator wybiera format paczki (`.deb` / `.rpm` albo AppImage); wybór jest zapamiętany, a aktualizacja
//! domyślnie idzie formatem, w którym aplikacja jest zainstalowana.
//! Samoaktualizacja AppManagera ([`crate::selfupdate`]): pasek nad kartami z nową wersją, instalacja w tle bez okien
//! instalatora i ponowne uruchomienie.
//! Zasobnik ([`crate::tray`]): stan ([`Manager`]) żyje dłużej niż okno ([`Window`]) – na Linuksie okno zamyka się,
//! a program zostaje w zasobniku i może je otworzyć ponownie.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, TextureHandle, Vec2};

use crate::catalog::{App, Kind, Scope, APPS};
use crate::compat;
use crate::lang::{self, t, tf};
use crate::platform::{Os, Platform};
use crate::release::{self, Release};
use crate::selfupdate::{self, Install};
use crate::settings::Settings;
use crate::system::{self, Installed};
use crate::theme::{self, bold, button, button_acc, pill, sec, semibold, Tone};
use crate::tray::{self, Cmd, Item, Tray};

/// Paczka do wyboru: rodzaj, plik, rozmiar.
type Pkg = (Kind, String, u64);
/// Wybrana paczka; rozmiar `None` – pliku nie ma w wydaniu.
type Picked = (Kind, String, Option<u64>);

/// Co ile sprawdzać nowe wydania, gdy okno jest otwarte.
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// Co ile sprawdzać, czy aplikacja czekająca na aktualizację już się zamknęła.
const WAIT_POLL: Duration = Duration::from_secs(3);

enum Msg {
    Detected(usize, Option<Installed>),
    Latest(usize, Result<Release, String>),
    /// postęp 0..1 (ujemny – bez znanego postępu), opis kroku, czeka na zamknięcie aplikacji („Anuluj”)
    Progress(usize, f32, String, bool),
    Done(usize, Result<String, String>),
    /// najnowsze wydanie AppManagera
    SelfLatest(Result<Release, String>),
    SelfProgress(f32, String),
    SelfDone(Result<(), String>),
}

/// Samoaktualizacja AppManagera.
struct SelfCard {
    /// sposób instalacji; `None` – zbudowany ze źródeł albo nieznany (bez samoaktualizacji)
    install: Option<Install>,
    latest: Option<Result<Release, String>>,
    job: Option<(f32, String)>,
    note: Option<(bool, String)>,
}

impl SelfCard {
    fn available(&self) -> Option<&Release> {
        self.latest
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .filter(|r| r.version > selfupdate::current_version())
    }
}

#[derive(Default)]
struct Card {
    installed: Option<Installed>,
    detected: bool,
    latest: Option<Result<Release, String>>,
    /// trwa instalacja: postęp 0..1 (ujemny – bez znanego postępu), opis kroku, czekanie na zamknięcie aplikacji
    job: Option<(f32, String, bool)>,
    /// przerwanie czekania na zamknięcie aplikacji
    cancel: Option<Arc<AtomicBool>>,
    queued: bool,
    /// wybrany format paczki (Linux); `None` – zainstalowany albo zapamiętany
    choice: Option<Kind>,
    note: Option<(bool, String)>,
}

pub struct Manager {
    platform: Option<Platform>,
    cards: Vec<Card>,
    icons: Vec<TextureHandle>,
    logo: TextureHandle,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    status: String,
    settings: Settings,
    queue: VecDeque<usize>,
    last_check: Instant,
    /// trwa sprawdzanie zainstalowanych i wydań (po nim – powiadomienia)
    checking: bool,
    me: SelfCard,
    /// otwarte okno „O programie”
    about: bool,
    tray: Tray,
    /// okno schowane w zasobniku (Windows, macOS) albo zamknięte (Linux) – z blokadą dla drugiego startu
    hidden: Option<Option<tray::Hidden>>,
    /// „Zakończ” z zasobnika – zamknięcie okna kończy program mimo ustawienia
    quit: bool,
}

/// Okno programu; stan jest wspólny z pętlą zasobnika w `main`.
pub struct Window(pub Rc<RefCell<Manager>>);

fn texture(ctx: &egui::Context, name: &str, png_bytes: &[u8]) -> TextureHandle {
    let img = crate::decode_png(png_bytes)
        .map(|(w, h, rgba)| egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
        .unwrap_or_else(|| egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]));
    ctx.load_texture(name, img, egui::TextureOptions::LINEAR)
}

fn textures(ctx: &egui::Context) -> (Vec<TextureHandle>, TextureHandle) {
    (
        APPS.iter().map(|a| texture(ctx, a.id, a.icon)).collect(),
        texture(ctx, "logo", include_bytes!("../assets/icons/appmanager.png")),
    )
}

fn kind_from_key(k: &str) -> Option<Kind> {
    [
        Kind::Deb,
        Kind::Rpm,
        Kind::AppImage,
        Kind::InnoSetup,
        Kind::Msi,
        Kind::Nsis,
        Kind::Dmg,
    ]
    .into_iter()
    .find(|x| x.key() == k)
}

impl Manager {
    /// `test` – `--tray-test`: zostaje w zasobniku bez zapisu ustawienia, polecenia wydaje test.
    pub fn new(ctx: &egui::Context, test: bool) -> Self {
        theme::install(ctx);
        let (tx, rx) = channel();
        let (icons, logo) = textures(ctx);
        let mut m = Manager {
            platform: Platform::current(),
            cards: APPS.iter().map(|_| Card::default()).collect(),
            icons,
            logo,
            tx,
            rx,
            status: String::new(),
            settings: Settings::load(),
            queue: VecDeque::new(),
            last_check: Instant::now(),
            checking: false,
            me: SelfCard {
                install: selfupdate::current(),
                latest: None,
                job: None,
                note: None,
            },
            about: false,
            tray: Tray::new(),
            hidden: None,
            quit: false,
        };
        m.tray.attach(ctx);
        if test {
            m.settings.stay_in_tray = true;
            m.tray.self_test();
        }
        m.refresh(ctx);
        m
    }

    /// Nowe okno dla istniejącego stanu (ponowne otwarcie z zasobnika, zapasowy renderer).
    pub fn attach(&mut self, ctx: &egui::Context) {
        theme::install(ctx);
        (self.icons, self.logo) = textures(ctx);
        self.tray.attach(ctx);
        self.hidden = None;
    }

    /// Zakres instalacji z ustawień (domyślnie dla wszystkich).
    fn scope(&self) -> Scope {
        self.settings
            .scope
            .as_deref()
            .and_then(Scope::from_key)
            .unwrap_or(Scope::System)
    }

    fn set_scope(&mut self, s: Scope) {
        self.settings.scope = Some(s.key().to_string());
        if let Err(e) = self.settings.save() {
            self.status = tf("Nie zapisano zakresu instalacji: {e}", &[("e", &e)]);
        }
    }

    fn busy(&self) -> bool {
        self.cards.iter().any(|c| c.job.is_some()) || self.me.job.is_some()
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        let Some(p) = self.platform else {
            self.status = t("Ten system albo procesor nie jest obsługiwany przez paczki pakietu VizRS.");
            return;
        };
        self.last_check = Instant::now();
        self.checking = true;
        self.status = t("Sprawdzam zainstalowane aplikacje i najnowsze wydania…");
        if self.me.job.is_none() {
            self.me.latest = None;
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let _ = tx.send(Msg::SelfLatest(release::latest_tagged(
                    selfupdate::REPO,
                    selfupdate::TAG_PREFIX,
                )));
                ctx.request_repaint();
            });
        }
        for (i, card) in self.cards.iter_mut().enumerate() {
            if card.job.is_some() {
                continue;
            }
            card.latest = None;
            card.detected = false;
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let app = &APPS[i];
                let inst = system::detect(app, &p);
                let _ = tx.send(Msg::Detected(i, inst.clone()));
                ctx.request_repaint();
                let latest = release::latest(app.repo);
                let _ = tx.send(Msg::Latest(i, latest.clone()));
                ctx.request_repaint();
                // AppImage spoza AppManagera (np. Gear Lever, często bez wersji w nazwie) – wersja po sumie pliku
                if let (Some(inst), Ok(rel)) = (&inst, &latest) {
                    if let Some(checked) = system::check_foreign(app, inst, rel) {
                        let _ = tx.send(Msg::Detected(i, Some(checked)));
                        ctx.request_repaint();
                    }
                }
            });
        }
    }

    /// Paczki do wyboru (są w wydaniu) i wybrana: wybór na karcie, format instalacji, zapamiętany, pierwsza z listy.
    fn packages(&self, i: usize) -> (Vec<Pkg>, Option<Picked>) {
        let (Some(p), Some(Ok(rel))) = (self.platform, self.cards[i].latest.as_ref()) else {
            return (Vec::new(), None);
        };
        let app = &APPS[i];
        let v = rel.version.as_str();
        let opts: Vec<Pkg> = app
            .available(&p, self.scope(), v, |n| rel.asset(n).is_some())
            .into_iter()
            .filter_map(|(k, n)| rel.asset(&n).map(|a| (k, n.clone(), a.size)))
            .collect();
        let c = &self.cards[i];
        let want = c
            .choice
            .or(c.installed.as_ref().and_then(|x| x.kind))
            .or_else(|| self.settings.linux_kind.get(app.id).and_then(|k| kind_from_key(k)));
        let picked = pick(&opts, want)
            .map(|(k, n, s)| (*k, n.clone(), Some(*s)))
            // nic z listy w wydaniu – pierwsza paczka dla systemu (komunikat o braku pliku)
            .or_else(|| {
                app.package_in(&p, self.scope(), v, |_| false)
                    .map(|(k, n)| (k, n, None))
            });
        (opts, picked)
    }

    /// Instalacja albo aktualizacja; gdy trwa inna – do kolejki.
    fn install(&mut self, ctx: &egui::Context, i: usize) {
        if self.cards[i].job.is_some() || self.cards[i].queued {
            return;
        }
        if self.busy() {
            self.cards[i].queued = true;
            self.cards[i].note = None;
            self.queue.push_back(i);
            return;
        }
        self.start(ctx, i);
    }

    fn start(&mut self, ctx: &egui::Context, i: usize) {
        let (Some(p), Some(Ok(rel))) = (self.platform, self.cards[i].latest.clone()) else {
            return;
        };
        let Some((kind, name, _)) = self.packages(i).1 else {
            return;
        };
        let scope = self.scope();
        let inst = self.cards[i].installed.clone();
        // AppImage spoza AppManagera (Gear Lever, AppImageLauncher, pobrany ręcznie) albo `.app` przemianowana /
        // poza /Applications – podmiana na miejscu
        let in_place = inst
            .as_ref()
            .filter(|x| x.foreign && x.kind == Some(kind) && matches!(kind, Kind::AppImage | Kind::Dmg))
            .and_then(|x| x.path.clone());
        // pakiet .deb / .rpm pod dawną nazwą – zastąpiony w tej samej instalacji
        let replace = inst
            .as_ref()
            .filter(|x| x.kind == Some(kind) && matches!(kind, Kind::Deb | Kind::Rpm))
            .and_then(|x| x.legacy.clone());
        // instalacja pod dawną nazwą w innym formacie (Windows, macOS) zostaje obok nowej
        let left = inst.and_then(|x| x.legacy).filter(|_| replace.is_none());
        let cancel = Arc::new(AtomicBool::new(false));
        let card = &mut self.cards[i];
        card.queued = false;
        card.note = None;
        card.cancel = Some(cancel.clone());
        card.job = Some((-1.0, t("Przygotowanie…"), false));
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let app = &APPS[i];
            let step = |f: f32, s: String| {
                let _ = tx.send(Msg::Progress(i, f, s, false));
                ctx.request_repaint();
            };
            let res = (|| -> Result<String, String> {
                let asset = rel
                    .asset(&name)
                    .ok_or_else(|| tf("w wydaniu nie ma pliku {name}", &[("name", &name)]))?;
                // działającej aplikacji nie podmieniamy – czekamy, aż operator ją zamknie
                while system::running(app, &p) {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(t("aktualizacja anulowana"));
                    }
                    let _ = tx.send(Msg::Progress(
                        i,
                        -1.0,
                        tf(
                            "{app} działa – zaktualizuję zaraz po jej zamknięciu…",
                            &[("app", app.name)],
                        ),
                        true,
                    ));
                    ctx.request_repaint();
                    std::thread::sleep(WAIT_POLL);
                }
                step(-1.0, t("Pobieram sumy kontrolne…"));
                let sums = release::sums(&rel)?;
                let want = release::sum_for(&sums, &name)
                    .ok_or_else(|| tf("{name} nie ma sumy w SHA256SUMS.txt", &[("name", &name)]))?
                    .to_string();
                let work = system::cache_dir().join(app.id);
                let _ = std::fs::remove_dir_all(&work);
                std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
                let file = work.join(&name);
                let mb = |b: u64| b as f64 / 1_048_576.0;
                release::download(asset, &want, &file, &|got, all| {
                    step(
                        got as f32 / all as f32,
                        tf(
                            "Pobieram {name} – {got} z {all} MB",
                            &[
                                ("name", &name),
                                ("got", &format!("{:.1}", mb(got))),
                                ("all", &format!("{:.1}", mb(all))),
                            ],
                        ),
                    );
                })?;
                if let Some(dst) = &in_place {
                    step(-1.0, tf("Podmieniam {path}…", &[("path", &dst.display().to_string())]));
                    let r = system::replace_in_place(app, kind, dst, &file, &work);
                    let _ = std::fs::remove_dir_all(&work);
                    r?;
                    let _ = tx.send(Msg::Detected(
                        i,
                        system::detect(app, &p).map(|mut x| {
                            // ten plik ma teraz sumę najnowszego wydania
                            if x.path.as_ref() == Some(dst) {
                                x.version = Some(rel.version.clone());
                                x.outdated = false;
                            }
                            x
                        }),
                    ));
                    return Ok(tf(
                        "Zaktualizowano {app} {v} na miejscu",
                        &[("app", app.name), ("v", rel.version.as_str())],
                    ));
                }
                step(
                    -1.0,
                    tf(
                        if scope == Scope::System {
                            "Instaluję ({kind}, {scope}) – system może zapytać o hasło administratora…"
                        } else {
                            "Instaluję ({kind}, {scope})…"
                        },
                        &[("kind", &kind.label()), ("scope", &scope.label())],
                    ),
                );
                let r = system::install(app, &p, kind, scope, &file, &rel.version, &work, replace.as_deref());
                let _ = std::fs::remove_dir_all(&work);
                r?;
                let _ = tx.send(Msg::Detected(i, system::detect(app, &p)));
                Ok(match &left {
                    Some(old) => tf(
                        "Zainstalowano {app} {v} – dawna instalacja ({old}) zostaje, usuń ją",
                        &[("app", app.name), ("v", rel.version.as_str()), ("old", old)],
                    ),
                    None => tf(
                        "Zainstalowano {app} {v}",
                        &[("app", app.name), ("v", rel.version.as_str())],
                    ),
                })
            })();
            let _ = tx.send(Msg::Done(i, res));
            ctx.request_repaint();
        });
    }

    /// Samoaktualizacja: pobranie paczki w formacie instalacji AppManagera, suma SHA-256, instalacja bez okien
    /// instalatora; po niej – ponowne uruchomienie (`Msg::SelfDone`).
    fn start_self(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let (Some(p), Some(inst), Some(rel)) = (self.platform, self.me.install.clone(), self.me.available().cloned())
        else {
            return;
        };
        self.me.note = None;
        self.me.job = Some((-1.0, t("Przygotowanie…")));
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let step = |f: f32, s: String| {
                let _ = tx.send(Msg::SelfProgress(f, s));
                ctx.request_repaint();
            };
            let name = inst.asset(rel.version.as_str());
            let work = system::cache_dir().join("appmanager");
            let res = (|| -> Result<(), String> {
                let asset = rel
                    .asset(&name)
                    .ok_or_else(|| tf("w wydaniu nie ma pliku {name}", &[("name", &name)]))?;
                step(-1.0, t("Pobieram sumy kontrolne…"));
                let sums = release::sums(&rel)?;
                let want = release::sum_for(&sums, &name)
                    .ok_or_else(|| tf("{name} nie ma sumy w SHA256SUMS.txt", &[("name", &name)]))?
                    .to_string();
                let _ = std::fs::remove_dir_all(&work);
                std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
                let file = work.join(&name);
                release::download(asset, &want, &file, &|got, all| {
                    step(
                        got as f32 / all as f32,
                        tf(
                            "Pobieram {name} – {got} z {all} MB",
                            &[
                                ("name", &name),
                                ("got", &format!("{:.1}", mb(got))),
                                ("all", &format!("{:.1}", mb(all))),
                            ],
                        ),
                    );
                })?;
                step(
                    -1.0,
                    if inst.needs_admin() {
                        t("Instaluję nową wersję AppManagera – system może zapytać o hasło administratora…")
                    } else {
                        t("Instaluję nową wersję AppManagera…")
                    },
                );
                selfupdate::apply(&inst, &p, &file, &work)
            })();
            // Windows: paczkę zabiera ukryty pomocnik po zamknięciu AppManagera i sam sprząta
            if res.is_err() || !matches!(inst, Install::WinSetup { .. } | Install::WinZip(_)) {
                let _ = std::fs::remove_dir_all(&work);
            }
            let _ = tx.send(Msg::SelfDone(res));
            ctx.request_repaint();
        });
    }

    fn update_all(&mut self, ctx: &egui::Context) {
        for i in 0..self.cards.len() {
            if update_available(&self.cards[i]) && self.packages(i).1.is_some_and(|(_, _, s)| s.is_some()) {
                self.install(ctx, i);
            }
        }
    }

    fn open(&mut self, i: usize) {
        let (Some(p), Some(inst)) = (self.platform, self.cards[i].installed.clone()) else {
            return;
        };
        let app = &APPS[i];
        self.cards[i].note = Some(match system::launch(app, &p, &inst) {
            Ok(()) => (true, tf("Uruchomiono {app}", &[("app", app.name)])),
            Err(e) => (false, e),
        });
    }

    fn choose(&mut self, i: usize, k: Kind) {
        self.cards[i].choice = Some(k);
        self.settings
            .linux_kind
            .insert(APPS[i].id.to_string(), k.key().to_string());
        if let Err(e) = self.settings.save() {
            self.status = tf("Nie zapisano wyboru paczki: {e}", &[("e", &e)]);
        }
    }

    fn pump(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Detected(i, inst) => {
                    self.cards[i].installed = inst;
                    self.cards[i].detected = true;
                }
                Msg::Latest(i, r) => self.cards[i].latest = Some(r),
                Msg::Progress(i, f, s, wait) => self.cards[i].job = Some((f, s, wait)),
                Msg::SelfLatest(r) => self.me.latest = Some(r),
                Msg::SelfProgress(f, s) => self.me.job = Some((f, s)),
                Msg::SelfDone(r) => {
                    // nowa wersja ma otworzyć okno, a nie oddać je temu programowi
                    if let Some(h) = &mut self.hidden {
                        *h = None;
                    }
                    let r = r.and_then(|()| match &self.me.install {
                        // kończy proces, gdy nowa wersja wystartowała
                        Some(inst) => selfupdate::restart(inst),
                        None => Ok(()),
                    });
                    self.me.job = None;
                    if let Err(e) = r {
                        self.status = format!("VizRS AppManager: {e}");
                        self.me.note = Some((false, e));
                    }
                    if let Some(next) = self.queue.pop_front() {
                        self.start(ctx, next);
                    }
                }
                Msg::Done(i, r) => {
                    let c = &mut self.cards[i];
                    c.job = None;
                    c.cancel = None;
                    self.status = match &r {
                        Ok(s) => s.clone(),
                        Err(e) => format!("{}: {e}", APPS[i].name),
                    };
                    c.note = Some(match r {
                        Ok(s) => (true, s),
                        Err(e) => (false, e),
                    });
                    if let Some(next) = self.queue.pop_front() {
                        self.start(ctx, next);
                    }
                }
            }
        }
        if self.checking && self.me.latest.is_some() && self.cards.iter().all(|c| c.detected && c.latest.is_some()) {
            self.checking = false;
            let upd =
                self.cards.iter().filter(|c| update_available(c)).count() + usize::from(self.me.available().is_some());
            self.status = match upd {
                0 => t("Brak aktualizacji."),
                1 => t("Jest 1 aktualizacja."),
                n => tf("Dostępne aktualizacje: {n}.", &[("n", &n.to_string())]),
            };
            self.notify_new(ctx);
        }
    }

    /// Wybór języka (jak lista `data-lang-select` stron pakietu): „🌐 Auto · <wykryty>” i języki w nich samych.
    /// Zapis we wspólnym pliku `lang` katalogu konfiguracji pakietu – okna Trio, Artist i panelu uruchomione później
    /// mówią tym samym językiem (STYKI.md §9).
    fn lang_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let item = |c: &str| {
            if c == "auto" {
                format!("🌐 Auto · {}", lang::name(lang::detected()))
            } else {
                lang::name(c).to_string()
            }
        };
        let cur = if lang::is_auto() { "auto" } else { lang::code() };
        let mut pick = None;
        egui::ComboBox::from_id_salt("jezyk")
            .selected_text(RichText::new(item(cur)).size(13.0))
            .show_ui(ui, |ui| {
                for c in std::iter::once("auto").chain(lang::langs()) {
                    if ui.selectable_label(c == cur, item(c)).clicked() && c != cur {
                        pick = Some(c);
                    }
                }
            })
            .response
            .on_hover_text("Język · Language");
        let Some(c) = pick else { return };
        if let Err(e) = lang::choose(c) {
            self.status = tf("Nie zapisano wyboru języka: {e}", &[("e", &e)]);
            return;
        }
        // teksty z wątków (stan instalacji, błędy) – w nowym języku po ponownym sprawdzeniu
        for card in &mut self.cards {
            card.note = None;
        }
        if !self.checking && !self.busy() {
            self.refresh(ctx);
        } else {
            self.status.clear();
        }
    }

    /// Powiadomienie o nowych wersjach – raz na wersję (zapamiętane w ustawieniach).
    fn notify_new(&mut self, ctx: &egui::Context) {
        let mut fresh = Vec::new();
        for (i, c) in self.cards.iter().enumerate() {
            if !update_available(c) {
                continue;
            }
            let Some(Ok(rel)) = &c.latest else { continue };
            let v = rel.version.as_str().to_string();
            if self.settings.notified.get(APPS[i].id) != Some(&v) {
                fresh.push(format!("{} {v}", APPS[i].name));
                self.settings.notified.insert(APPS[i].id.to_string(), v);
            }
        }
        if let Some(rel) = self.me.available() {
            let v = rel.version.as_str().to_string();
            if self.settings.notified.get("vizrs-appmanager") != Some(&v) {
                fresh.push(format!("VizRS AppManager {v}"));
                self.settings.notified.insert("vizrs-appmanager".into(), v);
            }
        }
        if fresh.is_empty() {
            return;
        }
        system::notify(
            &t("VizRS AppManager – aktualizacje"),
            &tf("Nowe wersje: {list}", &[("list", &fresh.join(", "))]),
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
            egui::UserAttentionType::Informational,
        ));
        let _ = self.settings.save();
    }
}

impl Manager {
    /// Pasek samoaktualizacji pod paskiem górnym: nowa wersja AppManagera, postęp albo błąd.
    fn self_ui(&mut self, root: &mut egui::Ui, ctx: &egui::Context) {
        let new = self.me.available().map(|r| (r.version.as_str().to_string(), r.clone()));
        if new.is_none() && self.me.job.is_none() && self.me.note.is_none() {
            return;
        }
        let mut go = false;
        egui::Panel::top("selfupdate")
            .frame(
                Frame::new()
                    .fill(theme::INFO_BG)
                    .inner_margin(Margin::symmetric(16, 8))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(root, |ui| {
                if let Some((f, label)) = &self.me.job {
                    let bar = if *f >= 0.0 {
                        egui::ProgressBar::new(*f)
                    } else {
                        egui::ProgressBar::new(0.0).animate(true)
                    };
                    ui.add(bar.fill(theme::ACC).desired_height(6.0).corner_radius(CornerRadius::same(3)));
                    ui.label(RichText::new(label).size(12.0).color(theme::TEXT2));
                    return;
                }
                ui.horizontal(|ui| {
                    if let Some((v, rel)) = &new {
                        ui.label(
                            RichText::new(tf(
                                "Nowa wersja VizRS AppManager {new} (masz {cur})",
                                &[("new", v), ("cur", env!("CARGO_PKG_VERSION"))],
                            ))
                            .size(13.0)
                            .color(theme::TEXT),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| match &self.me.install {
                            Some(inst) => {
                                let name = inst.asset(v);
                                let ok = rel.asset(&name).is_some();
                                let tip = if !ok {
                                    tf("w wydaniu nie ma pliku {name}", &[("name", &name)])
                                } else if inst.needs_admin() {
                                    t("Pobranie, sprawdzenie sumą SHA-256 i instalacja w tle (system może zapytać o hasło administratora), potem ponowne uruchomienie")
                                } else {
                                    t("Pobranie, sprawdzenie sumą SHA-256 i instalacja w tle, potem ponowne uruchomienie")
                                };
                                if ui
                                    .add_enabled(ok && !self.busy(), button_acc(&t("Aktualizuj i uruchom ponownie")))
                                    .on_hover_text(tip)
                                    .clicked()
                                {
                                    go = true;
                                }
                            }
                            None => {
                                ui.label(
                                    RichText::new(t("zbudowany ze źródeł – zaktualizuj ręcznie"))
                                        .size(12.0)
                                        .color(theme::DIM),
                                );
                            }
                        });
                    } else if let Some((_, e)) = &self.me.note {
                        ui.label(RichText::new(format!("VizRS AppManager: {e}")).size(12.0).color(theme::ACC_HI));
                    }
                });
                if let (Some(_), Some((false, e))) = (&new, &self.me.note) {
                    ui.label(RichText::new(e).size(12.0).color(theme::ACC_HI));
                }
            });
        if go {
            self.start_self(ctx);
        }
    }
}

impl Manager {
    /// Okno „O programie” – ta sama treść co w pozostałych aplikacjach pakietu (ZASADY.md Z14): nazwa i wersja, rola,
    /// katalog danych, © VizRS, licencja MIT ze składnikami zewnętrznymi, odnośnik do wydań. Zamyka: OK, Esc, klik obok.
    fn about_ui(&mut self, ctx: &egui::Context) {
        let v = env!("CARGO_PKG_VERSION");
        let data = crate::settings::dir().map_or_else(
            || t("brak katalogu konfiguracji użytkownika"),
            |d| d.display().to_string(),
        );
        let platform = self
            .platform
            .map(|p| p.label())
            .unwrap_or_else(|| t("system nieobsługiwany"));
        let modal = egui::Modal::new(egui::Id::unique("o-programie"))
            .frame(
                Frame::new()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::LINE_STRONG))
                    .corner_radius(CornerRadius::same(theme::R))
                    .inner_margin(Margin::same(22)),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                let mut ok = false;
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new(&self.logo).fit_to_exact_size(Vec2::splat(64.0)));
                    ui.add_space(6.0);
                    ui.label(RichText::new("VizRS AppManager").font(bold(18.0)).color(theme::TEXT));
                    ui.label(
                        RichText::new(tf("Wersja {v}", &[("v", v)]))
                            .size(13.0)
                            .color(theme::TEXT2),
                    );
                    ui.add_space(10.0);
                    for line in [
                        t("Instalacja, aktualizacje i uruchamianie aplikacji pakietu VizRS"),
                        tf(
                            "vizrs-appmanager {v}, egui · {platform}",
                            &[("v", v), ("platform", &platform)],
                        ),
                        tf("Dane: {d}", &[("d", &data)]),
                    ] {
                        ui.label(RichText::new(line).size(12.5).color(theme::TEXT2));
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(t("© VizRS · licencja MIT, składniki zewnętrzne: THIRD-PARTY.md"))
                            .size(12.0)
                            .color(theme::DIM),
                    );
                    ui.horizontal(|ui| {
                        // wyśrodkowanie dwóch odnośników w wierszu
                        ui.add_space((ui.available_width() - 260.0).max(0.0) / 2.0);
                        let repo = selfupdate::REPO;
                        if ui.link(t("Wydania na GitHubie")).clicked() {
                            system::open_url(&format!("https://github.com/{repo}/releases"));
                        }
                        ui.label(RichText::new("·").color(theme::DIM));
                        if ui.link("THIRD-PARTY.md").clicked() {
                            system::open_url(&format!(
                                "https://github.com/{repo}/blob/main/appmanager/THIRD-PARTY.md"
                            ));
                        }
                    });
                    ui.add_space(14.0);
                    ok = ui.add(button_acc("OK").min_size(Vec2::new(90.0, 32.0))).clicked();
                });
                ok
            });
        if modal.inner || modal.should_close() {
            self.about = false;
        }
    }
}

/// Wybór paczki: chciany format, jeśli jest w wydaniu, inaczej pierwsza z listy (paczka systemowa przed AppImage).
fn pick(opts: &[Pkg], want: Option<Kind>) -> Option<&Pkg> {
    want.and_then(|w| opts.iter().find(|(k, _, _)| *k == w))
        .or(opts.first())
}

fn update_available(c: &Card) -> bool {
    match (&c.installed, &c.latest) {
        (
            Some(Installed {
                version: Some(have), ..
            }),
            Some(Ok(rel)),
        ) => rel.version > *have,
        // AppImage spoza AppManagera bez wersji w nazwie, z inną sumą niż najnowsze wydanie
        (Some(Installed { outdated: true, .. }), Some(Ok(_))) => true,
        _ => false,
    }
}

fn mb(b: u64) -> f64 {
    b as f64 / 1_048_576.0
}

impl eframe::App for Window {
    /// Też przy schowanym oknie (Windows, macOS) – wtedy bez rysowania.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut m = self.0.borrow_mut();
        // zamknięcie okna przed poleceniami z zasobnika: `close_requested` schowanego okna jest nieaktualne
        if m.hidden.is_none() && ctx.input(|i| i.viewport().close_requested()) {
            m.closing(ctx);
        }
        m.tick(ctx);
        while let Some(c) = m.tray.next() {
            m.command(ctx, c);
        }
        if m.hidden
            .as_ref()
            .is_some_and(|h| h.as_ref().is_some_and(tray::Hidden::asked))
        {
            m.command(ctx, Cmd::Show);
        }
        // okno budzi się co minutę (sprawdzanie co 6 h) – bez zdarzeń egui nie rysuje; schowane – co sekundę
        // (prośba drugiego startu), z trwającą instalacją – często (wątki mogą budzić poprzednie okno)
        ctx.request_repaint_after(if m.busy() {
            Duration::from_millis(250)
        } else if m.hidden.is_some() {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(60)
        });
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.borrow_mut().draw(root);
    }
}

/// Co dalej po wyjściu z pętli zasobnika bez okna (Linux).
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Show,
    Quit,
}

impl Manager {
    /// Wspólne dla okna i zasobnika: wyniki wątków, sprawdzanie co 6 godzin, menu zasobnika.
    fn tick(&mut self, ctx: &egui::Context) {
        self.pump(ctx);
        if !self.checking && !self.busy() && self.last_check.elapsed() >= CHECK_EVERY {
            self.refresh(ctx);
        }
        let items = self.tray_items();
        self.tray.sync(items);
    }

    fn updates(&self) -> usize {
        self.cards
            .iter()
            .filter(|c| update_available(c) && c.job.is_none() && !c.queued)
            .count()
    }

    fn tray_items(&self) -> Vec<Item> {
        let mut v = vec![Item::Button(Cmd::Show, t("Pokaż okno"), true), Item::Line];
        for (i, c) in self.cards.iter().enumerate() {
            let app = [("app", APPS[i].name)];
            v.push(if c.installed.is_some() {
                Item::Button(Cmd::Open(i), tf("Otwórz {app}", &app), true)
            } else {
                Item::Button(Cmd::Open(i), tf("{app} – niezainstalowany", &app), false)
            });
        }
        v.push(Item::Line);
        let n = self.updates();
        v.push(if n > 0 {
            Item::Button(
                Cmd::UpdateAll,
                tf("Aktualizuj wszystko · {n}", &[("n", &n.to_string())]),
                true,
            )
        } else {
            Item::Button(Cmd::UpdateAll, t("Brak aktualizacji"), false)
        });
        v.push(Item::Check(
            Cmd::Stay,
            t("Po zamknięciu okna zostań w zasobniku"),
            self.settings.stay_in_tray,
        ));
        v.push(Item::Line);
        v.push(Item::Button(Cmd::Quit, t("Zakończ"), true));
        v
    }

    /// Zamykanie okna: z ustawieniem i widoczną ikoną program zostaje w zasobniku.
    fn closing(&mut self, ctx: &egui::Context) {
        if self.quit || !self.settings.stay_in_tray || !self.tray.visible() {
            return;
        }
        self.hidden = Some(tray::Hidden::hold());
        eprintln!("vizrs-appmanager: zasobnik – okno schowane");
        if !cfg!(target_os = "linux") {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    fn command(&mut self, ctx: &egui::Context, c: Cmd) {
        match c {
            Cmd::Show => {
                if self.hidden.take().is_some() {
                    eprintln!("vizrs-appmanager: zasobnik – okno pokazane");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            Cmd::Open(i) if i < self.cards.len() => {
                self.open(i);
                // wynik jest na karcie – błąd przy schowanym oknie musi być widać
                if let (true, Some((false, e))) = (self.hidden.is_some(), &self.cards[i].note) {
                    system::notify(APPS[i].name, e);
                }
            }
            Cmd::Open(_) => {}
            Cmd::UpdateAll => self.update_all(ctx),
            Cmd::Stay => {
                self.settings.stay_in_tray = !self.settings.stay_in_tray;
                if let Err(e) = self.settings.save() {
                    self.status = tf("Nie zapisano ustawienia zasobnika: {e}", &[("e", &e)]);
                }
            }
            Cmd::Quit => {
                self.quit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Cmd::CloseWindow => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// Okno zamknięte, a program ma zostać w zasobniku (Linux).
    pub fn wants_tray(&self) -> bool {
        self.hidden.is_some() && !self.quit
    }

    /// Program bez okna (Linux): sprawdzanie wydań, instalacje i menu, do „Pokaż okno” albo „Zakończ”.
    pub fn in_tray(&mut self) -> Next {
        // tylko do wywołań wspólnych z oknem – nic nie rysuje
        let ctx = egui::Context::default();
        loop {
            self.tick(&ctx);
            let c = self
                .tray
                .wait(Duration::from_millis(if self.busy() { 250 } else { 1000 }));
            let asked = matches!(&self.hidden, Some(Some(h)) if h.asked());
            match c {
                Some(Cmd::Show) => {}
                Some(Cmd::Quit) => return Next::Quit,
                Some(c) => {
                    self.command(&ctx, c);
                    if !asked {
                        continue;
                    }
                }
                None if asked => {}
                None => continue,
            }
            self.hidden = None;
            eprintln!("vizrs-appmanager: zasobnik – okno pokazane");
            return Next::Show;
        }
    }

    fn draw(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.about = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) && !self.checking {
            self.refresh(ctx);
        }
        let updates = self.updates();

        egui::Panel::top("bar")
            .frame(theme::topbar())
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    theme::brand(ui, &self.logo, "AppManager");
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.lang_ui(ui, ctx);
                        if ui
                            .add(button(&t("O programie")))
                            .on_hover_text(t("Wersja, katalog ustawień, licencja i wydania (F1)"))
                            .clicked()
                        {
                            self.about = true;
                        }
                        if ui
                            .add_enabled(!self.checking, button(&t("Odśwież")))
                            .on_hover_text(t("Sprawdź ponownie wersje (F5); samo co 6 godzin"))
                            .clicked()
                        {
                            self.refresh(ctx);
                        }
                        if updates > 0
                            && ui
                                .add(button_acc(&tf("Aktualizuj wszystko · {n}", &[("n", &updates.to_string())])))
                                .on_hover_text(t("Po kolei; działające aplikacje – zaraz po ich zamknięciu"))
                                .clicked()
                        {
                            self.update_all(ctx);
                        }
                        let cur = self.scope();
                        let mut pick = None;
                        ui.add_enabled_ui(!self.busy(), |ui| {
                            egui::ComboBox::from_id_salt("zakres")
                                .selected_text(RichText::new(tf("Instaluj {scope}", &[("scope", &cur.label())])).size(13.0))
                                .show_ui(ui, |ui| {
                                    for s in [Scope::System, Scope::User] {
                                        if ui.selectable_label(s == cur, s.label()).clicked() && s != cur {
                                            pick = Some(s);
                                        }
                                    }
                                })
                                .response
                                .on_hover_text(t(
                                    "Dla wszystkich – systemowo (hasło administratora / UAC); tylko dla mnie – w katalogu domowym, bez uprawnień administratora",
                                ));
                        });
                        if let Some(s) = pick {
                            self.set_scope(s);
                        }
                        let label = self
                            .platform
                            .map(|p| p.label())
                            .unwrap_or_else(|| t("system nieobsługiwany"));
                        pill(ui, &label, Tone::Info);
                    });
                });
            });

        self.self_ui(root, ctx);

        egui::Panel::bottom("status")
            .frame(theme::statusbar())
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        theme::kbd(ui, "F5");
                        ui.label(theme::status_text(t("Odśwież")));
                    });
                    ui.label(theme::status_text(&self.status).color(theme::TEXT2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(theme::status_text(format!("v{}", env!("CARGO_PKG_VERSION"))));
                        let mins = (CHECK_EVERY.saturating_sub(self.last_check.elapsed()).as_secs() / 60) as u32;
                        if !self.checking {
                            ui.label(theme::status_text(tf(
                                "następne sprawdzenie za {h} h {m} min",
                                &[("h", &(mins / 60).to_string()), ("m", &(mins % 60).to_string())],
                            )));
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG).inner_margin(Margin::same(18)))
            .show(root, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // nagłówek sekcji z kreską do podpisu po prawej
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(t("paczki z wydań GitHub · sprawdzane sumą SHA-256"))
                                    .size(12.0)
                                    .color(theme::DIM),
                            );
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                sec(ui, &t("Aplikacje pakietu"))
                            });
                        });
                    });
                    ui.add_space(6.0);
                    let gap = 14.0;
                    let avail = ui.available_width();
                    let cols = ((avail + gap) / (330.0 + gap)).floor().clamp(1.0, 3.0) as usize;
                    let w = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
                    let mut actions = Vec::new();
                    for row in (0..APPS.len()).collect::<Vec<_>>().chunks(cols) {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &i in row {
                                ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
                                    if let Some(a) = self.card_ui(ui, i, w) {
                                        actions.push((i, a));
                                    }
                                });
                            }
                        });
                        ui.add_space(gap);
                    }
                    for (i, a) in actions {
                        match a {
                            Action::Install => self.install(ctx, i),
                            Action::Open => self.open(i),
                            Action::Releases => system::open_url(&APPS[i].releases_url()),
                            Action::Docs => system::open_url(&APPS[i].docs_url()),
                            Action::Choose(k) => self.choose(i, k),
                            Action::Cancel => {
                                if let Some(c) = &self.cards[i].cancel {
                                    c.store(true, Ordering::Relaxed);
                                }
                            }
                            Action::Unqueue => {
                                self.queue.retain(|&x| x != i);
                                self.cards[i].queued = false;
                            }
                        }
                    }
                });
            });

        if self.about {
            self.about_ui(ctx);
        }
    }
}

enum Action {
    Install,
    Open,
    Releases,
    Docs,
    Choose(Kind),
    Cancel,
    Unqueue,
}

impl Manager {
    fn card_ui(&self, ui: &mut egui::Ui, i: usize, w: f32) -> Option<Action> {
        let app: &App = &APPS[i];
        let c = &self.cards[i];
        let (opts, pkg) = self.packages(i);
        let linux = self.platform.is_some_and(|p| p.os == Os::Linux);
        let mut act = None;
        theme::panel(c.job.is_some())
            .show(ui, |ui| {
                ui.set_width(w - 34.0);
                ui.horizontal_top(|ui| {
                    let icon = ui.add(egui::Image::new(&self.icons[i]).fit_to_exact_size(Vec2::splat(52.0)));
                    // litera aplikacji na ikonie (trzy aplikacje mają dziś ten sam obrazek VizRS)
                    let badge =
                        egui::Rect::from_min_size(icon.rect.right_bottom() - Vec2::new(18.0, 18.0), Vec2::splat(20.0));
                    let painter = ui.painter();
                    painter.rect(
                        badge,
                        CornerRadius::same(5),
                        theme::ACC,
                        Stroke::new(2.0, theme::PANEL),
                        egui::StrokeKind::Outside,
                    );
                    painter.text(
                        badge.center(),
                        egui::Align2::CENTER_CENTER,
                        app.badge,
                        semibold(12.0),
                        theme::ACC_INK,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(app.name).font(semibold(16.0)));
                        let latest_v = c
                            .latest
                            .as_ref()
                            .and_then(|r| r.as_ref().ok())
                            .map(|r| r.version.clone());
                        match (&c.installed, c.detected) {
                            (_, false) => pill(ui, &t("sprawdzam instalację…"), Tone::Neutral),
                            (None, true) => pill(ui, &t("brak instalacji"), Tone::Neutral),
                            (Some(inst), true) => {
                                let have = inst
                                    .version
                                    .as_ref()
                                    .map(|v| v.as_str().to_string())
                                    .unwrap_or_else(|| "?".into());
                                if latest_v.as_ref().zip(inst.version.as_ref()).is_some_and(|(l, h)| l > h) {
                                    pill(
                                        ui,
                                        &tf(
                                            "aktualizacja · {have} » {new}",
                                            &[
                                                ("have", &have),
                                                ("new", latest_v.as_ref().map(|v| v.as_str()).unwrap_or("")),
                                            ],
                                        ),
                                        Tone::Warn,
                                    );
                                } else {
                                    pill(ui, &tf("zainstalowana · {have}", &[("have", &have)]), Tone::Ok);
                                }
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(app.about()).color(theme::TEXT2).size(13.0));
                // strony GitHuba w przeglądarce systemowej: dokumentacja w języku interfejsu, wydania
                ui.horizontal(|ui| {
                    for (text, url, a) in [
                        (t("dokumentacja ↗"), app.docs_url(), Action::Docs),
                        (t("wydania ↗"), app.releases_url(), Action::Releases),
                    ] {
                        let r = ui.add(
                            egui::Label::new(RichText::new(text).size(12.0).color(theme::BLUE_T)).sense(Sense::click()),
                        );
                        if r.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if r.on_hover_text(url).clicked() {
                            act = Some(a);
                        }
                    }
                });
                ui.add_space(4.0);

                let key = |ui: &mut egui::Ui, k: &str| {
                    ui.allocate_ui_with_layout(Vec2::new(78.0, 16.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_width(78.0);
                        ui.label(RichText::new(k).size(12.0).color(theme::DIM));
                    });
                };
                // `wrap` – wartość zawijana (uwagi), inaczej skracana do szerokości karty z pełnym tekstem w dymku
                let row = |ui: &mut egui::Ui, k: &str, wrap: bool, v: String, col: Color32| {
                    ui.horizontal(|ui| {
                        key(ui, k);
                        let label = egui::Label::new(RichText::new(&v).size(12.0).color(col));
                        if wrap {
                            ui.add(label.wrap());
                        } else {
                            ui.add(label.truncate()).on_hover_text(v);
                        }
                    });
                };
                match &c.latest {
                    None => row(ui, &t("Najnowsza"), false, t("sprawdzam wydanie…"), theme::DIM),
                    Some(Err(e)) => row(ui, &t("Najnowsza"), false, tf("błąd: {e}", &[("e", e)]), theme::RED_T),
                    Some(Ok(rel)) => row(ui, &t("Najnowsza"), false,
                        format!("{}  ·  {}", rel.version.as_str(), rel.date),
                        theme::TEXT,
                    ),
                }
                // Linux z wyborem: `.deb` / `.rpm` albo AppImage
                if linux && opts.len() > 1 && c.job.is_none() {
                    ui.horizontal(|ui| {
                        key(ui, &t("Paczka"));
                        let cur = pkg.as_ref().map(|(k, _, _)| *k);
                        let text = |k: Kind, s: u64| format!("{}  ·  {:.1} MB", k.label(), mb(s));
                        let shown = opts
                            .iter()
                            .find(|(k, _, _)| Some(*k) == cur)
                            .map(|(k, _, s)| text(*k, *s))
                            .unwrap_or_default();
                        egui::ComboBox::from_id_salt(("paczka", i))
                            .selected_text(RichText::new(shown).size(12.0))
                            .show_ui(ui, |ui| {
                                for (k, _, s) in &opts {
                                    if ui.selectable_label(Some(*k) == cur, text(*k, *s)).clicked() && Some(*k) != cur {
                                        act = Some(Action::Choose(*k));
                                    }
                                }
                            })
                            .response
                            .on_hover_text(t("Format instalacji; wybór jest zapamiętany"));
                    });
                } else {
                    match (&pkg, &c.latest) {
                        (Some((kind, _, Some(size))), _) => row(ui, &t("Paczka"), false,
                            format!("{}  ·  {:.1} MB", kind.label(), mb(*size)),
                            theme::TEXT2,
                        ),
                        (Some((kind, name, None)), _) => row(ui, &t("Paczka"), false,
                            tf("{kind} – brak {name} w wydaniu", &[("kind", &kind.label()), ("name", name)]),
                            theme::RED_T,
                        ),
                        (None, Some(Ok(_))) => row(ui, &t("Paczka"), false,
                            if self.scope() == Scope::User {
                                t("brak paczki „tylko dla mnie” – przełącz na „dla wszystkich”")
                            } else {
                                t("brak paczki dla tego systemu")
                            },
                            theme::DIM,
                        ),
                        _ => {}
                    }
                }
                if let Some(inst) = &c.installed {
                    row(ui, &t("Instalacja"), false, inst.how.clone(), theme::TEXT2);
                    let scope = self.scope();
                    if inst.foreign {
                        row(ui, &t("Aktualizacja"), true,
                            if inst.kind == Some(Kind::Dmg) {
                                t("na miejscu – ta sama ścieżka .app")
                            } else {
                                t("na miejscu – ten sam plik, którego używa menu (np. Gear Lever)")
                            },
                            theme::TEXT2,
                        );
                    } else if let Some(old) = &inst.legacy {
                        let same = pkg.as_ref().is_some_and(|(k, _, _)| Some(*k) == inst.kind)
                            && matches!(inst.kind, Some(Kind::Deb | Kind::Rpm));
                        row(ui, &t("Aktualizacja"), true,
                            if same {
                                tf("zastąpi pakiet {old} w tej samej instalacji", &[("old", old)])
                            } else {
                                tf("dawna nazwa ({old}) – nowa wersja stanie obok, starą usuń", &[("old", old)])
                            },
                            theme::ACC_HI,
                        );
                    } else if inst.user != (scope == Scope::User) {
                        row(ui, &t("Uwaga"), true,
                            if inst.user {
                                tf("zainstalowana dla mnie – „{scope}” doda drugą kopię", &[("scope", &scope.label())])
                            } else {
                                tf(
                                    "zainstalowana dla wszystkich – „{scope}” doda drugą kopię",
                                    &[("scope", &scope.label())],
                                )
                            },
                            theme::ACC_HI,
                        );
                    }
                    // za stara druga aplikacja pakietu na tym komputerze (E4)
                    if let Some(have) = &inst.version {
                        let version = |id: &str| {
                            let j = APPS.iter().position(|a| a.id == id)?;
                            self.cards[j].installed.as_ref()?.version.clone()
                        };
                        for old in compat::too_old(app.id, have, version) {
                            let name = APPS.iter().find(|a| a.id == old.needs).map_or(old.needs, |a| a.name);
                            row(ui, &t("Zgodność"), true,
                                tf(
                                    "zaktualizuj {app} do {min} lub nowszej: {why}",
                                    &[("app", name), ("min", old.min), ("why", &old.why.join("; "))],
                                ),
                                theme::ACC_HI,
                            );
                        }
                    }
                    // inny format niż zainstalowany – druga kopia obok (starą trzeba usunąć)
                    if let (Some(have), Some((want, _, _))) = (inst.kind, &pkg) {
                        if have != *want {
                            row(ui, &t("Uwaga"), true,
                                tf(
                                    "{want} zainstaluje drugą kopię obok {have} – starą usuń",
                                    &[("want", &want.label()), ("have", &have.label())],
                                ),
                                theme::ACC_HI,
                            );
                        }
                    }
                }

                ui.add_space(6.0);
                if let Some((f, label, waiting)) = &c.job {
                    let bar = if *f >= 0.0 {
                        egui::ProgressBar::new(*f)
                    } else {
                        egui::ProgressBar::new(0.0).animate(true)
                    };
                    ui.add(
                        bar.fill(theme::ACC)
                            .desired_height(6.0)
                            .corner_radius(CornerRadius::same(3)),
                    );
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).size(12.0).color(theme::TEXT2));
                        if *waiting {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(button(&t("Anuluj"))).clicked() {
                                    act = Some(Action::Cancel);
                                }
                            });
                        }
                    });
                } else if c.queued {
                    ui.horizontal(|ui| {
                        pill(ui, &t("w kolejce – po bieżącej instalacji"), Tone::Info);
                        if ui.add(button(&t("Usuń z kolejki"))).clicked() {
                            act = Some(Action::Unqueue);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        let installable = pkg.as_ref().is_some_and(|(_, _, s)| s.is_some());
                        let label = match &c.installed {
                            None => Some(t("Zainstaluj")),
                            Some(_) if update_available(c) => Some(tf(
                                "Aktualizuj do {v}",
                                &[(
                                    "v",
                                    c.latest
                                        .as_ref()
                                        .and_then(|r| r.as_ref().ok())
                                        .map(|r| r.version.as_str())
                                        .unwrap_or(""),
                                )],
                            )),
                            _ => None,
                        };
                        if let Some(l) = label {
                            let foreign = c.installed.as_ref().filter(|x| x.foreign).and_then(|x| x.kind);
                            let tip = if foreign == Some(Kind::AppImage)
                                && pkg.as_ref().is_some_and(|(k, _, _)| *k == Kind::AppImage)
                            {
                                t("Pobranie AppImage, sprawdzenie sumą SHA-256 i podmiana pliku na miejscu – wpis w menu zostaje")
                            } else if foreign == Some(Kind::Dmg) {
                                t("Pobranie obrazu .dmg, sprawdzenie sumą SHA-256 i podmiana tej .app na miejscu")
                            } else {
                                t("Pobranie paczki dla tego systemu, sprawdzenie sumą SHA-256 i instalacja")
                            };
                            if ui
                                .add_enabled(installable && c.detected, button_acc(&l))
                                .on_hover_text(tip)
                                .clicked()
                            {
                                act = Some(Action::Install);
                            }
                        }
                        if c.installed.is_some() && ui.add(button(&t("Otwórz"))).clicked() {
                            act = Some(Action::Open);
                        }
                    });
                }
                if let Some((ok, text)) = &c.note {
                    theme::note(ui, text, if *ok { Tone::Ok } else { Tone::Bad });
                }
            });
        act
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_wanted_kind_or_first() {
        let opts: Vec<Pkg> = vec![(Kind::Deb, "a.deb".into(), 1), (Kind::AppImage, "a.AppImage".into(), 2)];
        assert_eq!(pick(&opts, None).unwrap().0, Kind::Deb);
        assert_eq!(pick(&opts, Some(Kind::AppImage)).unwrap().0, Kind::AppImage);
        // zapamiętany .rpm na systemie z apt – nie ma go w wyborze, więc pierwsza paczka
        assert_eq!(pick(&opts, Some(Kind::Rpm)).unwrap().0, Kind::Deb);
        assert!(pick(&[], Some(Kind::Deb)).is_none());
        assert_eq!(kind_from_key("appimage"), Some(Kind::AppImage));
        assert_eq!(kind_from_key("zły"), None);
    }
}
