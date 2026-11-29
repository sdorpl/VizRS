//! Okno AppManagera: karta na każdą aplikację (stan, wersje, paczka, Zainstaluj / Aktualizuj / Otwórz).
//! Sieć, instalacja i wykrywanie idą w wątkach; okno dostaje wyniki kanałem i nigdy nie czeka.

use std::sync::mpsc::{channel, Receiver, Sender};

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, TextureHandle, Vec2};

use crate::catalog::{App, APPS};
use crate::platform::Platform;
use crate::release::{self, Release};
use crate::system::{self, Installed};
use crate::theme::{self, semibold};

enum Msg {
    Detected(usize, Option<Installed>),
    Latest(usize, Result<Release, String>),
    Progress(usize, f32, String),
    Done(usize, Result<String, String>),
}

#[derive(Default)]
struct Card {
    installed: Option<Installed>,
    detected: bool,
    latest: Option<Result<Release, String>>,
    /// trwa instalacja: postęp 0..1 (ujemny – bez znanego postępu) i opis kroku
    job: Option<(f32, String)>,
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
}

fn texture(ctx: &egui::Context, name: &str, png_bytes: &[u8]) -> TextureHandle {
    let img = crate::decode_png(png_bytes)
        .map(|(w, h, rgba)| egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
        .unwrap_or_else(|| egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]));
    ctx.load_texture(name, img, egui::TextureOptions::LINEAR)
}

impl Manager {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let (tx, rx) = channel();
        let icons = APPS.iter().map(|a| texture(&cc.egui_ctx, a.id, a.icon)).collect();
        let logo = texture(&cc.egui_ctx, "logo", include_bytes!("../assets/icons/appmanager.png"));
        let mut m = Manager {
            platform: Platform::current(),
            cards: APPS.iter().map(|_| Card::default()).collect(),
            icons,
            logo,
            tx,
            rx,
            status: String::new(),
        };
        m.refresh(&cc.egui_ctx);
        m
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        let Some(p) = self.platform else {
            self.status = "Ten system albo procesor nie jest obsługiwany przez paczki pakietu VizRS.".into();
            return;
        };
        self.status = "Sprawdzam zainstalowane aplikacje i najnowsze wydania…".into();
        for (i, card) in self.cards.iter_mut().enumerate() {
            if card.job.is_some() {
                continue;
            }
            card.latest = None;
            card.detected = false;
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let app = &APPS[i];
                let _ = tx.send(Msg::Detected(i, system::detect(app, &p)));
                ctx.request_repaint();
                let _ = tx.send(Msg::Latest(i, release::latest(app.repo)));
                ctx.request_repaint();
            });
        }
    }

    fn install(&mut self, ctx: &egui::Context, i: usize) {
        let (Some(p), Some(Ok(rel))) = (self.platform, self.cards[i].latest.clone()) else {
            return;
        };
        let card = &mut self.cards[i];
        card.note = None;
        card.job = Some((-1.0, "Przygotowanie…".into()));
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let app = &APPS[i];
            let step = |f: f32, s: String| {
                let _ = tx.send(Msg::Progress(i, f, s));
                ctx.request_repaint();
            };
            let res = (|| -> Result<String, String> {
                let (kind, name) = app
                    .package_in(&p, rel.version.as_str(), |n| rel.asset(n).is_some())
                    .ok_or("brak paczki dla tego systemu")?;
                let asset = rel
                    .asset(&name)
                    .ok_or_else(|| format!("w wydaniu nie ma pliku {name}"))?;
                if system::running(app, &p) {
                    return Err(format!(
                        "{} działa – zamknij go przed instalacją (działającej aplikacji nie podmieniamy)",
                        app.name
                    ));
                }
                step(-1.0, "Pobieram sumy kontrolne…".into());
                let sums = release::sums(&rel)?;
                let want = release::sum_for(&sums, &name)
                    .ok_or_else(|| format!("{name} nie ma sumy w SHA256SUMS.txt"))?
                    .to_string();
                let work = system::cache_dir().join(app.id);
                let _ = std::fs::remove_dir_all(&work);
                std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
                let file = work.join(&name);
                let mb = |b: u64| b as f64 / 1_048_576.0;
                release::download(asset, &want, &file, &|got, all| {
                    step(
                        got as f32 / all as f32,
                        format!("Pobieram {name} – {:.1} z {:.1} MB", mb(got), mb(all)),
                    );
                })?;
                step(
                    -1.0,
                    format!(
                        "Instaluję ({}) – system może zapytać o hasło administratora…",
                        kind.label()
                    ),
                );
                let r = system::install(app, &p, kind, &file, &rel.version, &work);
                let _ = std::fs::remove_dir_all(&work);
                r?;
                let _ = tx.send(Msg::Detected(i, system::detect(app, &p)));
                Ok(format!("Zainstalowano {} {}", app.name, rel.version.as_str()))
            })();
            let _ = tx.send(Msg::Done(i, res));
            ctx.request_repaint();
        });
    }

    fn open(&mut self, i: usize) {
        let (Some(p), Some(inst)) = (self.platform, self.cards[i].installed.clone()) else {
            return;
        };
        let app = &APPS[i];
        self.cards[i].note = Some(match system::launch(app, &p, &inst) {
            Ok(()) => (true, format!("Uruchomiono {}", app.name)),
            Err(e) => (false, e),
        });
    }

    fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Detected(i, inst) => {
                    self.cards[i].installed = inst;
                    self.cards[i].detected = true;
                }
                Msg::Latest(i, r) => self.cards[i].latest = Some(r),
                Msg::Progress(i, f, s) => self.cards[i].job = Some((f, s)),
                Msg::Done(i, r) => {
                    self.cards[i].job = None;
                    self.status = match &r {
                        Ok(s) => s.clone(),
                        Err(e) => format!("{}: {e}", APPS[i].name),
                    };
                    self.cards[i].note = Some(match r {
                        Ok(s) => (true, s),
                        Err(e) => (false, e),
                    });
                }
            }
        }
        if self.cards.iter().all(|c| c.detected && c.latest.is_some()) && self.status.starts_with("Sprawdzam") {
            let upd = self.cards.iter().filter(|c| update_available(c)).count();
            self.status = match upd {
                0 => "Wszystko sprawdzone.".into(),
                1 => "Jest 1 aktualizacja.".into(),
                n => format!("Aktualizacje: {n}."),
            };
        }
    }
}

