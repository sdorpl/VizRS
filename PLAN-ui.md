# PLAN – spójny interfejs całego pakietu VizRS (UI)

Stan: **wdrażany (od 2026-12-04)** – użytkownik zatwierdził kierunek z makiety (U-D1, 2026-12-04); kolejność: CG System
(źródło wyglądu) → Artist → panel CG Playout i AppManager. Wydane: VizRS CG System 26.12.5 (U1, U3, U8),
26.12.6 (U2) i 26.12.7 (U4), VizRS CG Artist 26.12.8 (U1, U3) i 26.12.9 (U4), panel VizRS CG Playout 26.12.7 (U1, U3)
i 26.12.8 (U4), VizRS AppManager 26.12.9 (U1). U0 (inwentarz, §4) zrobiony
2026-12-06; U2 (komponenty w `vizrs-ui.css`, wzorzec `/ui-kit`) – wydane w VizRS CG System 26.12.6 (2026-12-06). U4 wydane: VizRS CG System 26.12.7, VizRS CG Artist 26.12.9, VizRS CG Playout 26.12.8. U5–U7 wydane: VizRS CG System 26.12.8, VizRS CG Artist 26.12.10, VizRS CG Playout 26.12.9, VizRS AppManager 26.12.10 (2026-12-06). Zasada Z14 przed rozszerzeniem obejmowała tylko tokeny `vizrs-ui.css`, menu okien i okno „O programie”;
użytkownik (2026-12-03): spójność dotyczy **całego UI wszystkich aplikacji** – układu, nagłówków, pasków narzędzi,
kontrolek, okien dialogowych, komunikatów, typografii i ikon.

Aplikacje: VizRS CG System (strona startowa, logowanie, Trio, okno Trio), VizRS CG Artist (edytor, okno), panel VizRS
CG Playout (strony, okno), VizRS AppManager (egui). Źródło wspólnego wyglądu – `vizrs-ui.css` w CG System (kopie:
`tools/sync-cg.sh`, `panel/scripts/sync-ui.sh`), w AppManagerze – `appmanager/src/theme.rs`.

## 1. Stan dziś (przegląd 2026-12-03, zrzuty z serwerów testowych)

| # | Niezgodność | Gdzie |
|---|---|---|
| F1 | **Czcionka:** `vizrs-ui.css` wymienia Inter, ale go nie dołącza. Trio i Artist mają Intera przypadkiem (czcionki grafiki dla kanwy), strona startowa, logowanie i panel – czcionkę systemową | wszystkie strony |
| F2 | **Nagłówek aplikacji** – trzy różne układy: Trio łamie się na 2 wiersze (CLEAR ALL, język, Wyloguj w drugim), panel na 3 (lista języków rozciągnięta na całą szerokość, zegar i Wyloguj w trzecim), Artist w 1 wierszu; logo, nawigacja, kontekst (show / scena / kanał), język i konto w różnych miejscach | Trio `trio.html`, panel `index.html` + `style.css`, Artist `artist.html` |
| F3 | **Status połączenia** – Trio: pigułka w nagłówku, Artist: prawy dolny róg paska stanu, panel: kilka pigułek w nagłówku | j.w. |
| F4 | **Kontrolki rysowane lokalnie** mimo wspólnego pliku: Trio (234 wiersze `<style>`) na nowo definiuje przyciski, pola, listy, panele, zakładki, toast; Artist (320 wierszy `<style>` + `ui.css`) – menu kontekstowe, panele, paski; panel – 516 wierszy `style.css`. `ui.css` (panele, pasek stanu, ikony) mają tylko Trio i Artist | CG System, Artist, Playout |
| F5 | **Pasek narzędzi** – w Artist przyciski bez obramowania (Eksport, Paczka, Import), w Trio i panelu z obramowaniem | Artist |
| F6 | **Komunikaty (toast), okna potwierdzeń, menu kontekstowe** – osobna implementacja w każdej aplikacji (Artist `core.js`, Trio, panel `toast()`/`dialog()`); w przeglądarce Artist i Trio używają `confirm()`, panel – własnego okna | wszystkie |
| F7 | **Strona startowa CG System** – wygląd dokumentu bez nagłówka aplikacji i bez wspólnej nawigacji do Trio / Artist / Wyjścia | `source/web/index.html` |
| F8 | **AppManager (egui)** – barwy z tokenów, ale kształt przycisków, kart i pigułek oraz czcionka niezależne od stron; nie sprawdzony zrzutem (egui wymaga OpenGL, brak na wirtualnym ekranie) | `appmanager/src/theme.rs`, `ui.rs` |

