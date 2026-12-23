# Plan domknięcia zaczętych punktów

Stan: **w realizacji** – fale 1 i 3 zrobione (2026-12-23; zasobnik AppManagera z D14 czeka na wydanie), fale 2 i 4 – do zrobienia. Zbiera w jednej kolejności wszystko, co w pakiecie zaczęto i nie skończono: wydania, pomiary, otwarte punkty planów i `docs/LUKI.md` aplikacji.

**Co tu jest, a czego nie ma.** Tu jest tylko kolejność, zależności i warunek „gotowe, gdy”. Opis i stan punktu ma jedno źródło – plan albo LUKI z kolumny „Źródło”; po wykonaniu zmienia się stan tam, a tutaj punkt się skreśla (`~~D9~~` z datą i wersją). Nowych funkcji ten plan nie dodaje.

## 1. Skąd kolejność

1. **Wydania najpierw.** W `main` leżą poprawki bezpieczeństwa (`serde_json`: RUSTSEC-2026-0649, -0650, -0659) i zawartość Artist 26.12.11, która nie doszła do użytkowników. Wydany CG System 26.12.9 nie nadaje się jako `VIZRS_REF`, więc CG Playout stoi na rendererze z 26.11.13. (Stan z 2026-12-22, przed falą 1.)
2. **Pomiar przed optymalizacją.** Reszta renderera natywnego (D15) to największa praca w pakiecie; o jej zakresie ma decydować zmierzony koszt na Ampere A1, a nie szacunek z x86.
3. **Małe domknięcia przed dużymi.** D9–D14 są niezależne od pomiaru i od siebie – można je robić w dowolnej kolejności, także równolegle z falą 2.

## 2. Punkty

### Fala 1 – wydania

| # | Zakres | Repo | Źródło | Wymaga | Gotowe, gdy |
|---|---|---|---|---|---|
| ~~D1~~ | **Zrobione 2026-12-23, Artist 26.12.12.** Wydanie z zawartością znacznika 26.12.11 („Pójdzie natywnie?”, alert OUT bez stop pointu) i `serde_json` 1.0.157 | CG Artist | STATUS „Następne” 0 | commit zasad w CG System (§3) | wydanie jest na GitHubie, `tools/check-release.sh` zwraca 0 |
| ~~D2~~ | **Zrobione 2026-12-23, CG System 26.12.10.** Wydanie z `source/render/Cargo.lock` zgodnym z `vizrs-model`; CI buduje renderer z `--locked` | CG System | STATUS „Następne” 1 | – | `cargo build --locked` renderera z nowego znacznika przechodzi |
| ~~D3~~ | **Zrobione 2026-12-23, CG Playout 26.12.10.** Wydanie z `VIZRS_REF` na znacznik z D2 (dziś v26.11.13) i `serde_json` 1.0.157 w oknie panelu | CG Playout | STATUS „Następne” 1 | D2 | obraz `vizrs-cg` zbudowany dla amd64 i arm64; `vizrs-render check` na show INFO24 i R7 bez różnic względem 26.11.13 |
| ~~D4~~ | **Zrobione 2026-12-23, AppManager 26.12.11.** Wydanie AppManagera z `serde_json` 1.0.157; cotygodniowy audyt centrum | VizRS | `ZGODNOSC.md` | – | wydanie `appmanager-v*` na GitHubie, `audit.yml` zielony; wiersze D1–D4 w `ZGODNOSC.md` |

### Fala 2 – pomiar na Ampere A1

Wszystko w tej fali dotyka maszyn ze stosami produkcyjnymi, więc każdy punkt wymaga zgody użytkownika i ustalonej pory.