fn update_available(c: &Card) -> bool {
    match (&c.installed, &c.latest) {
        (
            Some(Installed {
                version: Some(have), ..
            }),
            Some(Ok(rel)),
        ) => rel.version > *have,
        _ => false,
    }
}

fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(9, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).size(11.5));
        });
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .font(semibold(11.0))
            .color(theme::DIM)
            .extra_letter_spacing(0.8),
    );
}

fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .font(semibold(13.5))
            .color(theme::ACC_INK),
    )
    .fill(theme::ACC)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(theme::R_SM))
    .min_size(Vec2::new(0.0, 32.0))
}

fn secondary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).font(semibold(13.5)))
        .corner_radius(CornerRadius::same(theme::R_SM))
        .min_size(Vec2::new(0.0, 32.0))
}

impl eframe::App for Manager {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.pump();
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.refresh(ctx);
        }

        egui::Panel::top("bar")
            .frame(
                Frame::new()
                    .fill(theme::BG_DEEP)
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(&self.logo).fit_to_exact_size(Vec2::splat(26.0)));
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new("Viz").font(semibold(18.0)).color(theme::TEXT));
                    ui.label(RichText::new("RS").font(semibold(18.0)).color(theme::ACC));
                    ui.label(RichText::new(" AppManager").size(18.0).color(theme::TEXT2));
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let busy = self.cards.iter().any(|c| !c.detected || c.latest.is_none());
                        if ui
                            .add_enabled(!busy, secondary("Odśwież"))
                            .on_hover_text("Sprawdź ponownie wersje (F5)")
                            .clicked()
                        {
                            self.refresh(ctx);
                        }
                        let label = self
                            .platform
                            .map(|p| p.label())
                            .unwrap_or_else(|| "system nieobsługiwany".into());
                        pill(ui, &label, theme::BLUE_T, theme::INFO_BG);
                    });
                });
            });

        egui::Panel::bottom("status")
            .frame(
                Frame::new()
                    .fill(theme::BG_DEEP)
                    .inner_margin(Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(theme::PANEL2)
                        .stroke(Stroke::new(1.0, theme::LINE))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(5, 1))
                        .show(ui, |ui| {
                            ui.label(RichText::new("F5").monospace().size(11.0).color(theme::TEXT2));
                        });
                    ui.label(RichText::new("Odśwież").size(12.0).color(theme::DIM));
                    ui.separator();
                    ui.label(RichText::new(&self.status).size(12.0).color(theme::TEXT2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .size(12.0)
                                .color(theme::DIM),
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG).inner_margin(Margin::same(18)))
            .show(root, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        section_title(ui, "Aplikacje pakietu");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new("paczki z wydań GitHub · sprawdzane sumą SHA-256")
                                    .size(12.0)
                                    .color(theme::DIM),
                            );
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
                        }
                    }
                });
            });
    }
}

enum Action {
    Install,
    Open,
    Releases,
}