## 2. Decyzje (propozycja)

| # | Decyzja | Dlaczego |
|---|---|---|
| U-D1 | **Wzorzec wyglądu (zatwierdzony 2026-12-04, makieta `/tmp/uimock`):** gęsty styl narzędzi operatorskich Trio / Artist (małe paski, panele z nagłówkiem wersalikami) dla nagłówka, pasków i paneli; formularze, tabele, karty i okna dialogowe – z panelu Playout (najpełniejsze) | operator pracuje na wszystkich trzech naraz |
| U-D2 | **Jedno źródło komponentów:** każda kontrolka wspólna (przycisk: zwykły / główny / niebezpieczny / ikona / paska narzędzi; pole, lista, przełącznik, zakładki, nagłówek sekcji, panel, karta, pigułka stanu, toast, okno dialogowe, menu kontekstowe, tabela, pusty stan, pasek stanu) ma klasę w `vizrs-ui.css`; aplikacja nie definiuje jej na nowo, najwyżej układ (siatkę) i treść | dziś trzy różne przyciski i toasty |
| U-D3 | **Wspólna powłoka:** nagłówek `.appbar` w jednym wierszu – logo i nazwa aplikacji, nawigacja / kontekst, status połączenia (jedna pigułka, szczegóły w podpowiedzi), po prawej akcje, język (zwarta lista) i konto; przy wąskim oknie nadmiar trafia do menu „⋯”, bez łamania na wiersze. Pasek stanu na dole tam, gdzie są skróty (Trio, Artist) | F2, F3 |
| U-D4 | **Inter dołączony do pakietu** (woff2 latin + latin-ext, licencja OFL w `THIRD-PARTY.md`) i ładowany przez `vizrs-ui.css`; AppManager – ta sama czcionka w egui | F1, F8 |
| U-D5 | **Bramka spójności:** strona-wzorzec `/ui-kit` w CG System (galeria komponentów) i test, który odrzuca lokalne reguły dla wspólnych selektorów w CSS aplikacji (lista w skrypcie) oraz robi zrzuty komponentów do porównania | inaczej różnice wrócą |
| U-D6 | **Zasada Z14 rozszerzona** (CG System blok B → `tools/sync-zasady.sh`): cały UI z komponentów `vizrs-ui.css`; nowy wspólny element – najpierw w CG System, w pozostałych aplikacjach w tym samym cyklu; odstępstwo – w DOKUMENTACJI aplikacji z powodem | zasada musi mówić to, co użytkownik ma na myśli |

## 3. Punkty

