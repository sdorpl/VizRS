//! Ikona w zasobniku systemowym (PLAN-appmanager E3): otwieranie aplikacji pakietu, „Aktualizuj wszystko”, okno
//! i zakończenie programu. Windows i macOS – natywnie, Linux – StatusNotifierItem przez D-Bus (`tray-icon` z cechą
//! `ksni`: bez GTK i libayatana, ikona ma własny wątek).
//!
//! „Po zamknięciu okna zostań w zasobniku” (menu, domyślnie wyłączone): wydania są dalej sprawdzane co 6 godzin.
//! Windows i macOS chowają okno. Na Linuksie okno się zamyka i powstaje od nowa przy „Pokaż okno” (Wayland nie pozwala
//! programowi schować okna), a do tego czasu działa [`crate::ui::Manager::in_tray`]. Bez zasobnika (np. GNOME bez
//! rozszerzenia) zamknięcie okna kończy program, jak dotąd.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tray_icon::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Bok ikony w pikselach (źródło: 256).
const SIZE: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Show,
    Open(usize),
    UpdateAll,
    /// przełącznik „Po zamknięciu okna zostań w zasobniku”
    Stay,
    Quit,
    /// zamknięcie okna jak przyciskiem ramki – tylko test (`--tray-test`)
    CloseWindow,
}

impl Cmd {
    fn id(self) -> String {
        match self {
            Cmd::Show => "show".into(),
            Cmd::Open(i) => format!("open:{i}"),
            Cmd::UpdateAll => "update".into(),
            Cmd::Stay => "stay".into(),
            Cmd::Quit => "quit".into(),
            Cmd::CloseWindow => "close".into(),
        }
    }

    fn from_id(id: &str) -> Option<Cmd> {
        Some(match id {
            "show" => Cmd::Show,
            "update" => Cmd::UpdateAll,
            "stay" => Cmd::Stay,
            "quit" => Cmd::Quit,
            _ => Cmd::Open(id.strip_prefix("open:")?.parse().ok()?),
        })
    }
}

/// Pozycja menu; menu jest budowane od nowa tylko wtedy, gdy lista się zmieni (stan aplikacji, język).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Button(Cmd, String, bool),
    Check(Cmd, String, bool),
    Line,
}

pub struct Tray {
    icon: Option<TrayIcon>,
    shown: Vec<Item>,
    tx: Sender<Cmd>,
    rx: Receiver<Cmd>,
    /// okno do obudzenia po kliknięciu (nowe po każdym otwarciu okna)
    wake: Arc<Mutex<Option<egui::Context>>>,
}

impl Tray {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        let wake: Arc<Mutex<Option<egui::Context>>> = Arc::default();
        let send = {
            let (tx, wake) = (tx.clone(), wake.clone());
            move |c: Cmd| push(&tx, &wake, c)
        };
        MenuEvent::set_event_handler(Some(Arc::new({
            let send = send.clone();
            move |e: MenuEvent| {
                if let Some(c) = Cmd::from_id(e.id.as_ref()) {
                    send(c);
                }
            }
        })));
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            // macOS: lewy przycisk otwiera menu (zwyczaj systemu)
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                if !cfg!(target_os = "macos") {
                    send(Cmd::Show);
                }
            }
        }));
        Tray {
            icon: None,
            shown: Vec::new(),
            tx,
            rx,
            wake,
        }
    }

    pub fn attach(&self, ctx: &egui::Context) {
        *self.wake.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
    }

    /// Ikona (przy pierwszym wywołaniu – z wątku okna, gdy pętla zdarzeń już działa) i menu.
    pub fn sync(&mut self, items: Vec<Item>) {
        if items == self.shown {
            return;
        }
        let menu = build(&items);
        match &self.icon {
            Some(icon) => icon.set_menu(Some(Box::new(menu))),
            None => {
                let mut b = TrayIconBuilder::new()
                    .with_id("vizrs-appmanager")
                    .with_title(if cfg!(target_os = "linux") {
                        "VizRS AppManager"
                    } else {
                        ""
                    })
                    .with_tooltip("VizRS AppManager")
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(cfg!(target_os = "macos"));
                if let Some(i) = image() {
                    b = b.with_icon(i);
                }
                match b.build() {
                    Ok(i) => {
                        eprintln!("vizrs-appmanager: zasobnik – ikona");
                        self.icon = Some(i);
                    }
                    Err(e) => eprintln!("vizrs-appmanager: zasobnik – {e}"),
                }
            }
        }
        // także po błędzie – kolejna próba dopiero przy zmianie menu
        self.shown = items;
    }

    pub fn next(&self) -> Option<Cmd> {
        self.rx.try_recv().ok()
    }

    /// Polecenie albo koniec czekania – pętla bez okna (Linux).
    pub fn wait(&self, t: Duration) -> Option<Cmd> {
        self.rx.recv_timeout(t).ok()
    }

    /// Czy ikonę naprawdę widać: tylko wtedy okno może zniknąć, a program zostać.
    pub fn visible(&self) -> bool {
        self.icon.is_some() && (!cfg!(target_os = "linux") || host_registered())
    }

    /// Test w CI (`--tray-test`): zamknięcie okna, „Pokaż okno”, „Zakończ” – tą samą drogą co kliknięcia w menu.
    pub fn self_test(&self) {
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        std::thread::spawn(move || {
            for c in [Cmd::CloseWindow, Cmd::Show, Cmd::CloseWindow, Cmd::Quit] {
                std::thread::sleep(Duration::from_secs(4));
                push(&tx, &wake, c);
            }
        });
    }
}

