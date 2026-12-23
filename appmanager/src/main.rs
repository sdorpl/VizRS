//! VizRS AppManager – jedno miejsce do instalacji, aktualizacji i uruchamiania aplikacji natywnych pakietu VizRS
//! (okno Trio, VizRS CG Artist, okno panelu VizRS CG Playout). Interfejs egui (bez WebView), wygląd pakietu.
//!   vizrs-appmanager              okno
//!   vizrs-appmanager --version
//!   vizrs-appmanager --tray-test  test zasobnika w CI: okno zamyka się do zasobnika i wraca, potem koniec
//! Plan i decyzje: PLAN-appmanager.md w sdorpl/VizRS.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod appimage;
mod catalog;
mod compat;
// kopia z VizRS CG System (tools/sync-cg.sh) – bez rustfmt (formatowanie źródła); AppManager nie używa części funkcji
// (strony w oknie, wzorce `tr`)
#[allow(dead_code)]
#[rustfmt::skip]
mod lang;
mod platform;
mod release;
mod selfupdate;
mod settings;
mod sha256;
mod system;
mod theme;
mod tray;
mod ui;
mod version;

use std::cell::RefCell;
use std::rc::Rc;

use lang::tf;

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
        Some("--tray-test") => {}
        Some(other) => {
            eprintln!("vizrs-appmanager: nieznany argument {other} (--help)");
            std::process::exit(2);
        }
        None => {}
    }
    // słowniki okna: polski jest językiem źródłowym (tekst w kodzie), reszta – i18n/i18n-<kod>.js
    lang::init(&[("en", include_str!("../i18n/i18n-en.js"))]);
    let test = !args.is_empty();
    // ten sam program schowany w zasobniku pokaże swoje okno
    if !test && tray::handed_over() {
        return;
    }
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
    // program okienkowy Windows nie ma konsoli – błąd startu i panika muszą być widoczne w oknie komunikatu
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        // bez słownika (`lang` pod blokadą – panika w jej trakcie zakleszczyłaby hook); treść paniki i tak po angielsku
        error_box(&info.to_string());
    }));
    // Windows: najpierw DirectX 12 (wgpu; bez sterownika karty – programowy WARP), przy błędzie OpenGL;
    // reszta systemów – OpenGL. eframe używa tej samej pętli zdarzeń przy ponownym `run_native`.
    #[cfg(windows)]
    let renderers = [eframe::Renderer::Wgpu, eframe::Renderer::Glow];
    #[cfg(not(windows))]
    let renderers = [eframe::Renderer::Glow];
    // stan żyje dłużej niż okno: na Linuksie okno zamyka się do zasobnika i powstaje od nowa
    let state: Rc<RefCell<Option<Rc<RefCell<ui::Manager>>>>> = Rc::default();
    let mut errors = Vec::new();
    let mut renderers = renderers.into_iter();
    let Some(mut renderer) = renderers.next() else { return };
    loop {
        let options = eframe::NativeOptions {
            viewport: viewport.clone(),
            renderer,
            ..Default::default()
        };
        match eframe::run_native(
            "VizRS AppManager",
            options,
            Box::new(|cc| {
                // ślad dla testu dymnego (packaging/windows.ps1) i diagnostyki – który renderer otworzył okno
                eprintln!("vizrs-appmanager: okno – {renderer}");
                let mut state = state.borrow_mut();
                let m = match &*state {
                    Some(m) => {
                        m.borrow_mut().attach(&cc.egui_ctx);
                        m.clone()
                    }
                    None => state
                        .insert(Rc::new(RefCell::new(ui::Manager::new(&cc.egui_ctx, test))))
                        .clone(),
                };
                Ok(Box::new(ui::Window(m)))
            }),
        ) {
            Ok(()) => {
                let m = state.borrow().clone();
                match m {
                    Some(m) if m.borrow().wants_tray() => {
                        if m.borrow_mut().in_tray() == ui::Next::Quit {
                            return;
                        }
                    }
                    _ => return,
                }
            }
            Err(e) => {
                eprintln!("vizrs-appmanager ({renderer}): {e}");
                errors.push(format!("{renderer}: {e}"));
                match renderers.next() {
                    Some(r) => renderer = r,
                    None => break,
                }
            }
        }
    }
    error_box(&format!(
        "{}\n\n{}",
        tf("Nie udało się otworzyć okna: {e}", &[("e", &errors.join("\n"))]),
        lang::t("VizRS AppManager rysuje okno przez DirectX 12 (Windows) albo OpenGL 2.0 lub nowszy. Zainstaluj aktualny sterownik karty graficznej (w maszynie wirtualnej – z obsługą akceleracji 3D).")
    ));
    std::process::exit(1);
}

/// Okno komunikatu o błędzie (Windows); gdzie indziej wystarcza stderr.
fn error_box(msg: &str) {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, ty: u32) -> i32;
        }
        let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (text, caption) = (w(msg), w("VizRS AppManager"));
        // MB_OK | MB_ICONERROR
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10) };
    }
    #[cfg(not(windows))]
    let _ = msg;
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
