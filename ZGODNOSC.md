# Zgodność wydań pakietu VizRS

Tabela jest aktualizowana przy każdym wydaniu aplikacji pakietu VizRS; wszystkie aplikacje w bieżących wersjach działają razem zgodnie z zasadami pakietu.

## Bieżące wersje

Stan na 2026-12-25 (ostatnie wydanie), sprawdzone z wydaniami na GitHubie. Stosy produkcyjne s1, s2 i s3 (Portainer) biorą obrazy `:latest`; nowe wydanie VizRS CG Playout i VizRS CG System przechodzi na nie przy najbliższym przebiegu `stack-refresh`.

| Aplikacja | Ostatnie wydanie | Data | Zmiany |
|---|---|---|---|
| **VizRS CG System** (`sdorpl/VizRS-CG-System`) | 26.12.13 | 2026-12-25 | [CHANGELOG](https://github.com/sdorpl/VizRS-CG-System/blob/main/CHANGELOG.md) |
| **VizRS CG Artist** (`sdorpl/VizRS-CG-Artist`) | 26.12.14 | 2026-12-25 | [CHANGELOG](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/CHANGELOG.md) |
| **VizRS CG Playout** (`sdorpl/VizRS-CG-Playout`) | 26.12.14 | 2026-12-25 | [CHANGELOG](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| **VizRS AppManager** (`sdorpl/VizRS`, `appmanager/`) | 26.12.13 | 2026-12-25 | „Historia AppManagera” niżej |

Znaczniki bez wydania: **VizRS CG Artist v26.12.11** (2026-12-07, brak maszyny macOS arm64 w CI) – zawartość wyszła w 26.12.12; **VizRS CG Playout v26.12.12** (2026-12-24, clippy z Rusta 1.101 i test kontraktowy w CI) – zawartość wyszła w 26.12.13. Wcześniejsze opisują CHANGELOG-i aplikacji. Kontrola: `tools/check-release.sh` (co tydzień w `audit.yml` każdego repo).

### Obrazy i paczki

`<w>` – wersja z tabeli wyżej. Każde wydanie ma `SHA256SUMS.txt`. Paczki Windows i macOS są niepodpisane, AppImage mają obok plik `.zsync`.

| Aplikacja | Docker (amd64, arm64) | Linux x86_64 | Windows x86_64 | macOS |
|---|---|---|---|---|
| **CG System** – okno Trio | – | `VizRS-Trio-<w>-x86_64.AppImage`, `vizrs_<w>_amd64.deb`, `vizrs-<w>-1.x86_64.rpm` | `VizRS-Trio-<w>-windows-x86_64-setup.exe` | `VizRS-Trio-<w>-macos-arm64.dmg`, `…-macos-x86_64.dmg` |
| **CG System** – `vizrs`, `vizrs-shell`, `vizrs-render` | `ghcr.io/sdorpl/vizrs:v<w>` (sam serwer) | `VizRS-<w>-linux-x86_64.tar.gz` | `VizRS-<w>-windows-x86_64.zip` | `VizRS-<w>-macos-arm64.tar.gz`, `…-macos-x86_64.tar.gz` |
| **CG Artist** | – | `VizRS.CG.Artist_<w>_amd64.AppImage`, `VizRS.CG.Artist_<w>_amd64.deb`, `VizRS.CG.Artist-<w>-1.x86_64.rpm`, `VizRS-CG-Artist-<w>-x86_64.flatpak` | `VizRS.CG.Artist_<w>_x64_en-US.msi`, `VizRS-CG-Artist-<w>-windows-x86_64-setup.exe` | `VizRS.CG.Artist_<w>_aarch64.dmg`, `VizRS.CG.Artist_<w>_x64.dmg` |
| **CG Playout** – sidecar i panel | `ghcr.io/sdorpl/vizrs-cg:v<w>`, `vizrs-seed:v<w>` (z „v”), `vizrs-live:<w>`, `vizrs-live-legacy:<w>` (bez „v”) | `VizRS-CG-Playout-<w>-linux-{x86_64,arm64}.tar.gz`, `VizRS-CG-Playout-panel-<w>-linux-{x86_64,arm64}.tar.gz` | – | – |
| **CG Playout** – okno panelu | – | `VizRS-CG-Playout-<w>-x86_64.AppImage` (z GStreamerem), `VizRS-CG-Playout-<w>-amd64.deb`, `VizRS-CG-Playout-<w>-x86_64.rpm` (GStreamer z systemu) | `VizRS-CG-Playout-<w>-windows-x86_64-setup.exe` | `VizRS-CG-Playout-<w>-macos-arm64.dmg`, `…-macos-x86_64.dmg` |
| **AppManager** (znacznik `appmanager-v<w>`) | – | `VizRS-AppManager-<w>-x86_64.AppImage`, `vizrs-appmanager_<w>_amd64.deb`, `vizrs-appmanager-<w>-1.x86_64.rpm`, `VizRS-AppManager-<w>-linux-x86_64.tar.gz` | `VizRS-AppManager-<w>-windows-x86_64-setup.exe`, `…-windows-x86_64.zip` | `VizRS-AppManager-<w>-macos-arm64.dmg`, `…-macos-x86_64.dmg` |

Obrazy Docker mają też znacznik `:latest`.

### Historia AppManagera

AppManager nie ma osobnego CHANGELOG-u – zmiany wydań są tutaj, etapy w [PLAN-appmanager.md](PLAN-appmanager.md).

- Od 26.12.1: wielojęzyczny interfejs (pl, en – PLAN-i18n I6), aktualizacja AppImage z Gear Lever na miejscu, exe Windows z ikoną, manifestem i VERSIONINFO.
- Od 26.12.2: okno na Windows przez DirectX 12 (wgpu, programowy WARP bez OpenGL 2.0+).
- Od 26.12.3: samoaktualizacja z wydań `appmanager-v*` (starsze wersje aktualizuje się ręcznie), instalacja bez okien instalatora i konsoli, wykrywanie instalacji `.deb` / `.rpm` / Windows / `.app` spoza AppManagera i pod dawnymi nazwami (VizRS Live).
- Od 26.12.4: macOS Intel – AppManager i okna pakietu z obrazów `.dmg` x86_64 (wydania aplikacji od 26.12.1).
- Od 26.12.5: instalacja `.msi` (VizRS CG Artist na Windows) z oknem UAC – w 26.12.3–26.12.4 kończyła się błędem; okno „O programie” (przycisk w pasku, F1).
- Od 26.12.6: narzędzie przekładów z VizRS CG System 26.12.3 (bez zmian funkcji).
- Od 26.12.7: własne ikony aplikacji pakietu z napisem VizRS na kartach i ikona AppManagera (rodzina ikon pakietu).
- Od 26.12.10 (znacznik 26.12.8 bez wydania – sprawdzanie sum czcionki w Git Bash na Windows): czcionka Inter z tych samych plików co strony pakietu (PLAN-ui U1), logo i nagłówki pogrubione jak `.brand`.
- Od 26.12.11: wiersz „Zgodność” na karcie, gdy inna aplikacja pakietu na tym komputerze jest starsza niż wymaga tabela niżej (PLAN-appmanager E4); `serde_json` 1.0.157 (RUSTSEC-2026-0649, -0650).
- Od 26.12.12: ikona w zasobniku – otwieranie aplikacji, „Aktualizuj wszystko”, a po włączeniu „Po zamknięciu okna zostań w zasobniku” praca bez okna (PLAN-appmanager E3); `.deb` i `.rpm` wymagają bibliotek X11, bez których okno nie otwierało się na minimalnym systemie (`libxkbcommon-x11`, `libXcursor`, `libXi`).
- 26.12.13: wydanie razem z pakietem, bez zmian w programie.

Archiwalne: **VizRS Live** (`sdorpl/VizRS-Live-Playout`, zarchiwizowane) – ostatnie wydanie 26.11.10 (2026-11-14) przed połączeniem z CG Playout (obrazy `vizrs-live:26.11.10`, `vizrs-live-legacy:26.11.10`, `VizRS-Live-26.11.10-x86_64.AppImage`). Od 26.11.11 panel wychodzi w wydaniach VizRS CG Playout.

## Minimalne wersje sąsiadów

| Aplikacja (wersja) | Wymaga | Dlaczego | Źródło |
|---|---|---|---|
| **VizRS CG Playout** (≥ 26.12.11) | VizRS CG System 26.12.13 w obrazie `vizrs-cg` (26.12.12 w CG Playout 26.12.13, 26.12.11 w 26.12.11) | `ARG VIZRS_REF=v26.12.13` w `Dockerfile` od CG Playout 26.12.14 (26.12.13: `v26.12.12`; 26.12.11: `v26.12.11`; 26.12.10: `v26.12.10`; 26.11.30–26.12.9: `v26.11.13`; znacznika `v26.12.9` nie używaj – niezgodny `source/render/Cargo.lock`, budowa `--locked` pada): `vizrs-render` z całym ruchem `node.motion` i animowanym WebP (do 26.12.10 – tylko presety 2D i WebP nieruchome); renderer jest wkompilowany w obraz sidecara, więc serwer `vizrs` może być starszy (strony, których renderer nie umie, rysuje Chromium). | [Dockerfile](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/Dockerfile), [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| **VizRS CG Playout** – logowanie w pakiecie (≥ 26.11.15) | VizRS CG System ≥ 26.11.11 (`--panel-login`) | Konta panelu logują do Trio (i Artist przez serwer `vizrs`) przez `/api/sso/verify` i `/api/sso/session` panelu; starszy VizRS = tylko token, panel działa bez zmian. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md), [docs/API.md §2](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md#2-api-panelu-api) |
| **VizRS CG System** – `--panel-login` (≥ 26.11.11) | VizRS CG Playout z kontami operatorów i `/api/sso` (≥ 26.11.15) | Serwer `vizrs` sprawdza konta i sesje w panelu; starszy panel = tylko token. | [docs/DOKUMENTACJA.md §12](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/DOKUMENTACJA.md), [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-System/blob/main/CHANGELOG.md) |
| **VizRS CG Artist** – logowanie kontem panelu (26.11.12) | VizRS CG System ≥ 26.11.11 z `--panel-login` i panel VizRS CG Playout ≥ 26.11.15 | Okno „Połącz z serwerem” loguje kontem panelu przez `GET /login/info` i `POST /login` serwera `vizrs`; bez tego – token jak dotąd. | [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/DOKUMENTACJA.md) |
| **VizRS CG Artist** (≥ 26.11.12) | `vizrs-model` z VizRS CG System (zależność kompilacji; od 26.12.14 – znacznik v26.12.13, w 26.12.13 – v26.12.11) | Walidacja scen w magazynie lokalnym i przy imporcie tym samym modelem co serwer (od v26.11.12), sprawdzenie „pójdzie natywnie?” (od v26.12.9, w Artist od 26.12.12). Od 26.12.13 cały ruch i animowany WebP liczą się jako natywne – zgodnie z kanałem na VizRS CG Playout ≥ 26.12.11; starszy narysuje takie sceny przez Chromium. | [Cargo.toml](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/Cargo.toml) |
| **VizRS CG Artist** – nadpisanie pliku przy wysyłce (≥ 26.12.12) | VizRS CG System ≥ 26.12.10 na serwerze | Skróty plików w `GET /api/assets?hash=1`: „Wyślij na serwer” pokazuje pliki o innej treści i pozwala je zastąpić; starszy serwer – plik idzie pod nową nazwą, jak dotąd. | [docs/API.md CG System](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/API.md) |
| **VizRS CG Artist** (≥ 26.11.10) | VizRS CG System ≥ 26.11.9 | Reguły powiązań (dock) z krawędzią celu, odstępem, łańcuchem i powrotem po OUT celu – serwer i renderery muszą je znać; starszy silnik stosuje tylko zapasowe `dx` / `dy`. | [CHANGELOG.md CG System](https://github.com/sdorpl/VizRS-CG-System/blob/main/CHANGELOG.md) |
| **VizRS CG Artist** (każda wersja) | moduły strony z VizRS CG System wskazanego w `web/CG_SYSTEM` (od 26.12.14 – 26.12.13) | Identyczność modułów rysowania i wspólnych stylów, kontrolowana przez `tools/sync-cg.sh --check`. | [web/CG_SYSTEM](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/web/CG_SYSTEM) |
| **Okno panelu VizRS CG Playout** (AppImage 26.11.31) | panel VizRS CG Playout ≥ 26.11.31 na serwerze | Podgląd grafiki `/output` w oknie idzie przez lokalnego pośrednika okna (`vizrsOutputProxy` w `/api/status`, `core.js` panelu); ze starszym panelem ramka zostaje pusta (szachownica), reszta okna działa. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| **VizRS CG Playout** – postęp i blokada skanów, stan konta Plex, kolejność kolekcji, walidator YAML (≥ 26.12.14) | ErsatzTV z mostem z tego samego wydania (`vizrs-live-legacy`) | Panel woła nowe ścieżki mostu (`GET /vizrs-bridge/scans/{ids}`, `POST /vizrs-bridge/schedule-check`) i komendę `UpdateCollectionCustomOrder`; ze starszym mostem panel działa jak dotąd, bez tych funkcji. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md), [docs/API.md §3](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md#3-api-mostu-vizrs-bridge) |
| **VizRS CG Playout** – znaki wodne nad grafiką (≥ 26.11.17) | ErsatzTV z mostem z tego samego wydania (`vizrs-live-legacy`) | Nakładka `vizrs-ffmpeg` pyta most o znaki wodne pozycji (`GET /vizrs-bridge/watermarks/{kanał}/{IdPozycji}`); starszy most = bez znaków wodnych przy grafice VizRS. Wewnątrz jednego produktu, ale obrazy są osobne. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md), [docs/API.md §3](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md#3-api-mostu-vizrs-bridge) |
| **VizRS CG Playout** (≥ 26.11.3) | VizRS CG System ≥ 26.11.2 | Pobieranie granic stron ze statycznej analizy scen (`vizrs-render bounds`) dla wyliczania stref grafiki nakładki ffmpeg; starszy renderer nie posiada podkomendy `bounds`. | [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md), [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| **VizRS CG Playout** (≥ 26.11.1) | VizRS CG System (`vizrs-render`) ≥ 26.11.1 | Obsługa flagi `p` i łatek prostokąta grafiki w klatce `stream` w rendererze natywnym dla zachowania płynności 50 kl./s. | [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) |
| **VizRS CG Playout** (26.11.4) | VizRS CG System ≥ 26.11.3 | Generowanie miniatur stron (`vizrs-render thumb`) dla panelu przez endpoint `GET /api/live/thumbs/<numer>.png`. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| **VizRS CG Playout** (z `channel_buses=1`) | VizRS CG System z antenami kanałów | Obsługa niezależnego stanu on-air i wyjścia dla każdego kanału ErsatzTV przez komendy TCP `@N` oraz wyjście `/output?bus=ch-N`. | [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) |
| **VizRS CG Playout** | VizRS CG System ≥ 2.0.7 | Odczyt taśmy filmów przez `window.vizrsTape` na stronie wyjścia grafiki. | [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) |
| Panel kanału (dawniej VizRS Live, ≥ 26.11.5) | VizRS CG Playout ≥ 26.11.4 | Wyświetlanie miniatur stron VizRS w wyborze elementów graficznych (Harmonogramy, Bloki, Deco) przez pośrednik `/api/cg/live/thumbs/<nr>.png`. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md), [docs/API.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md) |
| Panel kanału (dawniej VizRS Live, 26.11.6) | VizRS CG Playout ≥ 26.11.9 | Dziennik emisji pobierający logi sidecara, odbiorników live ingest oraz przejęć kanału przez pośrednik API (wymaga cechy `logs` w `features` i `GET /api/live/logs`). | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |
| Panel kanału (dawniej VizRS Live, 26.11.8) | VizRS CG Playout ≥ 26.11.10 | Konfiguracja grafiki na przejęcie przez live ingest (`on_live`) w edytorze reguł kanału i Slotach na żywo (wymaga cechy `on_live` w `features`). | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md), [docs/DOKUMENTACJA.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) |
| Panel kanału (dawniej VizRS Live) | VizRS CG Playout ≥ 2.12.4 | Płynne zdejmowanie i przywracanie grafiki z sekwencją animacji `OUT`/`TAKE` zamiast natychmiastowego cięcia. | [CHANGELOG.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) |

## Jak aktualizować tę tabelę

1. **Przy wydaniu dowolnej aplikacji pakietu:** Zaktualizuj wiersz wydanej aplikacji w sekcji „Bieżące wersje” (numer wersji i datę) **dopiero, gdy wydanie jest na GitHubie** (`tools/check-release.sh`), a tabelę „Obrazy i paczki” – gdy zmieniły się nazwy albo formaty plików. Opisu zmian nie powtarzaj – jest w `CHANGELOG.md` (AppManager: „Historia AppManagera”). Sprawdź, czy nowe wydanie nie podnosi wymagań minimalnych wobec sąsiadów i czy pozostałe aplikacje zachowują pełną zgodność.
2. **Przenoszenie wymagań odnotowanych w CHANGELOG:** Zgodnie z zasadą pakietu VizRS („Wydania razem: zmianę wymagającą nowszego sąsiada odnotuj w `CHANGELOG.md` z minimalną wersją”), każde nowe wymaganie wersji sąsiedniej aplikacji zapisane w `CHANGELOG.md` lub dokumentacji przenieś do tabeli „Minimalne wersje sąsiadów”, podając odnośnik do pliku w repozytorium GitHub (bez numeru wiersza – wiersze się przesuwają) oraz uzasadnienie techniczne.
3. **Stosy produkcyjne i automatyczne odświeżanie (`stack-refresh`):** Stosy produkcyjne (Portainer s1, s2 i s3) pobierają obrazy z tagiem `:latest` (`ghcr.io/sdorpl/vizrs:latest`, `ghcr.io/sdorpl/vizrs-cg:latest`, `ghcr.io/sdorpl/vizrs-live:latest`, `ghcr.io/sdorpl/vizrs-live-legacy:latest`). Po publikacji wydania workflow `stack-refresh` w VizRS CG Playout aktualizuje plik `.release`, co wyzwala pobranie nowych obrazów i przeładowanie stosu w Portainerze (GitOps co 5 min; od razu – `PUT /api/stacks/{id}/git/redeploy` z `pullImage`, kontenery wstają po pobraniu obrazów, zwykle w ciągu minuty); przed aktualizacją upewnij się, że zależności z tabeli są spełnione na serwerze docelowym.
