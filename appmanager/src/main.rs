//! VizRS AppManager – jedno miejsce do instalacji, aktualizacji i uruchamiania aplikacji natywnych pakietu VizRS
//! (okno Trio, VizRS CG Artist, okno panelu VizRS CG Playout). Interfejs egui (bez WebView), wygląd pakietu.
//!   vizrs-appmanager              okno
//!   vizrs-appmanager --version
//! Plan i decyzje: PLAN-appmanager.md w sdorpl/VizRS.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod appimage;
mod catalog;
// kopia z VizRS CG System (tools/sync-cg.sh) – bez rustfmt (formatowanie źródła); AppManager nie używa części funkcji
// (strony w oknie, wzorce `tr`)
#[allow(dead_code)]
#[rustfmt::skip]
mod lang;
mod platform;
mod release;
mod settings;
mod sha256;
mod system;
mod theme;
mod ui;
mod version;

/// PNG RGBA8 → (szerokość, wysokość, piksele). Tylko ikony wbudowane w program.
pub fn decode_png(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    (info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight).then(|| {
        (
            info.width as usize,
            info.height as usize,
            buf[..info.buffer_size()].to_vec(),
        )
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => {
            println!("vizrs-appmanager {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("--help" | "-h") => {
            println!("vizrs-appmanager {} – VizRS AppManager: instalacja, aktualizacja i uruchamianie aplikacji pakietu VizRS\nUżycie: vizrs-appmanager [--version]", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some(other) => {
            eprintln!("vizrs-appmanager: nieznany argument {other} (--help)");
            std::process::exit(2);
        }
        None => {}
    }
    // słowniki okna: polski jest językiem źródłowym (tekst w kodzie), reszta – i18n/i18n-<kod>.js
    lang::init(&[("en", include_str!("../i18n/i18n-en.js"))]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("VizRS AppManager")
        .with_app_id("vizrs-appmanager")
        .with_inner_size([1060.0, 600.0])
        .with_min_inner_size([420.0, 380.0]);
    if let Some((w, h, rgba)) = decode_png(include_bytes!("../assets/icons/appmanager.png")) {
        viewport = viewport.with_icon(egui::IconData {
            rgba,
            width: w as u32,
            height: h as u32,
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "VizRS AppManager",
        options,
        Box::new(|cc| Ok(Box::new(ui::Manager::new(cc)))),
    ) {
        eprintln!("vizrs-appmanager: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn icons_decode() {
        for a in crate::catalog::APPS {
            let (w, h, px) = crate::decode_png(a.icon).expect(a.id);
            assert_eq!(px.len(), w * h * 4);
        }
        assert!(crate::decode_png(include_bytes!("../assets/icons/appmanager.png")).is_some());
    }

    /// Słownik angielski: ścisły JSON (jak czyta go `lang.rs`), przekład opisu każdej aplikacji.
    #[test]
    fn english_dictionary() {
        let js = include_str!("../i18n/i18n-en.js");
        let map: std::collections::HashMap<String, String> =
            serde_json::from_str(&js[js.find('{').unwrap()..=js.rfind('}').unwrap()]).expect("i18n-en.js");
        for a in crate::catalog::APPS {
            assert!(
                map.get(a.about).is_some_and(|v| v != a.about),
                "{}: brak przekładu opisu",
                a.id
            );
        }
    }
}