| Punkt | Zakres | Wymaga | Stan |
|---|---|---|---|
| U0 | Inwentarz: każdy ekran i kontrolka czterech aplikacji (tabela komponent × aplikacja, zrzuty PL i EN), lista lokalnych reguł do usunięcia | – | zrobione (2026-12-06) – §4; zrzuty poza repo (narzędzie: `/ui-kit` i `tests/e2e/ui-kit.js` CG System z katalogiem na zrzuty) |
| U1 | Inter w `vizrs-ui.css` (`@font-face` na wbudowanych `/fonts/inter-*.woff2`), kopie w Artist i panelu; egui – `theme.rs` | U-D4 | zrobione – CG System 26.12.5 i Artist 26.12.8 (2026-12-04); CG Playout 26.12.7 – pliki Intera wbudowane w `vizrs-live` pod `/fonts/` (kopia `panel/scripts/sync-ui.sh`; znacznik 26.12.6 bez wydania); AppManager 26.12.9 – te same pliki rozpakowane do TTF (`appmanager/tools/sync-cg.sh`, sumy źródeł w `assets/fonts/SOURCES.sha256`) |
| U2 | Komponenty w `vizrs-ui.css` wg U-D2 + strona `/ui-kit` w CG System | U-D1, U-D2 | zrobione – VizRS CG System 26.12.6 (2026-12-06): nowe `.seg-group`, `input.switch`, `.ctxmenu`, `.led`, `button.danger.solid`, `.sec` poza formularzem; z `ui.css` do rdzenia – `.tb`, `.list .item`, `.statusbar`, `kbd`, `.topbar nav`, okna pytań `dialogs.js` (`.dlg-*`), `.toast.err`; galeria `/ui-kit` (tylko `vizrs-ui.css`, PL/EN, test `tests/e2e/ui-kit.js`). Artist i panel dostają je z kopią rdzenia przy U4 |
| U3 | Nagłówek w jednym wierszu (`.topbar` w `vizrs-ui.css`: bez łamania, zwarte listy, akcje bez ramki, logo `--logo` z ikoną aplikacji) + pasek stanu; strona startowa i logowanie CG System, Trio, Artist, panel | U-D3 | zrobione w stronach – CG System 26.12.5 (Trio: paczki i kopie show w menu ▾ Show; strona startowa z nagłówkiem) i Artist 26.12.8 (pigułka stanu w nagłówku), sprawdzone przy 1280 i 1440 px; panel – jedna pigułka stanu, logo `/icon.svg`, zwarty wybór języka, zegar i konto w jednym wierszu (1024–1440 px; telefon – szuflada ☰) – CG Playout 26.12.7; nagłówek okna AppManagera (egui) – w U6 |
| U4 | Usunięcie lokalnych definicji kontrolek: Trio `trio.html`, Artist `artist.html` / `ui.css` / `native.css`, panel `style.css` – zostaje tylko układ | U2 | zrobione – VizRS CG System 26.12.7, VizRS CG Artist 26.12.9, VizRS CG Playout 26.12.8 (2026-12-06): Trio i strona startowa (`.led`, `.seg-group`, `.tb`, `.ctxmenu`, okno ⚙ Stan jako `.overlay .dialog`, `.statusbar`; edytor tickera przez `dialogs.js`); panel (`.sec`, `.led`, `.tabs`); Artist (`.ctxmenu`, zakładki `.seg-group`, narzędzia widoku `.tb`, nagłówki `.sec`; w przeglądarce okna pakietu zamiast `alert`/`confirm`/`prompt`); zostają: w panelu `.picks`, w Artist `.chip` (wyjątek); `button.big` panelu i barwy komend Trio – od U5 rdzeniowe `button.cmd` |
| U5 | Wspólne toast, okno potwierdzenia (zamiast `confirm()` w przeglądarce) i menu kontekstowe – moduł JS w CG System (kopie jak `dom.js`) | U2 | zrobione – VizRS CG System 26.12.8, VizRS CG Artist 26.12.10, VizRS CG Playout 26.12.9 (2026-12-06): `toast.js` i `menu.js` w CG System (Trio, `/ui-kit`), kopie w Artist (`tools/sync-cg.sh`: komunikaty, menu kanwy, drzewa i osi czasu) i panelu (`panel/scripts/sync-ui.sh`: komunikaty; okna `dialog()` panelu już z rdzenia); okna pytań – `dialogs.js` od U2/U4. Przed U7: warianty komend emisji w rdzeniu – `button.cmd` (`.take`, `.cont`, `.out`, `.update`, `.arm`, `.go`, `.stop`, `.stop.confirm`) w Trio i panelu, na `/ui-kit` |
| U6 | AppManager: przyciski, karty, pigułki, nagłówek jak `.appbar` w `ui.rs` / `theme.rs` | U1, U2 | zrobione – VizRS AppManager 26.12.10 (2026-12-06): komponenty w `theme.rs` (`button`, `button_acc`, `pill` z `Tone` jak `.pill.ok/warn/bad/info` z kropką, `sec`, `panel`, `note`, `topbar` + `brand`, `statusbar` + `kbd`), `ui.rs` bez własnych barw kontrolek; czcionki zapasowe egui ze strzałkami i 🌐 (cecha `monochrome_emoji_fonts`) |
| U7 | Bramka spójności (U-D5) w CI każdej aplikacji | U2–U4 | zrobione – VizRS CG System 26.12.8, VizRS CG Artist 26.12.10, VizRS CG Playout 26.12.9 (2026-12-06): `tools/ui-gate.mjs` w CG System (test `tests/ui-gate.mjs`), kopie w Artist (`tools/sync-cg.sh`) i panelu (`panel/scripts/sync-ui.sh`), krok w CI trzech repozytoriów; wyjątki z powodem `/* ui-wyjatek: … */` (Trio – nagłówek i panele na telefonie, pole notatki rundownu; Artist – zadokowane panele, siatka kotwicy; panel – ramka nieudanego sprawdzenia), zamrożone `/artist` – `ui-wyjatek-plik`; AppManager – kontrolki tylko z `theme.rs` (bez CSS) |
| U8 | Z14 w ZASADY.md i bloku B (U-D6) | U-D6 | zrobione – CG System 26.12.5 (blok B), kopie: Artist 26.12.8, CG Playout (commit przed 26.12.6), centrum (`ZASADY.md` Z14) |

