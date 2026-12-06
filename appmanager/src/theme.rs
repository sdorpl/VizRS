//! Wygląd pakietu VizRS w egui: barwy i promienie z `vizrs-ui.css` (VizRS CG System `source/web/vizrs-ui.css`),
//! czcionka Inter i komponenty rdzenia odwzorowane w egui (sdorpl/VizRS PLAN-ui U6): przyciski (`button`, `button.acc`),
//! pigułki (`.pill` z odmianami), nagłówek sekcji (`.sec`), karta (`.panel`), uwaga (`.note`), pasek górny
//! (`.topbar`, `.brand`), pasek stanu (`.statusbar`, `kbd`). Zmiana tokenów albo tych klas w CG System = przeniesienie
//! tutaj (egui nie czyta CSS); `ui.rs` rysuje tylko z tych funkcji, bez własnych barw kontrolek.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, RichText, Shadow, Stroke,
    TextStyle, Vec2, Visuals,
};

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const BG_DEEP: Color32 = c(0x090a0d);
pub const BG: Color32 = c(0x0e1015);
pub const PANEL: Color32 = c(0x151820);
pub const PANEL2: Color32 = c(0x1e232d);
pub const PANEL3: Color32 = c(0x262c38);
pub const INPUT: Color32 = c(0x0b0d11);
pub const LINE: Color32 = c(0x262c37);
pub const LINE_SOFT: Color32 = c(0x1e232c);
pub const LINE_STRONG: Color32 = c(0x39414f);
pub const TEXT: Color32 = c(0xe4e7ee);
pub const TEXT2: Color32 = c(0xb8bfcc);
pub const DIM: Color32 = c(0x8890a0);
pub const ACC: Color32 = c(0xf5a524);
pub const ACC_HI: Color32 = c(0xffbb4a);
pub const ACC_INK: Color32 = c(0x1a1100);
pub const RED_T: Color32 = c(0xff8f8a);
pub const GREEN_T: Color32 = c(0x7ee2a6);
pub const BLUE_T: Color32 = c(0x9cc3ff);
pub const SEL: Color32 = c(0x22324d);
pub const LINK: Color32 = c(0xf6c66e);
pub const ACC_D: Color32 = c(0xc47d0e);
pub const RED: Color32 = c(0xef4444);
pub const GREEN: Color32 = c(0x22c55e);
pub const BLUE: Color32 = c(0x3b82f6);
/// tło `.topbar` – rgba(10, 11, 15, .82) na `--bg` (egui nie rozmywa tła)
pub const TOPBAR: Color32 = c(0x0b0c10);
/// `--acc-soft` – rgba(245, 165, 36, .13)
pub const ACC_SOFT: Color32 = Color32::from_rgba_premultiplied(32, 21, 5, 33);

/// tło pigułek stanu (`--ok-bg`, `--bad-bg`, `--warn-bg`, `--info-bg`)
pub const OK_BG: Color32 = Color32::from_rgba_premultiplied(4, 26, 12, 33);
pub const BAD_BG: Color32 = Color32::from_rgba_premultiplied(33, 10, 10, 36);
pub const WARN_BG: Color32 = Color32::from_rgba_premultiplied(32, 21, 5, 36);
pub const INFO_BG: Color32 = Color32::from_rgba_premultiplied(9, 19, 37, 38);

pub const R_XS: u8 = 4;
pub const R_SM: u8 = 6;
pub const R: u8 = 10;

pub const SEMIBOLD: &str = "inter-semibold";
pub const BOLD: &str = "inter-bold";