| # | Zakres | Repo | Źródło | Wymaga | Gotowe, gdy |
|---|---|---|---|---|---|
| **D5** | `vizrs-render bench` na A1, bez flag i z `-C target-cpu=neoverse-n1` | CG System | PLAN-native N0, PLAN-ampere-optymalizacja A1–A2 | D2 | wyniki w obu planach; crawl 1080p25 poniżej 4 ms na klatkę na jednym rdzeniu albo zapisany powód, czemu nie |
| **D6** | Strefy grafiki na s1 i s2: log `graphics zones: bounds…`, `/health` → `zones.bounds`, CPU przed i po | CG Playout | PLAN-strefy „Wdrożenie S6” pkt 3 | D3 na stosach | wynik w PLAN-strefy; plan zamknięty |
| **D7** | „Za chwilę” na nagraniu kanału: wejście i zejście belki, `end_ref: programme`, dołączenie widza w trakcie, odliczanie przy `clock_offset_seconds` | CG Playout | PLAN-za-chwile §5 | D3 | pięć przypadków z §5 sprawdzonych na kanale testowym; plan zamknięty |
| **D8** | Tryb `alpha=premultiplied`, potem test 24 h z pełnym show INFO24 | CG System, CG Playout | PLAN-ampere-optymalizacja A3–A4 | D5 | przygotowanie klatki krótsze o min. 15% (inaczej A3 odrzucone z wynikiem); procesy grafiki poniżej 0,5 OCPU przez 24 h |

### Fala 3 – małe domknięcia

