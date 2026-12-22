# VizRS – centrum pakietu (hub i wiki)

<!-- pakiet:bloki A C D -->

Repozytorium dokumentacji całego pakietu VizRS: opis aplikacji (README), styki (`STYKI.md`), zgodność wydań (`ZGODNOSC.md`), zasady pakietu (`ZASADY.md`), plany pakietu (`PLAN-*.md`). Jedyny kod: **VizRS AppManager** (`appmanager/`, egui) – launcher aplikacji natywnych pakietu (`PLAN-appmanager.md`); kodu pozostałych aplikacji tu nie ma.

<!-- pakiet:A – blok wspólny pakietu VizRS; źródło: VizRS CG System/CLAUDE.md, kopie: tools/sync-zasady.sh (nie edytuj w kopii) -->
Język pracy z użytkownikiem, dokumentacji dla programistów, komentarzy, komunikatów i UI: **polski** – pisz zgodnie z otoczeniem; **commity i `CHANGELOG.md` – po angielsku** (wpisy do 26.12.x zostają po polsku; zmiany przed wydaniem – sekcja `## Unreleased`). Jedyny wyjątek: sidecar VizRS CG Playout (`src/` w korzeniu tamtego repo) – kod, komentarze i logi po angielsku; jego dokumentacja i panel – po polsku. **UI jest wielojęzyczne**: tekst UI (strony i okna) piszesz po polsku (język źródłowy), a przekład trafia do każdego słownika aplikacji `i18n-<język>.js` w tym samym commicie (rdzeń `i18n.js`, okna – `lang.rs`; bramka `i18n-check.sh`; sdorpl/VizRS `PLAN-i18n.md`); nazwy i treść użytkownika w UI – w `translate="no"`. **Instrukcje użytkownika są dwujęzyczne, domyślnie po angielsku**: `README.md` i instrukcje dla użytkownika (`docs/GUIDE*.md`, `QUICK_START.txt`) piszesz po angielsku (źródło; GitHub domyślnie pokazuje angielski), a przekład polski leży obok (`README.pl.md`, `docs/INSTRUKCJA*.md`, `SZYBKI_START.txt`; przełącznik języka w pierwszym wierszu obu plików) ze znacznikiem `translation-source` i zmienia się w tym samym commicie co źródło (bramka `tools/check-translations.sh`, w CI przez `tools/check-docs.sh`; zmiana źródła, która przekładu nie dotyczy – `tools/check-translations.sh --stamp <przekład>`). Dokumentacja dla programistów (DOKUMENTACJA, API, RUNBOOK, STATUS, LUKI, plany, zasady) – tylko po polsku.

## Pakiet VizRS