/// 600 – przyciski, etykiety, nazwy aplikacji (`font-weight: 600` w `vizrs-ui.css`)
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// 700 – logo i nagłówki (`.brand`, `.head h1` w `vizrs-ui.css`)
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// Inter ze stron pakietu (PLAN-ui U1): pliki `assets/fonts/inter-{latin,latin-ext}-{400,600,700}-normal.ttf` to
/// rozpakowane `woff2` z VizRS CG System (`tools/sync-cg.sh`). Każda grubość = dwa podzbiory (latin, latin-ext) jako
/// jedna rodzina egui; znaki spoza nich (cyrylica nazw języków, ↗, 🌐) – z czcionek domyślnych egui (cecha
/// `monochrome_emoji_fonts`); „→” nie ma w żadnej z nich – w tekstach UI „»”.
const INTER: [(u16, &[u8], &[u8]); 3] = [
    (
        400,
        include_bytes!("../assets/fonts/inter-latin-400-normal.ttf"),
        include_bytes!("../assets/fonts/inter-latin-ext-400-normal.ttf"),
    ),
    (
        600,
        include_bytes!("../assets/fonts/inter-latin-600-normal.ttf"),
        include_bytes!("../assets/fonts/inter-latin-ext-600-normal.ttf"),
    ),
    (
        700,
        include_bytes!("../assets/fonts/inter-latin-700-normal.ttf"),
        include_bytes!("../assets/fonts/inter-latin-ext-700-normal.ttf"),
    ),
];

pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (weight, latin, ext) in INTER {
        let names = [format!("inter-{weight}"), format!("inter-{weight}-ext")];
        for (name, data) in names.iter().zip([latin, ext]) {
            fonts
                .font_data
                .insert(name.clone(), Arc::new(FontData::from_static(data)));
        }
        let mut family = names.to_vec();
        family.extend(fallback.iter().cloned());
        let key = match weight {
            400 => FontFamily::Proportional,
            600 => FontFamily::Name(SEMIBOLD.into()),
            _ => FontFamily::Name(BOLD.into()),
        };
        fonts.families.insert(key, family);
    }
    fonts
}

pub fn install(ctx: &egui::Context) {
    let fonts = fonts();
    ctx.set_fonts(fonts);

    let mut v = Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(R);
    v.extreme_bg_color = INPUT;
    v.faint_bg_color = PANEL2;
    v.hyperlink_color = LINK;
    v.selection.bg_fill = SEL;
    v.selection.stroke = Stroke::new(1.0, BLUE);
    v.warn_fg_color = ACC;
    v.error_fg_color = RED_T;
    let w = &mut v.widgets;
    for (st, fill, line) in [
        (&mut w.noninteractive, PANEL, LINE_SOFT),
        (&mut w.inactive, PANEL2, LINE),
        (&mut w.hovered, PANEL3, LINE_STRONG),
        (&mut w.active, PANEL3, ACC),
        (&mut w.open, PANEL2, LINE),
    ] {
        st.bg_fill = fill;
        st.weak_bg_fill = fill;
        st.bg_stroke = Stroke::new(1.0, line);
        st.corner_radius = CornerRadius::same(R_SM);
        st.fg_stroke = Stroke::new(1.0, TEXT);
    }
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT2);
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, v);

    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        // `button { padding: 5px 11px }`
        s.spacing.button_padding = egui::vec2(11.0, 5.0);
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(11.5)),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Button, FontId::proportional(13.5)),
            (TextStyle::Heading, bold(18.0)),
            (TextStyle::Monospace, FontId::monospace(12.0)),
        ]
        .into();
    });
}

// ------------------------------------------------------------ komponenty rdzenia (PLAN-ui U6)

/// Wysokość przycisku w pasku górnym i na karcie (`.topbar > button { height: 30px }`).
pub const BTN_H: f32 = 30.0;

/// `button` – zwykły przycisk: tło `--panel2`, ramka `--line`, tekst 400 (barwy stanów z `install`).
pub fn button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()))
        .corner_radius(CornerRadius::same(R_SM))
        .min_size(Vec2::new(0.0, BTN_H))
}

/// `button.acc` – główna akcja: bursztyn, ciemny tekst 600, ramka `--acc` (egui bez gradientu – barwa `--acc`).
pub fn button_acc(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).font(semibold(13.5)).color(ACC_INK))
        .fill(ACC)
        .stroke(Stroke::new(1.0, ACC))
        .corner_radius(CornerRadius::same(R_SM))
        .min_size(Vec2::new(0.0, BTN_H))
}

