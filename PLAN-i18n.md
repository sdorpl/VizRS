# PLAN – wielojęzyczny interfejs pakietu VizRS (i18n)

Stan: **wydane (2026-11-29)** – strony i okna Tauri wszystkich trzech aplikacji obsługują dowolną liczbę języków z
wykrywaniem i wyborem ręcznym: VizRS CG System 26.11.19 (I1–I3), VizRS CG Artist 26.11.16 (I4), VizRS CG Playout
26.11.44 (I5), bramka w CI (I7). Języki: polski (źródłowy) i angielski. VizRS AppManager 26.12.1 (I6); nazwy z ErsatzTV bez przekładu także poza tabelami (I5b) – VizRS CG Playout 26.12.10. **Plan zamknięty.** Znaczniki v26.11.18, v26.11.15, v26.11.42 i v26.11.43 zostały bez wydania (testy
po polsku na CI po angielsku; język okna panelu przez pośrednika – poprawione w kolejnych wersjach).

Interfejs wszystkich aplikacji pakietu (Trio, VizRS CG Artist, panel VizRS CG Playout, okna natywne, VizRS AppManager)
jest wielojęzyczny. Dokumentacja dla programistów, komentarze, logi i komunikaty w dziennikach zostają po polsku (Z11); wyjątek: instrukcje użytkownika (README, przewodniki, szybki start) są od 2026-12-03 domyślnie po angielsku z przekładem polskim obok (`README.pl.md`, `docs/INSTRUKCJA*.md`, `SZYBKI_START.txt`, bramka `tools/check-translations.sh`), a commity i `CHANGELOG.md` – po angielsku. Grafika na antenie
(`/output`, sceny, teksty stron) to treść użytkownika i nie jest tłumaczona.

## 1. Decyzje

| # | Decyzja | Dlaczego |
|---|---|---|
| L1 | **Polski zostaje językiem źródłowym**: teksty w kodzie i HTML piszemy po polsku, a przekład to słownik `polski tekst → przekład` dla każdego języka (klucz = tekst, jak w gettext), bez kluczy symbolicznych | w pakiecie jest ok. 4 tys. tekstów UI; zamiana na klucze to przepisanie każdego widoku i ryzyko błędów w trybie polskim, który działa na antenie |
| L2 | **Po polsku nic się nie zmienia** – rdzeń tylko ustawia `<html lang>`; nie wczytuje słownika i nie obserwuje DOM | emisja nie pada przez nasz błąd (B1) |
| L3 | **Przekład DOM jest automatyczny** (w języku innym niż polski): węzły tekstowe, `title`/`placeholder`/`aria-label`/`alt`, `value` przycisków, tytuł strony, `alert`/`confirm`/`prompt`, także treść dopisywana później (`MutationObserver`). Klucze z `{nazwa}` to wzorce: `Pobieram {plik}` tłumaczy „Pobieram a.mp4” | obejmuje widoki bez zmiany ich kodu; `t()`/`tn()` tylko tam, gdzie tekst nie trafia do DOM |
| L4 | **Treść użytkownika** (nazwy stron, szablonów, plików, kanałów, pola) – w elementach z `translate="no"` | przekład wzorcem nie może zmienić nazwy, która przypadkiem równa się kluczowi |
| L5 | **Dowolna liczba języków.** Języki strony wylicza jej znacznik `<script src="/i18n.js" data-langs="pl en">`; rdzeń wczytuje tylko słownik wybranego języka (`/i18n-<kod>.js`). Kolejność wyboru: `?lang=<kod>` (zapamiętany; `?lang=auto` kasuje wybór), wybór zapamiętany w `localStorage` (`vizrs.lang`), automatycznie pierwszy z języków przeglądarki lub systemu, który strona ma. Gdy żaden nie pasuje – angielski, a bez informacji o języku – polski | nowy język to słownik i kod w `data-langs`, bez zmian w kodzie widoków |
| L6 | **Wybór ręczny**: lista `<select data-lang-select>` z pozycjami „🌐 Auto · <wykryty>” i nazwami języków w nich samych; rdzeń sam ją wypełnia i obsługuje. Jest w pasku Trio, Artist i panelu; zmiana przeładowuje stronę, a strona z niezapisanymi zmianami pyta (`beforeunload`) | jedno zachowanie w całym pakiecie, bez kodu w widokach |
| L7 | **Komunikaty serwerów** (błędy API pokazywane w UI) tłumaczy słownik strony (dokładny tekst albo wzorzec); serwer nie zmienia języka odpowiedzi | bez zmiany styków HTTP; starszy serwer nie psuje strony |
| L8 | **Okna natywne** (Trio, Artist, okno panelu) – wspólny moduł `lang.rs` (źródło: CG System `source/shell/src/`, kopie jak `gpu.rs`). Korzysta z tych samych słowników co strona aplikacji (`include_str!`). Tłumaczy menu, zasobnik, okna dialogowe, okno połączenia oraz teksty przysłane przez stronę (menu kontekstowe, pytania) według dokładnego tekstu albo wzorca. Bez nowych zależności | jeden słownik na aplikację i język, B4 |
| L9 | **Język okna**: `VIZRS_LANG` (kod albo `auto`), wybór zapisany w pliku `lang` katalogu konfiguracji pakietu (Linux `~/.config/vizrs`, Windows `%APPDATA%\VizRS`, macOS `~/Library/Application Support/VizRS`, `VIZRS_CONFIG`), potem język systemu (Linux: `LANGUAGE`/`LC_ALL`/`LC_MESSAGES`/`LANG`, macOS: `AppleLanguages`, Windows: `LocaleName`). Plik jest wspólny dla okien pakietu: jeden wybór obejmuje wszystkie okna. Wybór ręczny – menu **Widok → Język · Language**; okno przekazuje go stronie przez `?lang=`, a strona w oknie chowa wtedy swoją listę (`__vizrsShell.lang`) | menu i strona mówią tym samym językiem; plik `lang` i `VIZRS_LANG` – `STYKI.md` §9 – AppManager może przekazać język oknom |
| L10 | **Przekład masowy robi Gemini (AGY)** na wyciągu `i18n-extract.mjs missing`, ze słowniczkiem pojęć (§3); Claude przegląda wynik i odrzuca błędy znaczników `{…}` | duża porcja tekstu przy niewielu decyzjach (docs/AGENCI.md) |
| L11 | **Brak przekładu nie jest błędem w działaniu** (zostaje tekst polski), ale jest błędem bramki: `i18n-check.sh` w CI każdej aplikacji (każdy słownik ma przekład każdego tekstu z polską literą; `data-langs` stron = polski + słowniki) | nowy tekst UI wchodzi razem z przekładem we wszystkich językach |

