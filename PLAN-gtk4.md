# PLAN – okna pakietu VizRS na GTK 4 (Linux)

Stan: **K0 zrobione (2026-11-29)** – Tauri 2.13 w trzech oknach, wydane (§6); K1 trwa (także powrót `tauri-plugin-dialog` na crates.io), K2–K5 czekają na Tauri z GTK 4. Zastępuje plan tylko dla CG System z 2026-11-01 (`docs/plany/PLAN-gtk4.md` w VizRS CG System, sprzed przejścia `vizrs-shell` na Tauri 2).

## 1. Czego dotyczy

Trzy okna na Tauri 2, wszystkie na Linuksie na GTK 3 i WebKitGTK 4.1:

| Okno | Repo | Kod okna |
|---|---|---|
| `vizrs-shell` (Trio, wyjście) | VizRS CG System | `source/shell/` – źródło wspólnych modułów okna |
| VizRS CG Artist | VizRS CG Artist | `src/` (kopie `gpu.rs`, `scale.rs`, `screen.rs`, `conn_url.rs` przez `tools/sync-cg.sh`) |
| okno panelu `vizrs-cg-playout` | VizRS CG Playout | `panel/desktop/` (te same moduły, podgląd kanału przez GStreamer w AppImage) |

Bez zmian: Windows (WebView2) i macOS (WKWebView), serwery (`vizrs`, sidecar, panel, most), `vizrs-render`, okno Chromium (`vizrs trio`), strony w przeglądarce i w OBS.

## 2. Stan wyjścia (sprawdzone 2026-11-29)

- Wszystkie trzy okna mają ten sam stos: `tauri` 2.12.5, `wry` 0.57.1, `tao` 0.37.2, `gtk` 0.18.2, `glib` 0.18.5, `webkit2gtk` 2.0.2 (crate). Własny kod GTK jest mały: w `window.rs` dwa `with_webview` z API `webkit2gtk` (polityka akceleracji, sprawdzanie pisowni `pl_PL`). Do tego `gpu.rs` (zmienne `WEBKIT_*` i `GDK_BACKEND` przed startem GTK) i `scale.rs` (przy skali ułamkowej na KDE Wayland okno przez XWayland, bo GTK 3 zna tylko skale całkowite). Wszystko to leży w modułach wspólnych dla trzech okien.
- System roboczy ma GTK 3.24.52 i GTK 4.24.1, WebKitGTK 4.1 i 6.0 w wersji 2.52.6. CI na `ubuntu-latest` (Ubuntu 26.04) dalej instaluje `libwebkit2gtk-4.1-dev` 2.52.6. AppImage i paczki Linux buduje Ubuntu 22.04 (starsza glibc).
- **Co jest naprawdę „unmaintained”.** Ostrzeżenia RustSec o wiązaniach GTK 3 (`gtk`, `gdk`, `atk` …, RUSTSEC-2024-0411…0420) **wycofano 2026-08-14**: repo gtk3-rs przywrócono i prace ruszyły dalej (`gtk` 0.19.0, 2026-09-08). Sam GTK 3 jest u GNOME w trybie utrzymania (tylko poprawki), ale nadal jest w dystrybucjach. Bieżący `cargo audit` (`audit.yml`) pokazuje w oknach:
  - `glib` 0.18 – **unsound** (RUSTSEC-2024-0429), poprawione od `glib` 0.20;
  - `chrono`, `proc-macro-error`, `zbus_names`, `zvariant`, `zvariant_derive` – „unmaintained”. To zależności Tauri, zasobnika i D-Bus, nie GTK – samo przejście na GTK 4 ich nie usunie.
