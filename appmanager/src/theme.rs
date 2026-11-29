//! Wygląd pakietu VizRS w egui: barwy i promienie z `vizrs-ui.css` (VizRS CG System `source/web/vizrs-ui.css`),
//! czcionka Inter. Zmiana tokenów wspólnego wyglądu w CG System = przeniesienie tutaj (egui nie czyta CSS).

use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals};

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const BG_DEEP: Color32 = c(0x090a0d);
pub const BG: Color32 = c(0x0e1015);
pub const PANEL: Color32 = c(0x151820);
pub const PANEL2: Color32 = c(0x1e232d);
pub const PANEL3: Color32 = c(0x262c38);
pub const HOVER: Color32 = c(0x1d222c);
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
pub const RED: Color32 = c(0xef4444);
pub const RED_T: Color32 = c(0xff8f8a);
pub const GREEN: Color32 = c(0x22c55e);
pub const GREEN_T: Color32 = c(0x7ee2a6);
pub const BLUE_T: Color32 = c(0x9cc3ff);
pub const SEL: Color32 = c(0x22324d);

/// tło pigułek stanu (`--ok-bg`, `--bad-bg`, `--warn-bg`, `--info-bg`)
pub const OK_BG: Color32 = Color32::from_rgba_premultiplied(4, 26, 12, 33);
pub const BAD_BG: Color32 = Color32::from_rgba_premultiplied(33, 10, 10, 36);
pub const WARN_BG: Color32 = Color32::from_rgba_premultiplied(32, 21, 5, 36);
pub const INFO_BG: Color32 = Color32::from_rgba_premultiplied(9, 19, 37, 38);

pub const R_SM: u8 = 6;
pub const R: u8 = 10;

pub const SEMIBOLD: &str = "inter-semibold";

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "inter".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        SEMIBOLD.into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "inter".into());
    let mut semi = vec![SEMIBOLD.to_string()];
    semi.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), semi);
    ctx.set_fonts(fonts);

    let mut v = Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(R);
    v.extreme_bg_color = INPUT;
    v.faint_bg_color = PANEL2;
    v.hyperlink_color = c(0xf6c66e);
    v.selection.bg_fill = SEL;
    v.selection.stroke = Stroke::new(1.0, c(0x3b82f6));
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
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(11.5)),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Button, FontId::proportional(13.5)),
            (TextStyle::Heading, semibold(18.0)),
            (TextStyle::Monospace, FontId::monospace(12.0)),
        ]
        .into();
    });
}