Zasada pakietu **Z11** (blok A, VizRS CG System) zmieniona 2026-11-29: UI jest wielojęzyczne, a nowy tekst UI wchodzi w
tym samym commicie z przekładem w każdym słowniku `i18n-<język>.js`; treść użytkownika – w `translate="no"`.

## 2. Jak działa

- **Rdzeń strony** `i18n.js` (klasyczny skrypt w `<head>` przed modułami; składnia zgodna z Chromium 85). API:
  `VizRSI18n.lang`, `.langs`, `.auto`, `.detected`, `name(kod)`, `t(s, p)`, `tn(n, one, few, many, p)` (klucz z polskimi
  formami `one|few|many`, wartość z formami języka w kolejności kategorii CLDR – `Intl.PluralRules`), `set(kod|'auto')`,
  `url(href)`, `tr(text)`. Test: `source/tests/i18n.mjs` w VizRS CG System.
- **Moduł okna** `lang.rs`: `init(&[("en", include_str!(…i18n-en.js))])`, `t`, `tf`, `tr` (wzorce), `choose`,
  `with_lang(url)`, `page_script` (rdzeń i słownik wstrzyknięte do okna połączenia). Testy w module.
- **Słownik** `i18n-<kod>.js`: `VizRSI18n.add('<kod>', { … })` – ścisły JSON, klucze posortowane, białe znaki w kluczu
  zwinięte. Pusty przekład (tekst nie jest UI) jest zapisywany jako klucz = klucz.
- **Narzędzie** `i18n-extract.mjs` (kopie jak rdzeń): `missing`, `merge` (zakłada słownik nowego języka – kod z nazwy
  pliku), `check`, `unused`. Źródła: HTML, JS i Rust okien (plik podany wprost – wszystkie napisy bez modułu testów, z
  katalogu – `lang::t/tf/tr("…")` i `error(app, "…")`). Z JS: napisy i szablony, także zagnieżdżone we wstawce
  `${…}` (wstawka z HTML dzieli tekst jak znacznik), wartości obiektów `…LABELS` i pól `label` / `title` / `placeholder` /
  `hint` / `short` (też pojedyncze słowa); z HTML także `data-hint` i wersaliki. Pomija wartości CSS, nazwy plików i
  atrybuty techniczne (`class:`, `type:`…); różne wyrażenia we wstawkach dostają różne nazwy. Test:
  `source/tests/i18n-extract.mjs` (CG System). Treść użytkownika (kanwa, nazwy) – `translate="no"`, bo słownik ma też
  pojedyncze słowa.
- **Bramka** `i18n-check.sh`: CG System `source/tools/`, Artist `tools/`, CG Playout `panel/scripts/`.
- **Pliki dostępne bez logowania** (`/i18n.js`, `/i18n-<kod>.js`), bo ekran logowania też jest tłumaczony; nie ma w nich
  danych.
- **Nie ładuje się** w `/output` ani na stronach anteny (OBS, vMix, sidecar), bo nie mają tekstów UI.

**Nowy język** (np. niemiecki), w każdej aplikacji: `i18n-extract.mjs missing <ścieżka>/i18n-de.js <źródła>` →
przekład (AGY, słowniczek §3) → `merge` → `de` w `data-langs` stron → trasa pliku w serwerze, jeśli ma listę plików
(CG System `static_files.rs`, panel `routes.rs`; Artist osadza cały `web/`) → słownik w `lang::init` okna.

## 3. Słowniczek (stały dla całego pakietu)

