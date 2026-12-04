# PLAN – spójny interfejs całego pakietu VizRS (UI)

Stan: **wdrażany (od 2026-12-04)** – użytkownik zatwierdził kierunek z makiety (U-D1, 2026-12-04); kolejność: CG System
(źródło wyglądu) → Artist → panel CG Playout i AppManager. Wydane: VizRS CG System 26.12.5, VizRS CG Artist 26.12.8
(U1, U3, U8), panel VizRS CG Playout 26.12.7 (U1, U3), VizRS AppManager 26.12.9 (U1). Następne: U0, U2, U4–U7. Zasada Z14 przed rozszerzeniem obejmowała tylko tokeny `vizrs-ui.css`, menu okien i okno „O programie”;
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
| U0 | Inwentarz: każdy ekran i kontrolka czterech aplikacji (tabela komponent × aplikacja, zrzuty PL i EN), lista lokalnych reguł do usunięcia | – | propozycja |
| U1 | Inter w `vizrs-ui.css` (`@font-face` na wbudowanych `/fonts/inter-*.woff2`), kopie w Artist i panelu; egui – `theme.rs` | U-D4 | zrobione – CG System 26.12.5 i Artist 26.12.8 (2026-12-04); CG Playout 26.12.7 – pliki Intera wbudowane w `vizrs-live` pod `/fonts/` (kopia `panel/scripts/sync-ui.sh`; znacznik 26.12.6 bez wydania); AppManager 26.12.9 – te same pliki rozpakowane do TTF (`appmanager/tools/sync-cg.sh`, sumy źródeł w `assets/fonts/SOURCES.sha256`) |
| U2 | Komponenty w `vizrs-ui.css` wg U-D2 + strona `/ui-kit` w CG System | U-D1, U-D2 | propozycja |
| U3 | Nagłówek w jednym wierszu (`.topbar` w `vizrs-ui.css`: bez łamania, zwarte listy, akcje bez ramki, logo `--logo` z ikoną aplikacji) + pasek stanu; strona startowa i logowanie CG System, Trio, Artist, panel | U-D3 | zrobione w stronach – CG System 26.12.5 (Trio: paczki i kopie show w menu ▾ Show; strona startowa z nagłówkiem) i Artist 26.12.8 (pigułka stanu w nagłówku), sprawdzone przy 1280 i 1440 px; panel – jedna pigułka stanu, logo `/icon.svg`, zwarty wybór języka, zegar i konto w jednym wierszu (1024–1440 px; telefon – szuflada ☰) – CG Playout 26.12.7; nagłówek okna AppManagera (egui) – w U6 |
| U4 | Usunięcie lokalnych definicji kontrolek: Trio `trio.html`, Artist `artist.html` / `ui.css` / `native.css`, panel `style.css` – zostaje tylko układ | U2 | propozycja |
| U5 | Wspólne toast, okno potwierdzenia (zamiast `confirm()` w przeglądarce) i menu kontekstowe – moduł JS w CG System (kopie jak `dom.js`) | U2 | propozycja |
| U6 | AppManager: przyciski, karty, pigułki, nagłówek jak `.appbar` w `ui.rs` / `theme.rs` | U1, U2 | propozycja |
| U7 | Bramka spójności (U-D5) w CI każdej aplikacji | U2–U4 | propozycja |
| U8 | Z14 w ZASADY.md i bloku B (U-D6) | U-D6 | zrobione – CG System 26.12.5 (blok B), kopie: Artist 26.12.8, CG Playout (commit przed 26.12.6), centrum (`ZASADY.md` Z14) |

Każdy punkt to osobny cykl z wydaniami wszystkich dotkniętych aplikacji i wierszem w `ZGODNOSC.md`. Zmiana wyglądu
nie zmienia styków (`STYKI.md`) ani `/output` – grafika i jej czcionki zostają bez zmian.