/// Odmiana pigułki (`.pill`, `.pill.ok|warn|bad|info`) i uwagi (`.note`, `.note.err`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Neutral,
    Ok,
    Warn,
    Bad,
    Info,
}

impl Tone {
    /// (tekst, tło, ramka) jak w `vizrs-ui.css`
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Tone::Neutral => (DIM, PANEL2, LINE),
            Tone::Ok => (GREEN_T, OK_BG, GREEN.gamma_multiply(0.45)),
            Tone::Warn => (LINK, WARN_BG, ACC.gamma_multiply(0.5)),
            Tone::Bad => (RED_T, BAD_BG, RED.gamma_multiply(0.55)),
            Tone::Info => (BLUE_T, INFO_BG, BLUE.gamma_multiply(0.5)),
        }
    }
}

/// `.pill` – 11 px, pełne zaokrąglenie; odmiany ze stanem mają kropkę w barwie tekstu (`::before`, 6 px, odstęp 6 px).
/// Rysowana jednym kształtem – ta sama kolejność (kropka, tekst) także w układzie od prawej do lewej.
pub fn pill(ui: &mut egui::Ui, text: &str, tone: Tone) {
    let (fg, bg, line) = tone.colors();
    let font = if tone == Tone::Neutral {
        FontId::proportional(11.0)
    } else {
        semibold(11.0)
    };
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let dot = if tone == Tone::Neutral { 0.0 } else { 12.0 };
    let size = Vec2::new(8.0 + dot + galley.size().x + 8.0, galley.size().y.max(16.0) + 2.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(99),
        bg,
        Stroke::new(1.0, line),
        egui::StrokeKind::Inside,
    );
    if dot > 0.0 {
        p.circle_filled(egui::pos2(rect.left() + 11.0, rect.center().y), 3.0, fg);
    }
    let pos = egui::pos2(rect.left() + 8.0 + dot, rect.center().y - galley.size().y / 2.0);
    p.galley(pos, galley, fg);
}

/// `.sec` – nagłówek sekcji: 10,5 px, 700, wersaliki, odstęp liter .1em, `--acc`, kreska `--line` do końca wiersza.
pub fn sec(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.label(
            RichText::new(text.to_uppercase())
                .font(bold(10.5))
                .color(ACC)
                .extra_letter_spacing(1.05),
        );
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, LINE));
    });
}

/// `.panel` – karta: tło `--panel`, ramka `--line`, promień `--r`, cień `--shadow`; `active` – ramka `--acc-d`
/// (jak `.mc:hover`: karta w trakcie pracy).
pub fn panel(active: bool) -> Frame {
    Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, if active { ACC_D } else { LINE }))
        .corner_radius(CornerRadius::same(R))
        .shadow(Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: Color32::from_black_alpha(71),
        })
        .inner_margin(Margin::same(16))
}

/// `.note` / `.note.err` – uwaga: lewa kreska 3 px (`--acc-d` / `--red`), tło z odcieniem stanu.
pub fn note(ui: &mut egui::Ui, text: &str, tone: Tone) {
    let (fg, bg, edge) = match tone {
        Tone::Bad => (RED_T, BAD_BG, RED),
        Tone::Ok => (GREEN_T, OK_BG, GREEN),
        Tone::Info => (BLUE_T, INFO_BG, BLUE),
        Tone::Warn | Tone::Neutral => (c(0xcdd2db), ACC_SOFT, ACC_D),
    };
    let r = Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(R_SM))
        .inner_margin(Margin {
            left: 14,
            right: 14,
            top: 8,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).size(12.0).color(fg));
        })
        .response
        .rect;
    let edge_rect = egui::Rect::from_min_max(r.min, egui::pos2(r.min.x + 3.0, r.max.y));
    ui.painter().rect_filled(
        edge_rect,
        CornerRadius {
            nw: R_SM,
            sw: R_SM,
            ne: 0,
            se: 0,
        },
        edge,
    );
}