antena / na antenie – air / on air · emisja – playout (automatyka), broadcast · wyjście – output · podgląd – preview ·
strona (Trio) – page · szablon – template · scena – scene · warstwa – layer · makro – macro · paczka `.cgpack` – package ·
pole – field · belka – lower third · pasek – ticker · oś czasu – timeline · klatka kluczowa – keyframe · kanał – channel ·
ramówka / harmonogram – schedule · blok – block · wypełniacz – filler · znak wodny – watermark · zdarzenie – event ·
dziennik emisji – as-run log · źródło – source · profil – profile · wydanie – release. Bez przekładu: nazwy produktów
(VizRS, Trio, Artist, ErsatzTV, OBS), Take / Continue / Out / Update, Rundown, Show, klawisze.

## 4. Punkty

| # | Punkt | Repo | Stan |
|---|---|---|---|
| I1 | Rdzeń `i18n.js` (wiele języków, wykrywanie, lista wyboru `data-lang-select`, liczba mnoga CLDR), test `source/tests/i18n.mjs`, narzędzie `i18n-extract.mjs` | VizRS CG System | zrobione – 26.11.19 |
| I2 | CG System – strony: Trio, strona startowa, logowanie, zamrożony `/artist`; słownik `en`, lista języków w menu Trio, pliki słowników bez logowania (`guard.rs`, `/i18n-<kod>.js`), pamięć podręczna Trio (`vizrs-trio-5`), `translate="no"` przy nazwach; zmiana Z11 | VizRS CG System | zrobione – 26.11.19 |
| I3 | CG System – okno Trio (`vizrs-shell`): `lang.rs`, menu Widok → Język, zasobnik, okno połączenia, okna błędów, menu kontekstowe strony | VizRS CG System | zrobione – 26.11.19 |
| I4a | Artist – strona: rdzeń przez `tools/sync-cg.sh`, słownik `web/i18n-en.js`, lista języków w pasku | VizRS CG Artist | zrobione – 26.11.16 |
| I4b | Artist – okno: `lang.rs`, menu Widok → Język, okno połączenia, pytania strony i okna dialogowe | VizRS CG Artist | zrobione – 26.11.16; `translate="no"` przy nazwach w drzewie sceny – od 2026-12-03 |
| I5a | CG Playout – panel: rdzeń przez `panel/scripts/sync-ui.sh`, słownik `panel/server/web/i18n-en.js`, lista języków w pasku, `translate="no"` w komórkach tabel z surowymi polami legacy | VizRS CG Playout | zrobione – 26.11.44 |
| I5b | CG Playout – okno panelu: `lang.rs`, menu Widok → Język, okno połączenia, okna błędów | VizRS CG Playout | zrobione – 26.11.44; nazwy z ErsatzTV poza `table()` (`raw()` w `core.js`, test e2e po angielsku) – 26.12.10 |
| I6 | AppManager (egui): teksty przez słownik, wybór języka, przekazanie języka oknom (`VIZRS_LANG` albo plik `lang`) | centrum (`appmanager/`) | zrobione – AppManager 26.12.1: kopia `lang.rs` i `i18n-extract.mjs` przez `appmanager/tools/sync-cg.sh` (wersja źródła w `appmanager/CG_SYSTEM`), słownik `appmanager/i18n/i18n-en.js`, lista „🌐 Auto · …” w pasku zapisuje wspólny plik `lang` (okna uruchomione później mówią tym samym językiem; `VIZRS_LANG` nie jest ustawiane, żeby nie przesłaniać wyboru w menu okna), opisy aplikacji i odnośnik do dokumentacji w języku interfejsu, bramka `appmanager/tools/i18n-check.sh` w CI |
| I7 | Bramka `i18n-check.sh` w CI każdej aplikacji (CG System `ci.yml`, Artist `ci.yml`, CG Playout `panel-ci.yml`) | wszystkie | zrobione – CG System 26.11.19, Artist 26.11.16, CG Playout 26.11.44 |
| I8 | Centrum przy wydaniu: README §2 (języki), `STYKI.md` §9 (`?lang=`, `VIZRS_LANG`, plik `lang`), `ZGODNOSC.md` | centrum | zrobione (2026-11-29) |

Znane ograniczenia: tekst sklejany w kodzie z wielu kawałków bez wzorca w słowniku zostaje po polsku (np. podpowiedź pól
Trio „id · [[…]] = …”); wzorzec może przetłumaczyć nazwę użytkownika równą kluczowi, jeśli nie ma wokół niej
`translate="no"`; przykładowe dane (pokaz, przykładowe komendy) są po polsku. Zmiana języka w menu okna przeładowuje
strony okna – strona z niezapisanymi zmianami pyta przez `beforeunload`, ale nie każdy WebView pokazuje to pytanie
(do sprawdzenia ręcznie na WebKitGTK i WKWebView).

Kolejność wydań: CG System (I1–I3) → Artist i CG Playout (kopie rdzenia i `lang.rs` z wydanego CG System) →
AppManager. Starsza wersja sąsiada nie przeszkadza: strona bez rdzenia jest po prostu po polsku, a `?lang=` w adresie
ignoruje.