| # | Zakres | Repo | Źródło | Wymaga | Gotowe, gdy |
|---|---|---|---|---|---|
| ~~D9~~ | **Zrobione 2026-12-23, Artist 26.12.12.** L5 – wskaźnik scen z ciągłym ruchem w stanie ustalonym (`blink`, pętla, tło, ticker `crawl`, wideo) | CG Artist | PLAN-lekkie-output L5, LUKI CG System #20 | decyzja P1 | scena z każdym z pięciu rodzajów ruchu jest oznaczona, statyczna – nie; plan zamknięty |
| ~~D10~~ | **Zrobione 2026-12-23, CG Playout 26.12.10.** I5b – `translate="no"` w listach z nazwami z ErsatzTV poza `table()` | CG Playout | PLAN-i18n I5b | – | test e2e panelu po angielsku: nazwy użytkownika bez zmian; PLAN-i18n zamknięty |
| ~~D11~~ | **Zrobione 2026-12-23, Artist 26.12.12.** „Zapisz serwer bez łączenia” (#12) i przywracanie kopii magazynu w oknie (#8) | CG Artist | LUKI #12, #8 | – | oba w teście okna w działaniu; punkty usunięte z LUKI |
| ~~D12~~ | **Zrobione 2026-12-23, CG System 26.12.10, Artist 26.12.12.** Zmieniony zasób o tej samej nazwie przy wysyłce: skrót pliku z serwera | CG System, CG Artist | LUKI Artist #11 | – | styk opisany w `docs/API.md` i `STYKI.md`; ze starszym serwerem Artist działa jak dziś |
| ~~D13~~ | **Zrobione 2026-12-23, Artist 26.12.12; #4 zapisane jako ograniczenie Waylanda.** Przeniesienie scen z `~/.local/share/vizrs` (#10), położenie okna na Waylandzie (#4), Flatpak (#5) | CG Artist | LUKI #10, #4, #5 | – | #10 i #5 zrobione; #4 rozwiązane albo zapisane jako ograniczenie Waylanda |
| ~~D14~~ | **Zrobione 2026-12-23: E4 – AppManager 26.12.11, E3 – `main` (26.12.12, przed wydaniem).** Ostrzeżenie o niezgodnych wersjach sąsiadów (E4), potem zasobnik (E3) | VizRS | PLAN-appmanager E3, E4 | – | test z wersją sąsiada niższą od minimalnej; zasobnik na trzech systemach w CI |

W D14 najpierw E4: dane są już w `ZGODNOSC.md` („Wymagane minimalne wersje”), a zasobnik wymagał nowej zależności (`tray-icon`, zgoda użytkownika 2026-12-23).

### Fala 4 – reszta renderera i próby ręczne

| # | Zakres | Repo | Źródło | Wymaga | Gotowe, gdy |
|---|---|---|---|---|---|
| **D15** | Reszta N3 (3D, maska ukośna, żaluzja, efekty tekstu, pętle, tło) i N4 (WebP animowane, glitch, RGB, `yuva420p`, prostokąty zmian) | CG System, potem `VIZRS_REF` w CG Playout i `vizrs-model` w CG Artist | PLAN-native N3, N4 | D5 | każdy efekt: klatki zgodne z przeglądarką do 2% pikseli i odpowiedź „natywnie” w `vizrs-model` w tym samym wydaniu |
| **D16** | Próby ręczne na czystym systemie: Artist (Windows, macOS), okno Trio, instalacja i samoaktualizacja AppManagera (Windows, macOS, `.deb`, `.rpm`) | wszystkie | LUKI Artist #13, LUKI CG System #18, PLAN-appmanager §4 | D1, D2, D4 | lista sprawdzeń z wynikiem w LUKI albo planie; znalezione błędy jako osobne punkty |

D15 dzieli się na osobne wydania. Kolejność efektów ustala lista powodów z `vizrs-render check` na scenach, które naprawdę są na antenie – najpierw to, co dziś najczęściej wysyła stronę do Chromium. Efekt, którego żadna scena nie używa, może zostać przy Chromium na stałe. Bez zmierzonego zysku `yuva420p` i prostokąty zmian się nie wdraża.

## 3. Jak zamykać falę 1

1. Commit w **CG System** (w tym bloki zasad i `tools/check-release.sh`).
2. `tools/sync-zasady.sh` w CG Artist, CG Playout i centrum – `docs/ZASADY_CG_SYSTEM` wskaże ten commit (inaczej `--check` w CI pada).
3. Commity w pozostałych repo, push, zielone CI.
4. Wydania: D2 → D3 (nowy `VIZRS_REF`); D1 i D4 niezależnie.
5. `tools/check-release.sh` w każdym repo, dopiero potem wiersze w `ZGODNOSC.md`.

Gdy GitHub znów nie przydzieli maszyny macOS (powód braku 26.12.11), najpierw ponów same nieudane zadania tego przebiegu (`gh run rerun --failed`); nowy znacznik dopiero, gdy to nie pomoże.

## 4. Decyzje użytkownika

| # | Pytanie | Rekomendacja | Blokuje |
|---|---|---|---|
| ~~P1~~ | **Rozstrzygnięte 2026-12-23: część pigułki.** Gdzie pokazać L5: osobny znaczek czy część pigułki „Pójdzie natywnie?” | część pigułki – oba mówią o koszcie sceny na kanale | D9 |
| **P2** | T3 – usunięcie `/artist` z serwera (3.0) | usunąć w 3.0; VizRS CG Artist zastępuje go od 0.3.0 | – |
| **P3** | Podpis paczek (Apple Developer ID, Authenticode) – LUKI CG System #19, Artist #13 | rozstrzygnąć po D16: to stały koszt, a potrzebny głównie przy instalacjach poza własnymi stanowiskami | – |
| **P4** | Ruch belek: ustawianie w Trio (A3), nazwany stos (B5) | nie robić, dopóki operator tego nie zgłosi; reguły ustawia się w Artist | – |
| **P5** | Atomowy import (`POST /api/import`, PLAN-przenoszenie P5) | nie robić; wymaga drugiej implementacji reguł w Ruście | – |
| **P6** | Zewnętrzne źródło tickera (T5.2) | nie robić; `/api/ticker` z zewnętrznego skryptu wystarcza | – |
| **P7** | Relay i kanały (PLAN-natywne-i-serwer N4.4, N5) | zamknąć jako „nie robimy”, jeśli nie ma wyjścia przez internet do OBS | – |

Odpowiedź „nie” też zamyka punkt: w planie źródłowym wpisuje się decyzję z datą, a punkt znika z list „do decyzji”.

## 5. Odłożone – poza tym planem

Czekają na coś z zewnątrz albo na osobną decyzję; nie blokują zamknięcia planu.

| Co | Na co czeka | Źródło |
|---|---|---|
| GTK 4 (K2–K5) | wydanie Tauri z GTK 4 (K1 – obserwacja) | [PLAN-gtk4.md](PLAN-gtk4.md) |
| `.cgpack` w Ruście (A5 / S6) | decyzja 2026-12-07: na później | PLAN-artist-osobny (CG System) |
| Android (P6 / S10) | decyzja użytkownika | PLAN-platformy (CG Artist) |
| Artist na egui | kompletny `vizrs-render` (D15) | [PLAN-appmanager.md](PLAN-appmanager.md) §2, wariant C |

## 6. Kiedy plan jest zamknięty

D1–D14 i D16 zrobione albo odrzucone z zapisanym powodem, P1–P7 rozstrzygnięte, a D15 ma listę efektów ustaloną na podstawie pomiaru i dalej żyje w PLAN-native. Wtedy nagłówek dostaje „zakończony” z datą, a wiersz w spisie README – „zapis historyczny”.