/// `.topbar` – pasek górny okna: ciemne tło, kreska `--line` u dołu, odstępy 7 / 12 px.
pub fn topbar() -> Frame {
    Frame::new()
        .fill(TOPBAR)
        .inner_margin(Margin::symmetric(12, 7))
        .stroke(Stroke::new(1.0, LINE))
}

/// `.brand` – logo (22 px) i nazwa: „Viz” + „RS” (`--acc`) 800 → u nas 700 (Inter bez 800), nazwa aplikacji 600 `--dim`.
pub fn brand(ui: &mut egui::Ui, logo: &egui::TextureHandle, app: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add(
            egui::Image::new(logo)
                .fit_to_exact_size(Vec2::splat(22.0))
                .corner_radius(CornerRadius::same(R_SM)),
        );
        ui.add_space(9.0);
        ui.label(
            RichText::new("Viz")
                .font(bold(15.0))
                .color(TEXT)
                .extra_letter_spacing(0.45),
        );
        ui.label(
            RichText::new("RS")
                .font(bold(15.0))
                .color(ACC)
                .extra_letter_spacing(0.45),
        );
        ui.add_space(5.0);
        ui.label(RichText::new(app).font(semibold(15.0)).color(DIM));
    });
}

/// `.statusbar` – pasek stanu: `--bg-deep`, kreska `--line` u góry, 11 px.
pub fn statusbar() -> Frame {
    Frame::new()
        .fill(BG_DEEP)
        .inner_margin(Margin::symmetric(10, 4))
        .stroke(Stroke::new(1.0, LINE))
}

/// Tekst paska stanu (`.statusbar { font-size: 11px; color: var(--dim) }`).
pub fn status_text(text: impl Into<String>) -> RichText {
    RichText::new(text).size(11.0).color(DIM)
}

/// `kbd` – klawisz: pismo stałej szerokości 11 px, tło `--input`, ramka `--line` (u dołu grubsza), promień `--r-xs`.
pub fn kbd(ui: &mut egui::Ui, key: &str) {
    let r = Frame::new()
        .fill(INPUT)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(R_XS))
        .inner_margin(Margin {
            left: 4,
            right: 4,
            top: 0,
            bottom: 1,
        })
        .show(ui, |ui| {
            ui.label(RichText::new(key).monospace().size(11.0).color(DIM));
        })
        .response
        .rect;
    ui.painter().hline(r.x_range(), r.max.y - 0.5, Stroke::new(1.0, LINE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_first_in_every_weight() {
        let f = fonts();
        for (family, weight) in [
            (FontFamily::Proportional, 400),
            (FontFamily::Name(SEMIBOLD.into()), 600),
            (FontFamily::Name(BOLD.into()), 700),
        ] {
            let list = &f.families[&family];
            assert_eq!(list[0], format!("inter-{weight}"));
            assert_eq!(list[1], format!("inter-{weight}-ext"));
            // znaki spoza podzbiorów Intera – z czcionek domyślnych egui
            assert!(list.len() > 2, "{family:?} bez czcionek zapasowych");
        }
        for (_, latin, ext) in INTER {
            for data in [latin, ext] {
                assert_eq!(&data[..4], &[0, 1, 0, 0], "to nie TrueType");
            }
        }
    }

    /// barwy pigułek = `.pill.*` z `vizrs-ui.css` (tekst i tło z tokenów, ramka z barwy stanu)
    #[test]
    fn pill_tones_follow_core() {
        assert_eq!(Tone::Ok.colors().0, GREEN_T);
        assert_eq!(Tone::Warn.colors().0, LINK);
        assert_eq!(Tone::Bad.colors().1, BAD_BG);
        assert_eq!(Tone::Info.colors().1, INFO_BG);
        assert_eq!(Tone::Neutral.colors(), (DIM, PANEL2, LINE));
        for t in [Tone::Ok, Tone::Warn, Tone::Bad, Tone::Info] {
            let (fg, bg, line) = t.colors();
            assert!(line.a() < 255 && bg.a() < 255 && fg.a() == 255, "{t:?}");
        }
    }
}