## 4. Inwentarz (U0, 2026-12-06)

Źródło: reguły CSS stron policzone skryptem (selektor reguły → komponent; `@media` liczone osobno), kod JS komunikatów,
okien i menu, zrzuty `/ui-kit`, Trio i strony startowej (PL, EN, 1440 px i 390 px). Stan: CG System `main` po U2,
Artist 26.12.8, panel CG Playout 26.12.7, AppManager 26.12.9.

### 4.1 Komponent × aplikacja

„rdzeń” – klasa z `vizrs-ui.css`; „własny” – aplikacja rysuje kontrolkę po swojemu (do usunięcia w U4 / U5 / U6);
liczba w nawiasie – reguły CSS aplikacji dla tego komponentu (z układem włącznie).

| Komponent | Trio (CG System) | Strona startowa, logowanie | Artist | Panel CG Playout | AppManager (egui) |
|---|---|---|---|---|---|
| Nagłówek aplikacji | rdzeń `.topbar` (5) | rdzeń | rdzeń (1) | rdzeń + szuflada ☰ (6) | własny (`ui.rs`, U6) |
| Przycisk zwykły / główny / niebezpieczny | rdzeń; komendy TAKE…ARM własne `#ctl` (21) | rdzeń (2) | rdzeń + własne w panelach (28) | rdzeń; `button.big` + `.on/.off/.arm` własne (21) | własny `primary()`, `secondary()` |
| Przycisk ikony | rdzeń + szerszy w `ui.css` | – | rdzeń + `ui.css`; `.agrid`, `.kj` własne | rdzeń | – |
| Pasek narzędzi | `.rtb` własny (3) | – | `.tb` (rdzeń od U2) + `#vTools`, `#alignBar` własne | brak paska; `.bar` | – |
| Pola, listy wyboru | rdzeń + `ui.css` (szerokość naturalna); własne rozmiary (13) | rdzeń | własne w panelach właściwości (18) | rdzeń; szerokości w widokach (30) | egui |
| Segmenty | `.segm` własny (etykiety + radio) | – | `.segb`, `.ptabs` własne | `.picks`, `.tabs-ch` własne | – |
| Przełącznik | pole wyboru | – | pole wyboru | pole wyboru | egui checkbox |
| Zakładki | rdzeń `.tabs` + własny wariant w nagłówku panelu | – | `.ptabs` własne | rdzeń `.tabs` | – |
| Nagłówek sekcji | `#sysBox h4` własny (= `.sec`) | `h2` własny | `.vpop h4`, `#ctxMenu .h4` własne | rdzeń `.form .sec`; `h3`/`h4` w kartach (6) | `section_title()` |
| Panel | rdzeń + gęsty nagłówek w `ui.css` | `.card` własna na starcie (3) | rdzeń, dok bez zaokrągleń (2) | rdzeń (12, układ) | karty `card_ui()` |
| Lista (wiersze) | `.list .item` (rdzeń od U2) + siatki (18) | – | `#tree .item` (8) | tabele | – |
| Tabela | `#sysBox table` własna | `table` własna na starcie (3) | `.ftable`, `.dktable` (1) | rdzeń + `.tw.stack` na telefonie (15) | – |
| Karta | – | `.card` własna | – | rdzeń `.cards .mc` + `.card` okna pozycji | `card_ui()` |
| Pigułka stanu | rdzeń; `.dot` własne (5) | – | rdzeń + `.pill.fld` (1) | rdzeń; `.dot.r/.y` własne (6) | `pill()` własna |
| Dioda stanu | `.dot.on/.cue` | – | – | `.dot.r/.y` | – |
| Komunikat (toast) | `trio/core.js` `toast()` + `.toast.err` | – | `editor/core.js` `toast()` + `.err` | `core.js` `toast()` + `.bad` | – |
| Okno dialogowe | `dialogs.js` (`.dlg-*`); ⚙ Stan `#sysModal` własny (11) | – | okna systemowe (Tauri) / `confirm()` w przeglądarce (`native.js`) | `core.js` `dialog()` na `.overlay/.dialog` (10) | `about_ui()` (egui) |
| Pytanie zamiast `confirm()` | `dialogs.js`; `confirm()` w `ticker-items.js` (wspólny z Artist) | – | `confirm()` w `native.js` i `ticker-items.js` | `confirmDlg()` | – |
| Menu kontekstowe | systemowe w oknie (`native.js`), `#wrMenu` własne (6) | – | `#ctxMenu` własne (5) | brak | – |
| Pusty stan | rdzeń `.empty` | – | `.empty` nadpisany (1) | rdzeń + `.empty-bar` (1) | – |
| Pasek stanu | `.statusbar` (rdzeń od U2); `.keys` własny | – | `.statusbar` | – | stopka egui |