impl Manager {
    fn card_ui(&self, ui: &mut egui::Ui, i: usize, w: f32) -> Option<Action> {
        let app: &App = &APPS[i];
        let c = &self.cards[i];
        let mut act = None;
        Frame::new()
            .fill(theme::PANEL)
            .stroke(Stroke::new(
                1.0,
                if c.job.is_some() {
                    theme::ACC.gamma_multiply(0.6)
                } else {
                    theme::LINE
                },
            ))
            .corner_radius(CornerRadius::same(theme::R))
            .inner_margin(Margin::same(16))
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
                            (_, false) => pill(ui, "sprawdzam…", theme::DIM, theme::PANEL2),
                            (None, true) => pill(ui, "niezainstalowana", theme::DIM, theme::PANEL2),
                            (Some(inst), true) => {
                                let have = inst
                                    .version
                                    .as_ref()
                                    .map(|v| v.as_str().to_string())
                                    .unwrap_or_else(|| "?".into());
                                if latest_v.as_ref().zip(inst.version.as_ref()).is_some_and(|(l, h)| l > h) {
                                    pill(
                                        ui,
                                        &format!(
                                            "aktualizacja · {have} → {}",
                                            latest_v.as_ref().map(|v| v.as_str()).unwrap_or("")
                                        ),
                                        theme::ACC_HI,
                                        theme::WARN_BG,
                                    );
                                } else {
                                    pill(ui, &format!("zainstalowana · {have}"), theme::GREEN_T, theme::OK_BG);
                                }
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(app.about).color(theme::TEXT2).size(13.0));
                ui.add_space(4.0);

                let row = |ui: &mut egui::Ui, k: &str, v: String, col: Color32| {
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(Vec2::new(78.0, 16.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_width(78.0);
                            ui.label(RichText::new(k).size(12.0).color(theme::DIM));
                        });
                        ui.label(RichText::new(v).size(12.0).color(col));
                    });
                };
                let pkg = self
                    .platform
                    .zip(c.latest.as_ref().and_then(|r| r.as_ref().ok()))
                    .and_then(|(p, rel)| {
                        let (kind, name) = app.package_in(&p, rel.version.as_str(), |n| rel.asset(n).is_some())?;
                        Some((kind, name.clone(), rel.asset(&name).map(|a| a.size)))
                    });
                match &c.latest {
                    None => row(ui, "najnowsza", "sprawdzam…".into(), theme::DIM),
                    Some(Err(e)) => row(ui, "najnowsza", format!("błąd: {e}"), theme::RED_T),
                    Some(Ok(rel)) => row(
                        ui,
                        "najnowsza",
                        format!("{}  ·  {}", rel.version.as_str(), rel.date),
                        theme::TEXT,
                    ),
                }
                match (&pkg, &c.latest) {
                    (Some((kind, _, Some(size))), _) => row(
                        ui,
                        "paczka",
                        format!("{}  ·  {:.1} MB", kind.label(), *size as f64 / 1_048_576.0),
                        theme::TEXT2,
                    ),
                    (Some((kind, name, None)), _) => row(
                        ui,
                        "paczka",
                        format!("{} – brak {name} w wydaniu", kind.label()),
                        theme::RED_T,
                    ),
                    (None, Some(Ok(_))) => row(ui, "paczka", "brak paczki dla tego systemu".into(), theme::DIM),
                    _ => {}
                }
                if let Some(inst) = &c.installed {
                    row(ui, "instalacja", inst.how.clone(), theme::TEXT2);
                }

                ui.add_space(6.0);
                if let Some((f, label)) = &c.job {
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
                    ui.label(RichText::new(label).size(12.0).color(theme::TEXT2));
                } else {
                    ui.horizontal(|ui| {
                        let installable = pkg.as_ref().is_some_and(|(_, _, s)| s.is_some());
                        let label = match &c.installed {
                            None => Some("Zainstaluj".to_string()),
                            Some(_) if update_available(c) => Some(format!(
                                "Aktualizuj do {}",
                                c.latest
                                    .as_ref()
                                    .and_then(|r| r.as_ref().ok())
                                    .map(|r| r.version.as_str())
                                    .unwrap_or("")
                            )),
                            _ => None,
                        };
                        if let Some(l) = label {
                            if ui.add_enabled(installable && c.detected, primary(&l)).clicked() {
                                act = Some(Action::Install);
                            }
                        }
                        if c.installed.is_some() && ui.add(secondary("Otwórz")).clicked() {
                            act = Some(Action::Open);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let r = ui.add(
                                egui::Label::new(RichText::new("wydania ↗").size(12.0).color(theme::DIM))
                                    .sense(Sense::click()),
                            );
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if r.on_hover_text(app.releases_url()).clicked() {
                                act = Some(Action::Releases);
                            }
                        });
                    });
                }
                if let Some((ok, text)) = &c.note {
                    let (fg, bg) = if *ok {
                        (theme::GREEN_T, theme::OK_BG)
                    } else {
                        (theme::RED_T, theme::BAD_BG)
                    };
                    Frame::new()
                        .fill(bg)
                        .corner_radius(CornerRadius::same(theme::R_SM))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(text).size(12.0).color(fg));
                        });
                }
            });
        let _ = (theme::GREEN, theme::RED, theme::HOVER);
        act
    }
}