fn push(tx: &Sender<Cmd>, wake: &Mutex<Option<egui::Context>>, c: Cmd) {
    let _ = tx.send(c);
    if let Some(ctx) = &*wake.lock().unwrap_or_else(|e| e.into_inner()) {
        ctx.request_repaint();
    }
}

fn build(items: &[Item]) -> Menu {
    let menu = Menu::new();
    for i in items {
        let item: Box<dyn IsMenuItem> = match i {
            Item::Button(c, text, on) => Box::new(MenuItem::with_id(c.id(), text, *on, None)),
            Item::Check(c, text, on) => Box::new(CheckMenuItem::with_id(c.id(), text, true, *on, None)),
            Item::Line => Box::new(PredefinedMenuItem::separator()),
        };
        if let Err(e) = menu.append(item.as_ref()) {
            eprintln!("vizrs-appmanager: menu zasobnika – {e}");
        }
    }
    menu
}

fn image() -> Option<Icon> {
    let (w, h, px) = crate::decode_png(include_bytes!("../assets/icons/appmanager.png"))?;
    let px = shrink(w, h, &px)?;
    Icon::from_rgba(px, SIZE as u32, SIZE as u32).ok()
}

/// Zmniejszenie do [`SIZE`] średnią bloków (z wagą przezroczystości, żeby brzegi nie ciemniały).
fn shrink(w: usize, h: usize, px: &[u8]) -> Option<Vec<u8>> {
    let k = w / SIZE;
    if k == 0 || w != k * SIZE || h != w || px.len() != w * h * 4 {
        return None;
    }
    let mut out = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut sum = [0u32; 4];
            for (dy, dx) in (0..k).flat_map(|dy| (0..k).map(move |dx| (dy, dx))) {
                let p = &px[((y * k + dy) * w + x * k + dx) * 4..][..4];
                let a = u32::from(p[3]);
                for c in 0..3 {
                    sum[c] += u32::from(p[c]) * a;
                }
                sum[3] += a;
            }
            for c in 0..3 {
                out.push((sum[c] / sum[3].max(1)) as u8);
            }
            out.push((sum[3] / (k * k) as u32) as u8);
        }
    }
    Some(out)
}

/// Linux: czy pulpit pokazuje ikony zasobnika (GNOME bez rozszerzenia – nie).
fn host_registered() -> bool {
    let ask = |prog: &str, args: &[&str]| {
        std::process::Command::new(prog)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("true"))
    };
    const NAME: &str = "org.kde.StatusNotifierWatcher";
    const PROP: &str = "IsStatusNotifierHostRegistered";
    ask(
        "busctl",
        &[
            "--user",
            "--timeout=2",
            "get-property",
            NAME,
            "/StatusNotifierWatcher",
            NAME,
            PROP,
        ],
    ) || ask(
        "gdbus",
        &[
            "call",
            "--session",
            "--timeout=2",
            "--dest",
            NAME,
            "--object-path",
            "/StatusNotifierWatcher",
            "--method",
            "org.freedesktop.DBus.Properties.Get",
            NAME,
            PROP,
        ],
    )
}

// ---------- jeden AppManager w zasobniku ----------

/// Program schowany w zasobniku trzyma blokadę `appmanager.tray`; drugi start (z menu systemu) zostawia
/// `appmanager.show` i się kończy, a schowany pokazuje okno. Przy widocznym oknie – jak dotąd, bez blokady.
pub struct Hidden(#[allow(dead_code)] std::fs::File);

fn files() -> Option<(PathBuf, PathBuf)> {
    let d = crate::settings::dir()?;
    Some((d.join("appmanager.tray"), d.join("appmanager.show")))
}

impl Hidden {
    pub fn hold() -> Option<Hidden> {
        let (lock, show) = files()?;
        std::fs::create_dir_all(lock.parent()?).ok()?;
        let f = std::fs::File::create(lock).ok()?;
        f.try_lock().ok()?;
        let _ = std::fs::remove_file(show);
        Some(Hidden(f))
    }

    /// Drugi start poprosił o okno.
    pub fn asked(&self) -> bool {
        files().is_some_and(|(_, show)| std::fs::remove_file(show).is_ok())
    }
}

/// Czy inny AppManager jest schowany w zasobniku – wtedy pokaże swoje okno, a ten start jest zbędny.
pub fn handed_over() -> bool {
    let Some((lock, show)) = files() else { return false };
    let Ok(f) = std::fs::File::open(lock) else {
        return false;
    };
    matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)) && std::fs::write(show, "").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_roundtrip() {
        for c in [Cmd::Show, Cmd::Open(2), Cmd::UpdateAll, Cmd::Stay, Cmd::Quit] {
            assert_eq!(Cmd::from_id(&c.id()), Some(c));
        }
        // zamknięcie okna jest tylko dla testu – nie z menu
        assert_eq!(Cmd::from_id("close"), None);
        assert_eq!(Cmd::from_id("open:x"), None);
    }

    #[test]
    fn icon_shrinks_without_dark_edges() {
        assert!(image().is_some());
        // blok w połowie przezroczysty: barwa zostaje, spada tylko krycie
        let (w, k) = (SIZE * 2, 2);
        let mut px = vec![0u8; w * w * 4];
        px[..4].copy_from_slice(&[200, 100, 50, 255]);
        px[4..8].copy_from_slice(&[200, 100, 50, 255]);
        let out = shrink(w, w, &px).unwrap();
        assert_eq!(out[..4], [200, 100, 50, (2 * 255 / (k * k)) as u8]);
        assert!(shrink(100, 100, &[0; 40000]).is_none());
    }
}