Reguły CSS stron (wszystkie / dotyczące komponentów wspólnych): Trio `trio.html` 206 / 97, `ui.css` (Trio i Artist)
po U2 26 / 13 (przed U2 58 / 44), strona startowa 22 / 11, logowanie 14 / 5, Artist `artist.html` 315 / 67, `native.css` 17 / 3,
panel `style.css` 454 / 112.

### 4.2 Do usunięcia albo zamiany (U4, U5, U6)

| Aplikacja | Plik | Co | Zamiana |
|---|---|---|---|
| CG System | `trio.html` | `.segm`, `.dot` (`.on`, `.cue`), `.rtb`, `#wrMenu`, `#sysModal` / `#sysBox` (okno i `h4`), `.keys` | `.seg-group`, `.led`, `.tb`, `.ctxmenu`, `.overlay .dialog` + `.sec`, `.statusbar` |
| CG System | `index.html` | `.card`, `h2`, `table`/`td` | `.cards .mc` albo `.panel`, `.sec`, `table` z rdzenia |
| CG System | `ticker-items.js` | `confirm()` przy usuwaniu grupy (kopia w Artist) | `ask()` z `dialogs.js` |
| Artist | `artist.html` | `#ctxMenu`, `.segb`, `.ptabs`, `#vTools button.on`, `.vpop h4`, `.empty`, `.chip` | `.ctxmenu`, `.seg-group`, `.tabs` / `.seg-group`, `.tb button.on`, `.sec`, rdzeń `.empty`, `.pill` |
| Artist | `editor/core.js`, `native.js` | własny `toast()`, `confirm()` w przeglądarce | moduł toast (U5), `dialogs.js` (dołączyć do `tools/sync-cg.sh`) |
| Panel | `style.css` | `.dot.r/.y`, `.picks`, `.tabs-ch`, `button.big.on/.off/.arm`, `.card h3`, `[data-rules] h3`, `.rule-card h4` | `.led`, `.seg-group` / `.list`, `.seg-group`, warianty przycisku komend w rdzeniu (do ustalenia w U4), `.sec` |
| Panel | `core.js` | `toast()`, `dialog()` | wspólny moduł (U5); wygląd już z rdzenia |
| AppManager | `ui.rs` | `primary()`, `secondary()`, `pill()`, `section_title()`, `card_ui()`, nagłówek | odwzorowanie `button.acc`, `button`, `.pill`, `.sec`, `.panel`, `.topbar` w egui (U6) |

Zostają (układ i treść, nie kontrolki): siatki stanowiska Trio i doku Artist, kanwa, oś czasu, monitory, podgląd, mozaika,
kalendarz, EPG, edytory reguł i komend panelu, układ telefonu.

### 4.3 Uwagi z przeglądu

- **Nazwy klas**: `.seg` i `.menu` są już używane w Artist (segmenty osi czasu, komentarze), więc
  nowe klasy rdzenia to `.seg-group` i `.ctxmenu`; `.dot` zostaje lokalne do U4 (w Artist `button.dot` to znacznik
  zakładki), w rdzeniu – `.led`.
- **Przekład:** rdzeń `i18n.js` pomijał cały `<textarea>` razem z atrybutem `placeholder` – podpowiedzi w polach
  wielowierszowych zostawały po polsku. Poprawione w VizRS CG System 26.12.7 (atrybuty tłumaczone, treść nie; kopie
  w VizRS CG Artist 26.12.9 i VizRS CG Playout 26.12.8).
- **Natywne kontrolki przeglądarki** (`input[type=file]` „Choose File”, systemowe listy) mówią językiem systemu – bez zmian.
- Panel nie ma menu kontekstowego ani paska narzędzi; Trio i Artist w oknie natywnym używają menu systemowego (`native.js`)
  – `.ctxmenu` jest dla przeglądarki i menu ▾.

Każdy punkt to osobny cykl z wydaniami wszystkich dotkniętych aplikacji i wierszem w `ZGODNOSC.md`. Zmiana wyglądu
nie zmienia styków (`STYKI.md`) ani `/output` – grafika i jej czcionki zostają bez zmian.