To repo jest częścią pakietu **VizRS**. **Centrum projektu (hub i wiki): [sdorpl/VizRS](https://github.com/sdorpl/VizRS)** (lokalnie `../VizRS`) – opis pakietu i każdej aplikacji, styki (`STYKI.md`), zgodność wydań (`ZGODNOSC.md`), stos, porty i spis całej dokumentacji. Co dotyczy więcej niż jednej aplikacji, opisuj tam; szczegóły aplikacji – w jej repozytorium.

| Aplikacja (katalog obok, `../`) | Rola | Dostawca styku |
|---|---|---|
| **VizRS CG System** (`VizRS CG System`) | silnik grafiki: Trio, wyjście `/output`, TCP 6100, HTTP/SSE, `vizrs-render`; źródło wspólnego kodu i zasad pakietu | protokół VizRS, `/output`, `vizrs-render`, format show i `.cgpack` (`docs/API.md`) |
| **VizRS CG Artist** (`VizRS CG Artist`) | edytor scen i animacji (Tauri 2) | – (klient CG System) |
| **VizRS CG Playout** (`VizRS CG Playout`) | sidecar grafiki i live ingest obok ErsatzTV; panel kanału nad ErsatzTV legacy (`panel/`, dawny VizRS Live): VizRS Bridge, natywny klient panelu; stos compose | Live API `:7700`, API panelu i most `/vizrs-bridge/*` (`docs/API.md`) |

VizRS Live (panel, most, okno) połączono 2026-11-15 z VizRS CG Playout w jeden produkt **„VizRS CG Playout”** z jedną wersją i jednym wydaniem (decyzja D1, plan: sdorpl/VizRS §3); repo `sdorpl/VizRS-Live-Playout` przechodzi do archiwum.

Zgodność – wszystkie aplikacje w bieżących wersjach działają razem:
- **Aplikacje rozmawiają tylko przez styki** z `STYKI.md` (TCP 6100, HTTP/SSE, `/output`, `vizrs-render`, format show i `.cgpack`, Live API, API panelu, most) – bez czytania plików, baz i katalogów danych sąsiada.
- **Styk zmienia się po obu stronach w tym samym cyklu.** Opis styku jest u dostawcy; klient opisuje tylko, jak z niego korzysta.
- **Starsza wersja sąsiada nie psuje aplikacji ani emisji** – brak nowego pola lub ścieżki to „niedostępne w tej wersji”, nie błąd.
- **Wydania razem:** przed wydaniem sprawdź z bieżącymi wersjami sąsiadów; zmianę wymagającą nowszego sąsiada odnotuj w `CHANGELOG.md` z minimalną wersją.
- **Po wydaniu – centrum projektu (tylko przy wydaniu):** w sdorpl/VizRS wiersz w `ZGODNOSC.md` (wersja, data, pliki, nowe minimalne wersje sąsiadów); zmiana funkcji albo styku – także README (§1–§2, z przekładem `README.pl.md`) i `STYKI.md`; nowy dokument – wiersz w spisie dokumentacji README. Stanu planów aplikacji centrum nie powtarza (README §9 odsyła do `docs/STATUS.md` aplikacji) – zmiana stanu punktu nie wymaga commitu w centrum.
- **Plan w innym repo:** wdrożenie punktu planu, który leży w sąsiednim repozytorium (np. A1 Artist w CG System, renderer natywny w CG System i CG Playout), aktualizuje stan tego planu w tym samym cyklu – commit w repo planu, nie tylko w repo kodu.
<!-- /pakiet:A -->

<!-- tylko-claude -->
## Zacznij każdą sesję tutaj

- Przeczytaj README §9 „Stan prac i plany” (odsyłacze do `docs/STATUS.md` aplikacji), `ZGODNOSC.md` (bieżące wersje), `git log -5 --format='%h %s'` i `git status`. Opis pakietu – README §1–§8, styki – `STYKI.md`, zasady w jednym miejscu – `ZASADY.md`.
- **Czytaj zakres, nie całe pliki:** README (40 KB) i `STYKI.md` (32 KB) – najpierw `grep -n '^#'`, potem właściwy § (`offset`/`limit`).
- **Fakty z repozytoriów aplikacji** (`../VizRS CG System`, `../VizRS CG Artist`, `../VizRS CG Playout`): wersje, porty, nazwy plików i stany planów sprawdzaj tam i w wydaniach GitHuba, nie z pamięci.
- **Najpierw graf:** styki i zależności – `/graphify query "<pytanie>" --graph "../graphify-vizrs/pakiet/graphify-out/graph.json"`; graf to skrót, nie źródło prawdy.
<!-- /tylko-claude -->

## Niepodważalne zasady

### Wspólne dla pakietu

Zasady kodu aplikacji (blok B) są w `CLAUDE.md` każdej aplikacji i w skrócie w `ZASADY.md` §2; centrum ich nie kopiuje (`<!-- pakiet:bloki A C D -->` – `tools/sync-zasady.sh` kopiuje tu tylko bloki A, C, D). Tutaj obowiązuje z nich: **gdzie co opisywać** (cały pakiet – tu, szczegół aplikacji – odnośnik do jej repo), **produkcji i danych użytkownika nie ruszaj bez prośby**, **licencja MIT**.

### Tego repozytorium

- **Co tu, a co w aplikacji:** tu tylko to, co dotyczy więcej niż jednej aplikacji; szczegół jednej aplikacji – odnośnik do jej repozytorium (README „Jak utrzymywać to repozytorium”).
- **Fakty z kodu:** wersje, porty, nazwy plików i stany planów sprawdzaj w repozytoriach aplikacji i w `gh release` przed wpisaniem; `ZGODNOSC.md` – wiersz po każdym wydaniu, data „Stan na” = data ostatniego wydania.
- **Zasady pakietu zmieniają się w VizRS CG System** (bloki `pakiet:*`, `tools/sync-zasady.sh`); tutaj – kopia przez `tools/sync-zasady.sh` i opis w `ZASADY.md`. `tools/check-docs.sh` tu nie dotyczy (repo bez wersji i CHANGELOG); przekład `README.pl.md` pilnuje `tools/check-translations.sh`.
- **CI tylko dla `appmanager/`** (`.github/workflows/appmanager.yml`: fmt, clippy, testy, budowa na trzech systemach; wydanie – znacznik `appmanager-v<wersja>` = `version` w `appmanager/Cargo.toml`, `appmanager-release.yml` z bramką CI, potem wiersz w `ZGODNOSC.md`); poza nim przed commitem `tools/sync-zasady.sh --check` i `tools/check-translations.sh` lokalnie.
- **AppManager:** osobny workspace z `Cargo.lock`, zależności tylko z nagłówka `appmanager/Cargo.toml` (nowa – decyzja użytkownika); barwy w `src/theme.rs` to kopia tokenów `vizrs-ui.css` z CG System – zmiana tam = zmiana tu; nazwy paczek w `src/catalog.rs` – zmiana nazwy paczki w wydaniu aplikacji = zmiana tu w tym samym cyklu. Wielojęzyczny jak okna pakietu: tekst UI po polsku w `lang::t/tf("…")` + przekład w `appmanager/i18n/i18n-<język>.js` w tym samym commicie; `src/lang.rs` i `tools/i18n-extract.mjs` to kopie z CG System (`appmanager/tools/sync-cg.sh`, nie edytuj). Bramka: `cd appmanager && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && tools/sync-cg.sh --check && sh tools/i18n-check.sh`. Nie commituj `raporty-agy/` (surowe raporty Gemini) ani `graphify-out/`.

## Współpraca z Gemini

<!-- pakiet:C -->
Szczegóły: [docs/AGENCI.md](docs/AGENCI.md) (wspólny dla pakietu). W skrócie:

- **Claude dowodzi i jako jedyny pisze kod** (lista „Kod” niżej oraz zasady, CI, Docker, testy, skrypty, manifesty, licencje, białe listy, decyzje w planach). **Gemini** redaguje wskazane pliki z listy „Dokumentacja”, uruchamia bramkę z listy „Bramka” i streszcza wynik, streszcza długie wyjścia, przeszukuje źródła (sąsiednie repo – tylko do czytania); nie commituje.
- **Kontekst Gemini:** `agy` sam wczytuje `AGENTS.md` i `GEMINI.md` (także w `-p`; importów `@plik` nie rozwija). `AGENTS.md` to **wyciąg** z `CLAUDE.md` bez części `<!-- tylko-claude -->` (start sesji, uruchamianie, testy, commity) – generuje go `tools/sync-zasady.sh`, `--check` porównuje; zwykły plik, nie dowiązanie (Portainer GitOps odrzuca symlinki). `GEMINI.md` i `docs/AGENCI.md` – wspólne dla pakietu.
- **Wywołanie:** `PATH="$HOME/.gemini/bin:$PATH" agy-delegate [-m "Gemini Hydrogen (Medium)"] [--digest] [--mode plan] --dir . "<zlecenie>"` (albo `--tier flash|flash-lo|pro` – modele z ustawień wtyczki, dziś Gemini Helium Medium/Low/High; przełączniki `agy` – AGENCI §5). Kody: 10 limit, 11 logowanie, 12 czas, 14 brak modelu, 15 odmowa uprawnień, 3 pusta odpowiedź; na stderr `AGY_USAGE`. Tylko subskrypcja Google. `--yolo` / `--dangerously-skip-permissions` – nigdy (zgoda na cały komputer). Polityka z tego bloku zastępuje wstrzykiwaną przez wtyczkę antigravity (jej `coding_policy` – wyłączone).
- **Próg opłacalności:** zlecenie ma koszt stały (zlecenie, czekanie, przegląd) – małe i wymagające decyzji zadania rób sam. Zlecaj duże porcje tekstu przy niewielu decyzjach (proza dokumentacji, też w kilku repo naraz; przeszukanie dużych źródeł; nieustrukturyzowane logi), jedno duże zamiast wielu małych, ze streszczeniem (`--digest`). Plików przerobionych przez Gemini nie czytaj ponownie – przeglądaj diff.
- **Weryfikacja:** przed zleceniem `git status` (i `git diff`, gdy pliki mają zmiany), po – diff razem z usuniętymi wierszami. Kod 0 i „gotowe” niczego nie dowodzą; bramkę uruchom sam, w czystym stanie (`agy` potrafi połatać środowisko, żeby test przeszedł); liczby, ścieżki i stany sprawdź z kodem.
<!-- /pakiet:C -->

### Ten projekt

- **Kod (tylko Claude):** `CLAUDE.md`, `AGENTS.md`, `tools/`, `refaktor-narzedzia/`, `docs/ZASADY_CG_SYSTEM`, `.gitignore`, `appmanager/**`, `.github/`.
- **Dokumentacja (Gemini – tylko pliki wskazane w zleceniu):** `README.md`, `README.pl.md`, `STYKI.md`, `ZGODNOSC.md`, `ZASADY.md`, `PLAN-*.md`.
- **Bramka:** `tools/sync-zasady.sh --check`, `tools/check-translations.sh`; `appmanager/` – `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `tools/sync-cg.sh --check`, `sh tools/i18n-check.sh`.

<!-- tylko-claude -->
## Commity

<!-- pakiet:D -->
- Jedna spójna zmiana = jeden commit, po angielsku, tylko zielone stany (bramka z „Testy”). **Temat do ~90 znaków** – co i dlaczego (punkt planu: „K15: …”); szczegóły w treści po pustym wierszu, bez powtarzania diffu.
- Pliki dodawaj jawnie (`git add ścieżka`), nie `git add -A`. Nie commituj `target/`, plików wygenerowanych (`gen/`, `permissions/autogenerated/` Tauri, `bin/`, `obj/` mostu .NET), zrzutów, logów, dzienników automatów, plików tymczasowych, `.env` i ich kopii ani sekretów (także w danych startowych).
- Commit i push tylko na prośbę użytkownika.
<!-- /pakiet:D -->
<!-- /tylko-claude -->