- **Upstream (stan 2026-11-29):**
  - Tauri 2.13.0 (2026-11-28) przeszedł na `gtk` 0.19 i `webkit2gtk` 3 (`wry` 0.58). To dalej GTK 3, ale na utrzymywanych wiązaniach i nowym `glib`.
  - GTK 4: [tauri#14684](https://github.com/tauri-apps/tauri/pull/14684) (GTK 4 + WebKitGTK 6.0) jest otwarty. Po stronie wry jest zgłoszenie [wry#1474](https://github.com/tauri-apps/wry/issues/1474) i dwa porty: [wry#1530](https://github.com/tauri-apps/wry/pull/1530) (szkic) i [wry#1767](https://github.com/tauri-apps/wry/pull/1767). Port tao [tao#1104](https://github.com/tauri-apps/tao/pull/1104) to szkic. Nic z tego nie jest scalone.
  - Tauri 3.0.0-alpha.6 (2026-11-06) dalej używa GTK 3. Daty GTK 4 w Tauri nie ma.

## 3. Po co GTK 4

1. **Skala ułamkowa bez XWayland** (125 %, 150 % na KDE i GNOME) – dziś `scale.rs` przełącza okno na XWayland. Korzyść **niepewna**: znane są zgłoszenia rozmytej treści WebKitGTK 6 przy 125 % ([WebKit #271714](https://bugs.webkit.org/show_bug.cgi?id=271714)). Najpierw pomiar (K2).
2. Nowsza ścieżka grafiki (GSK, DMA-BUF, Vulkan/GL) – może zastąpić część obejść z `gpu.rs` (NVIDIA, Skia na CPU).
3. Zapas na przyszłość: WebKitGTK 4.1 i GTK 3 kiedyś znikną z dystrybucji. Dziś są nawet w Ubuntu 26.04.

## 4. Czego GTK 4 nie da

- Nie usunie ostrzeżeń o `chrono`, `zbus*`, `zvariant*`, `proc-macro-error` (§2).
- Nie zmieni Windows ani macOS.
- Nie przyspieszy wyjścia na antenę (OBS i bezgłowy Chromium nie używają GTK).

## 5. Decyzje (D4 otwarta)

| # | Propozycja | Powód |
|---|---|---|
| D1 | **GTK 4 tylko przez wydany Tauri** – bez własnego backendu i bez łatanego wry/tao z niescalonych PR | Własny backend (gtk4-rs + webkit6 obok Tauri) to przepisanie menu, zasobnika, okien pytań, pobierania i mostu `ipc` trzy razy; łatany fork trzeba utrzymywać przy każdym wydaniu Tauri |
| D2 | **Najpierw K0** – Tauri 2.13 (`gtk` 0.19, `glib` 0.22) we wszystkich trzech oknach, bez czekania na GTK 4 | Usuwa ostrzeżenie *unsound* `glib`, odświeża wiązania GTK 3 |
| D3 | Trzy okna w **jednym cyklu** wydań; kolejność CG System → Artist → CG Playout | Wspólne moduły okna płyną z CG System (`sync-cg.sh`, `sync-ui.sh`) |
| D4 | Minimalna dystrybucja po GTK 4 – **do ustalenia** (np. Ubuntu 24.04 / Debian 13 / Fedora 40) | Ubuntu 22.04 nie ma WebKitGTK 6.0 (pakiet od 23.04 – potwierdzić w K4); AppImage z nowszą glibc nie ruszy na starszych systemach |
| D5 | Okres przejściowy: **bez** dwóch wariantów (GTK 3 i GTK 4) w jednym wydaniu | Podwójna macierz CI i paczek dla trzech okien – koszt bez korzyści dla operatora |

## 6. Etapy

Jeden etap = jedna sesja i jeden commit w każdym repo, którego dotyczy. Stan etapu zapisuje się tutaj.

| Etap | Co | Wymaga | Gotowe, gdy | Stan |
|---|---|---|---|---|
| **K0** | Tauri 2.13 w trzech oknach: `cargo update`, bezpośrednia zależność `webkit2gtk` "2.0" → "3", przegląd API w `window.rs` (`with_webview`), bramki okien (`shell.js`, `native-smoke.js`, `okno.js`, `okno.cjs`), AppImage i `.deb` | D2 | `cargo audit` bez *unsound* `glib`; okna działają na Linux, Windows i macOS w CI; ręczna próba skali ułamkowej i NVIDIA bez regresji | Tauri 2.13.0 w `main` trzech repo, `webkit2gtk` 3 bez zmian w `window.rs`; `tauri-plugin-dialog` z gita (`[patch.crates-io]`, PR plugins-workspace#3779, `rfd` 0.18 – wydana 2.8.4 ciągnie `gtk` 0.18; decyzja użytkownika); lokalnie (Linux, xvfb) zielone: clippy, testy, `shell.js` 16, `native-smoke.js`, Artist `smoke.js` i `okno.js` 74, `okno.cjs`, `paczka.cjs`; `cargo audit` – bez *unsound*, zostają 4 „unmaintained”. **Próba ręczna (2026-11-29, KDE Plasma Wayland, skala 1,25, Quadro P400, sterownik 580):** trzy okna na 2.13 i – dla porównania – na 2.12.5 z tego samego kodu, po dwa przebiegi: tryb `auto` – XWayland, akceleracja NVIDIA (DMA-BUF, Skia na CPU), `devicePixelRatio` 1,25, animacja 60,3–60,8 kl./s, najdłuższa klatka 18–19 ms, bez awarii; `VIZRS_GPU=wayland` – `devicePixelRatio` 2 (zaokrąglenie GTK 3), 60,4–60,8 kl./s, bez błędu protokołu; obie wersje identycznie, rozmiary okien bez zmian. CI trzech repo zielone (Linux, Windows, macOS, AppImage, `.deb`, instalatory). **Zrobione – wydania VizRS CG System 26.11.16, VizRS CG Artist 26.11.14, VizRS CG Playout 26.11.40 (2026-11-29).** Zostaje: po wydaniu `tauri-plugin-dialog` z `rfd` 0.18 – usunąć łatkę `[patch.crates-io]` w trzech oknach (śledzi K1) |
| **K1** | Obserwacja upstream: tauri#14684, wry#1474/#1767, tao#1104, plugins-workspace#3779 (`tauri-plugin-dialog` z `rfd` 0.18 – po wydaniu usunąć łatkę z K0) i wydania Tauri. Przegląd przy każdym wydaniu Tauri, ślad w tej tabeli | – | jest wydany Tauri (stabilny albo beta) z GTK 4 i WebKitGTK 6.0 | trwa |
| **K2** | Pomiar na prototypie z wydanym Tauri GTK 4 (gałąź, bez wydania): skala 100/125/150 % na KDE i GNOME Wayland, NVIDIA i Intel/AMD, DMA-BUF, przezroczyste `/output`, podgląd GStreamer okna panelu, pisownia `pl_PL`, zasobnik i skróty globalne | K1 | tabela wyników w tym planie; decyzja „idziemy / czekamy” | – |
| **K3** | Kod: moduły wspólne w CG System (`gpu.rs` – zmienne WebKitGTK 6, `scale.rs` – XWayland zbędny, jeśli K2 to potwierdzi; `window.rs` – API `webkit6`), potem `sync-cg.sh` w Artist i `sync-ui.sh` w CG Playout | K2 „idziemy”, D1 | bramki trzech okien zielone lokalnie | – |
| **K4** | Paczki i CI: akcja `webkit-deps` (`libgtk-4-dev`, `libwebkitgtk-6.0-dev`), obraz bazowy AppImage i `.deb`/`.rpm` (zależności), xvfb w testach okien, `check-appimage.sh` (GStreamer) | K3, D4 | CI trzech repo zielone, AppImage uruchomiony na najstarszej wspieranej dystrybucji | – |
| **K5** | Wydanie razem: trzy wydania tego samego dnia, CHANGELOG z nową minimalną dystrybucją, w centrum `ZGODNOSC.md` i README (wymagania Linux) | K4 | wydania i wiersze zgodności | – |

## 7. Ryzyka

- **Brak daty upstream.** GTK 4 może przyjść dopiero z Tauri 3 (zmiany API poza GTK). Wtedy K3 obejmie też migrację Tauri 2 → 3 i trzeba ją rozpisać osobno.
- **Skala ułamkowa może się nie poprawić** (WebKit #271714). Wtedy zostaje obejście z `scale.rs`, a GTK 4 daje głównie zapas na przyszłość.
- **Starsze dystrybucje** wypadną (D4) – stanowiska na Ubuntu 22.04 zostaną przy ostatnim wydaniu z GTK 3 albo przy przeglądarce.
- **NVIDIA i sterowniki** – obejścia z `gpu.rs` trzeba sprawdzić od nowa na WebKitGTK 6 (K2).
- **GStreamer w AppImage okna panelu** – wtyczki i obraz bazowy zmieniają się razem z D4.

## 8. Najbliższy krok

> **Wyjątek od D1 (decyzja użytkownika 2026-11-29):** K0 bierze `tauri-plugin-dialog` z niescalonego PR plugins-workspace#3779 (commit `c8de3d8`, tylko podbicie `rfd` do 0.18), bo wydana wtyczka nie łączy się z Tauri 2.13. D1 dotyczy GTK 4 (wry/tao) i zostaje bez zmian. Łatkę usuwa się, gdy wyjdzie `tauri-plugin-dialog` z `rfd` 0.18.

K0 zrobione (wydania 2026-11-29). Teraz K1 trwa w tle (`audit.yml` co tydzień i ta tabela), a K2 rusza dopiero, gdy wyjdzie Tauri z GTK 4.
