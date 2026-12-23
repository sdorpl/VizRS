# PLAN – VizRS AppManager (centralny launcher aplikacji natywnych)

Stan: **wydanie 26.12.11 (2026-12-23)** – E1–E5 zrobione, zasobnik (E3) czeka w `main`
na wydanie 26.12.12. Zmiany kolejnych wydań – `ZGODNOSC.md` „Historia AppManagera”. Do próby ręcznej:
instalacja i samoaktualizacja na Windows, macOS oraz z `.deb` / `.rpm`.

VizRS AppManager (`vizrs-appmanager`, katalog [`appmanager/`](appmanager/)) to jedno miejsce do instalacji, aktualizacji
i uruchamiania okien pakietu: **VizRS Trio** (VizRS CG System), **VizRS CG Artist** i **okna panelu VizRS CG Playout**.
Wzór: [storytold/craft-launcher](https://github.com/storytold/craft-launcher) (ArtCraft Launcher, egui) – sposób działania,
nie kod.

## 1. Decyzje użytkownika (2026-11-29)

| # | Decyzja | Uwagi |
|---|---|---|
| A1 | **egui tylko dla AppManagera (wariant B analizy §2)**; Trio, Artist i okno panelu zostają na Tauri 2 | interfejsy pakietu to strony WWW używane też w przeglądarce, a `/output` musi zostać HTML |
| A2 | Nazwa **VizRS AppManager**, wygląd pakietu (barwy i promienie `vizrs-ui.css`, Inter) | `appmanager/src/theme.rs` – tokeny przeniesione ręcznie z CG System |
| A3 | Instalacja **systemowa** (jak craft-launcher) | Linux `pkexec`, Windows dla wszystkich (UAC), macOS `/Applications` |
| A4 | Pierwsza wersja: **katalog, instalacja, uruchom** | aktualizacje, zasobnik, samoaktualizacja, zgodność – kolejne etapy |
| A5 | Kod w centrum (`appmanager/`), mimo że centrum dotąd nie miało kodu | własny workspace, CI tylko dla tego katalogu |

Zależności (nagłówek `appmanager/Cargo.toml`): `eframe`/`egui` (glow, accesskit, X11, Wayland; Windows – także wgpu z DirectX 12 od 26.12.2), `ureq` z rustls,
`serde_json`, `png`; SHA-256 – własny kod. Nowa zależność = decyzja użytkownika.

## 2. Analiza: czy cały pakiet na egui (2026-11-29, skrót)

- Interfejsy to strony: Trio ok. 10 tys. wierszy JS/HTML/CSS (631 KB), Artist ok. 9,5 tys. (626 KB), panel ok. 11,8 tys.
  (767 KB); okna Tauri to 2,8 / 6,3 / 3,1 tys. wierszy Rusta.
- egui daje: koniec obejść WebKitGTK (`gpu.rs`, `scale.rs`, PLAN-gtk4), natywną skalę ułamkową, brak mostu strona → okno,
  mniejsze programy, jeden język.
- egui nie da: `/output` w OBS / vMix (zostaje HTML); kanwy Artist wiernej antenie bez kompletnego `vizrs-render`
  (PLAN-native: brak 3D, efektów tekstu, pętli, tła, glitch); Trio i panelu w przeglądarce (zdalnie, telefon) – strony
  i tak zostają, więc egui byłoby drugą kopią; pisowni pl, tekstu sformatowanego, wideo (podgląd strumienia), HTML (podgląd
  `/output`).
- Wariant A (wszystko na egui) – odrzucony; **B (tylko AppManager) – wybrany**; C (Artist na egui) – dopiero gdy
  `vizrs-render` będzie kompletny i domyślny (PLAN-native N5).

## 3. Jak działa (E1)

- **Katalog** (`catalog.rs`): trzy aplikacje, repo GitHuba, paczki jako wzory nazw z `{v}` (nazwy różnią się między
  aplikacjami), nazwy pakietów `.deb`/`.rpm` (`vizrs`, `viz-rs-cg-artist`), `.app` w macOS, wpis w rejestrze Windows.
  Zmiana nazwy paczki w wydaniu aplikacji = zmiana w katalogu.
- **Wydania** (`release.rs`): `GET /repos/{repo}/releases/latest`, limity rozmiaru, adresy pobierania tylko spod
  `https://github.com/{repo}/releases/download/{tag}/`, nazwy plików bez ścieżek; `SHA256SUMS.txt` obowiązkowy – bez sumy
  paczki się nie instaluje. Pobieranie liczy SHA-256 w locie (`sha256.rs`), zła suma albo rozmiar = plik usunięty.
- **Paczka dla systemu** (pierwszeństwo): Linux z apt – `.deb`, potem AppImage; dnf/zypper – `.rpm`, potem AppImage;
  inny Linux – AppImage; Windows x86_64 – `.msi`, instalator Inno, NSIS; macOS – `.dmg` (Apple Silicon i, od 26.12.4 AppManagera
  i 26.12.1 aplikacji, Intel). Linux arm64 i Windows arm64 – brak paczek okien w pakiecie.
- **Instalacja systemowa** (`system.rs`), tą samą drogą co ręczna (AppManager widzi też aplikacje zainstalowane ręcznie):
  `pkexec apt-get install` / `dnf install --nogpgcheck` / `zypper --allow-unsigned-rpm`; AppImage – jedno okno hasła,
  stały skrypt z argumentami pozycyjnymi: `/opt/vizrs/<id>.AppImage`, `<id>.version`, wpis w menu, ikona; Windows –
  Inno `/ALLUSERS`, `msiexec /i … ALLUSERS=1`, NSIS `/S`; macOS – `.app` z obrazu do `/Applications` (`ditto`, bez
  uprawnień – okno hasła przez `osascript`). Działającej aplikacji nie podmieniamy (sprawdzenie procesu).
- **Uruchamianie**: Linux – `/usr/lib/vizrs/vizrs-window trio`, `/usr/bin/vizrs-cg-artist`, AppImage z `/opt/vizrs`;
  Windows – program z katalogu instalacji; macOS – `open -a`.

- **Wybór paczki na Linuksie (26.11.3):** lista na karcie – `.deb` albo `.rpm` (zależnie od systemu) i AppImage, gdy obie są
  w wydaniu; wybór zapamiętany w `appmanager.json` (katalog konfiguracji pakietu: Linux `~/.config/vizrs`, Windows
  `%APPDATA%\VizRS`, macOS `~/Library/Application Support/VizRS`). Aktualizacja domyślnie tym formatem, w którym aplikacja
  jest zainstalowana; inny format = ostrzeżenie „druga kopia obok – starą usuń”.
- **Instalator Windows AppManagera (26.11.3):** Inno Setup (`appmanager/packaging/windows.iss`), domyślnie dla bieżącego
  użytkownika (`%LOCALAPPDATA%\Programs\VizRS AppManager`, bez administratora), „dla wszystkich” do wyboru; skrót w Menu
  Start i wpis w Programach i funkcjach; statyczny CRT. CI instaluje go, sprawdza skrót i wpis, odinstalowuje.
  Od 26.12.1 `vizrs-appmanager.exe` ma zasoby z `appmanager/build.rs` (ikona pliku, manifest – Windows 10, DPI per
  monitor, UTF-8 – i VERSIONINFO; plik `.res` składany bez crate'a, CI sprawdza opis pliku), a błąd otwarcia okna
  (brak OpenGL 2.0+: maszyna wirtualna bez akceleracji 3D, pulpit zdalny, podstawowy sterownik ekranu) i panika
  pokazują okno komunikatu – wcześniej program okienkowy bez konsoli kończył się bez śladu.
  Od 26.12.2 okno na Windows rysuje DirectX 12 (`wgpu` tylko z backendem `dx12`, decyzja użytkownika 2026-12-01): bez
  sterownika z OpenGL 2.0+ (QEMU, pulpit zdalny) działa programowy WARP; przy błędzie DirectX – OpenGL. CI uruchamia
  okno na runnerze bez karty graficznej i wymaga startu przez wgpu.

- **Zakres instalacji (26.11.4):** przełącznik w pasku „Instalacja: dla wszystkich / tylko dla mnie” (zapamiętany w
  `appmanager.json`). Tylko dla mnie: Linux – AppImage do `~/Applications/<id>.AppImage` (wersja w
  `~/.local/share/vizrs-appmanager`, wpis w `~/.local/share/applications`, ikona), bez hasła; Windows – instalator Trio
  z `/CURRENTUSER`, Artist – instalator NSIS (dla użytkownika); okno panelu CG Playout ma instalator tylko dla wszystkich
  (karta podpowiada przełączenie); macOS – `~/Applications`. Instalacja w innym zakresie niż istniejąca = ostrzeżenie
  „doda drugą kopię”.
- **AppImage pobrane ręcznie (26.11.4):** AppManager rozpoznaje też AppImage spoza siebie – wpisy w menu użytkownika
  wskazujące AppImage (AppImageLauncher, Gear Lever: `Exec=env DESKTOPINTEGRATION=1 …`, także dawne nazwy „VizRS Live”,
  „VizRS Artist”) i pliki w `~/Applications`, `~/AppImages`, `~/.local/bin`, `/opt`, katalogu pobranych i pulpicie (nazwa
  z wydania albo nadana przez menedżer, np. `vizrs_cg_artist.appimage`). Pierwszeństwo: wpis w menu, katalogi programów,
  pobrane. Wersja z nazwy pliku (bez wersji w nazwie – „?”).
- **Aktualizacja AppImage jednym mechanizmem z menedżerami AppImage (po 26.11.4):** AppImage pakietu mają w sekcji
  `.upd_info` informację `gh-releases-zsync|…` i `.zsync` w wydaniu – aktualizuje je Gear Lever albo AppImageUpdate
  (styk: [STYKI.md](STYKI.md) §10; skrypt `packaging/appimage-update-info.sh` – kopia z CG System, też dla AppImage
  AppManagera). AppManager czyta tę samą sekcję (`src/appimage.rs`): AppImage spoza siebie rozpoznaje także po repozytorium
  z `.upd_info` (dowolna nazwa pliku), wersję bez wersji w nazwie – po sumie SHA-256 wobec `SHA256SUMS.txt` najnowszego
  wydania (inna suma = „Aktualizuj do …”), i **aktualizuje go na miejscu** – podmiana tego samego pliku, wpis w menu
  menedżera zostaje, bez drugiej kopii (wcześniej: „Zainstaluj kopię” obok). Wybór innego formatu (`.deb` / `.rpm`)
  ostrzega o drugiej kopii.
- **Istniejące instalacje innych formatów (po 26.12.2):** ten sam mechanizm co dla AppImage – rozpoznanie instalacji
  spoza AppManagera i pod dawnymi nazwami (pola `old_pkgs`, `mac_ids`, `old_exes` w `src/catalog.rs`; dziś: okno panelu
  jako VizRS Live – pakiet `viz-rs-live`, `pl.vizrs.Live`, `vizrs-live-desktop.exe`):
  - `.deb` / `.rpm` – pakiet pod dawną nazwą albo inny pakiet z programem aplikacji (`dpkg -S`, `rpm -qf`; wersja
    z menedżera pakietów, program z listy plików pakietu); aktualizacja instaluje pakiet pod bieżącą nazwą i usuwa
    tamten w tym samym kroku (`apt-get install … <stary>-`, przy `dnf` / `zypper` – install i remove pod jednym
    `pkexec`);
  - Windows (`.exe`, `.msi`) – wpis „Programy i funkcje” także pod dawną nazwą (z dawnym programem), a bez wpisu –
    program w katalogach instalatorów pakietu (`%ProgramFiles%`, `%LOCALAPPDATA%\Programs`, `%LOCALAPPDATA%`), wersja
    z VERSIONINFO pliku; instalacja pod dawną nazwą zostaje obok nowej (komunikat „usuń ją”);
  - macOS (`.dmg`) – `.app` przemianowana albo poza `/Applications` / `~/Applications` po `CFBundleIdentifier`
    (Spotlight `mdfind`, a bez indeksu – katalogi programów, pobrane, pulpit; bez `/Volumes`, kosza i `.app`
    zagnieżdżonych); z bieżącym identyfikatorem **aktualizowana na miejscu** (zawartość obrazu do tej samej ścieżki),
    pod dawnym – nowa obok.
  Zmiana identyfikatora (`identifier` w `tauri.conf.json`), nazwy pakietu albo programu w aplikacji = dawna wartość
  dopisana tutaj w tym samym cyklu.
- **Samoaktualizacja AppManagera (E3, po 26.12.2):** przy sprawdzaniu wydań (start, co 6 h, F5) AppManager czyta też
  najnowsze wydanie `appmanager-v*` centrum (lista wydań – pomija szkice, wydania wstępne i inne znaczniki) i pokazuje
  pasek „Nowa wersja VizRS AppManager … – Aktualizuj i uruchom ponownie” (powiadomienie raz na wersję, jak dla
  aplikacji). Paczka w formacie, w którym AppManager jest zainstalowany (`src/selfupdate.rs`), suma z `SHA256SUMS.txt`:
  AppImage (`$APPIMAGE`) i `.tar.gz` – podmiana programu na miejscu; `.deb` / `.rpm` – `pkexec apt-get|dnf|zypper`;
  Windows – ukryty PowerShell czeka na zamknięcie AppManagera, uruchamia instalator Inno Setup z `/VERYSILENT`
  (`/CURRENTUSER` albo `/ALLUSERS` wg katalogu instalacji) albo podmienia program z `.zip`, potem uruchamia nową wersję;
  macOS – `.app` z `.dmg` do tej samej ścieżki. Program zbudowany ze źródeł (`target/`) się nie aktualizuje. Nazwy
  paczek w `src/selfupdate.rs` = nazwy z `packaging/*` (test sieciowy `appmanager_release_has_every_package`).
- **Zasobnik (E3, 26.12.12):** ikona w zasobniku przez cały czas działania programu, w menu „Pokaż okno”, „Otwórz …”
  dla każdej aplikacji, „Aktualizuj wszystko · n” i „Zakończ”. Przełącznik „Po zamknięciu okna zostań w zasobniku”
  (domyślnie wyłączony, `stayInTray` w `appmanager.json`): wydania są dalej sprawdzane co 6 godzin, instalacje trwają,
  a drugi start z menu systemu pokazuje okno schowanego programu (blokada `appmanager.tray`, prośba `appmanager.show`
  w katalogu ustawień). Crate `tray-icon`, na Linuksie z cechą `ksni` (StatusNotifierItem przez D-Bus w czystym
  Ruście) – bez GTK i libayatana, paczki nie mają nowych zależności. Wayland nie pozwala programowi schować okna, więc
  na Linuksie okno się zamyka i powstaje od nowa, a stan (`ui::Manager`) żyje dalej w `main`; Windows i macOS chowają
  okno. Bez zasobnika na pulpicie (GNOME bez rozszerzenia) zamknięcie okna kończy program. Kod: `src/tray.rs`; testy
  CI: `--tray-test` (Windows – `packaging/windows.ps1`, macOS) i `tools/tray-test.py` (Linux – menu ikony przez D-Bus).
- **Instalacja bez okien (po 26.12.2):** aktualizacja aplikacji i AppManagera nie otwiera okien instalatora ani
  konsoli: polecenia na Windows z `CREATE_NO_WINDOW` (wcześniej każde `reg`, `tasklist`, `powershell` błyskało oknem
  konsoli), `msiexec /quiet` (było `/passive` – pasek postępu), Inno Setup `/VERYSILENT`, NSIS `/S`. Zostaje tylko
  okno uprawnień systemu przy instalacji dla wszystkich (pkexec, UAC, hasło macOS) – instalacja „tylko dla mnie” nie
  pyta o nic (okno panelu CG Playout na Windows ma instalator tylko dla wszystkich).
- **`.msi` z oknem UAC (26.12.5):** od 26.12.3 `msiexec /quiet` szedł bez podniesienia uprawnień, a w trybie
  `/quiet` msiexec nie pokazuje okna UAC – instalacja CG Artist dla wszystkich (paczka `.msi`) na Windows kończyła się
  błędem. Teraz `msiexec` przez `Start-Process -Verb RunAs` jak instalatory `.exe`, ścieżka paczki w cudzysłowie
  (katalog tymczasowy ze spacją); kod 3010 (zalecany restart) = sukces, 1602 = anulowano, 1618 = trwa inna instalacja.
- **Opis i dokumentacja na karcie:** pod nazwą aplikacji krótki opis (wyciąg z README §2, pole `about` w
  `src/catalog.rs`, przekład w słowniku) i odnośniki „dokumentacja ↗” i „wydania ↗”. Dokumentacja w języku interfejsu
  (pole `docs`): Trio – `docs/INSTRUKCJA-poczatkujacy.md` / `GUIDE-beginner.md` CG System, Artist –
  `docs/DOKUMENTACJA.md` / `README.md`, okno panelu – `docs/INSTRUKCJA.md` / `GUIDE.md` CG Playout; brak w danym
  języku – angielska. Zmiana funkcji aplikacji w README §2 albo przeniesienie instrukcji = zmiana tu.
- **Języki interfejsu** ([PLAN-i18n.md](PLAN-i18n.md) I6): teksty przez `lang::t/tf` (kopia `lang.rs` z CG System,
  `tools/sync-cg.sh`), słownik `i18n/i18n-<kod>.js`; lista „🌐 Auto · …” w pasku zapisuje wspólny plik `lang` pakietu,
  więc okna Trio, Artist i panelu uruchomione później mówią tym samym językiem. Bramka `tools/i18n-check.sh` (wyciąg
  bierze `t/tf("…")` z `src/` i wszystkie napisy `src/catalog.rs`; pojedyncze słowo z małej litery i wzorzec bez innego
  tekstu niż `{…}` i nawiasy wyciąg pomija – takich kluczy unikaj).
- **O programie (26.12.5):** przycisk „O programie” w pasku (i F1) otwiera okno z tą samą treścią co „Pomoc → O programie”
  w oknach Trio, Artist i panelu ([ZASADY.md](ZASADY.md) Z14): logo, nazwa i wersja, rola, `vizrs-appmanager {v}, egui`
  z systemem i paczką, katalog ustawień (`Dane:`), © VizRS, licencja MIT i `THIRD-PARTY.md`, odnośnik „Wydania na
  GitHubie”; zamyka OK, Esc albo klik obok. AppManager nie ma paska menu, więc zamiast pozycji menu – przycisk
  (`ui.rs`, `about_ui`, okno modalne egui w barwach `theme.rs`).
- **Sumy z nazwami ze spacjami (26.11.4):** `SHA256SUMS.txt` CG Artist do 26.11.14 ma nazwy z bundlera Tauri ze spacjami,
  a pliki w wydaniu – z kropkami (GitHub zamienia spacje); AppManager dopasowuje obie postaci. W CG Artist workflow wydania
  nadaje nazwy z kropkami przed liczeniem sum.

## 4. Etapy

| Etap | Co | Wymaga | Stan |
|---|---|---|---|
| **E1** | Katalog, instalacja systemowa, uruchamianie; wygląd pakietu; CI (Linux, Windows, macOS) | A1–A5 | **zrobione – 26.11.1 (2026-11-29)**: lokalnie fmt, clippy, 11 testów, test sieciowy (pobranie i SHA-256 z wydania Trio), zrzuty okna pod xvfb. **Do próby ręcznej:** instalacja w systemie na każdym systemie (okno hasła / UAC), uruchamianie z instalacji |
| **E2** | Aktualizacje: sprawdzanie przy starcie i co kilka godzin, „Aktualizuj wszystko”, powiadomienie | E1 | **zrobione – 26.11.3**: sprawdzanie przy starcie i co 6 h (stopka: „następne sprawdzenie za …”), „Aktualizuj wszystko (n)” – kolejka, po jednej instalacji naraz („Usuń z kolejki”); działająca aplikacja – aktualizacja zaraz po jej zamknięciu (sprawdzanie co 3 s, „Anuluj”); powiadomienie raz na wersję (Linux `notify-send`, macOS Centrum powiadomień, Windows – okno prosi o uwagę w pasku zadań), wersje w `appmanager.json` |
| **E3** | Zasobnik z listą aplikacji, samoaktualizacja AppManagera | E1, E5 | **samoaktualizacja – zrobiona (26.12.3)**: wszystkie sposoby instalacji (§3), test sieciowy pełnej ścieżki `.tar.gz`; **do próby ręcznej:** Windows (instalator, `.zip`), macOS, `.deb` / `.rpm`. **Zasobnik – zrobiony (2026-12-23, w `main` jako 26.12.12, przed wydaniem)**: opis w §3, zależność `tray-icon` za zgodą użytkownika; test w CI na trzech systemach |
| **E4** | Zgodność wersji: ostrzeżenie wg minimalnych wersji sąsiadów (dane z `ZGODNOSC.md` w wydaniu AppManagera) | E1, E5 | **zrobione – 26.12.11**: wiersz „Zgodność” na karcie, gdy inna aplikacja pakietu na tym komputerze jest za stara („zaktualizuj VizRS Trio do 26.12.10 lub nowszej: …”). Reguły w `src/compat.rs`, test pilnuje ich z tabelą „Minimalne wersje sąsiadów”. Tylko programy z paczek; wersji serwerów (panel, obrazy Dockera) AppManager nie zna |
| **E5** | Wydanie AppManagera: wersja rok.miesiąc.rewizja, paczki, workflow wydania w centrum z bramką CI, wiersz w `ZGODNOSC.md` | E1 | **zrobione – 26.11.1 (2026-11-29)**: `.github/workflows/appmanager-release.yml` (znacznik `appmanager-v<wersja>`, bramka `appmanager.yml`), `appmanager/packaging/linux.sh` (`.deb`, `.rpm`, AppImage od 26.11.2, `.tar.gz`; `.rpm` instalowany w kontenerze Fedory, AppImage – `--version` z paczki), `packaging/macos.sh` (`.app` w `.dmg`), Windows – `.zip` |

## 5. Ograniczenia – usunięte (2026-11-29) i otwarte

| Było | Poprawka | Gdzie |
|---|---|---|
| Okno panelu CG Playout na Windows tylko dla użytkownika | instalator NSIS `installMode: perMachine` (Program Files), CI instaluje i odinstalowuje | VizRS CG Playout 26.11.41 |
| Okno panelu na Linuksie tylko AppImage | `.deb` (GStreamer z systemu) i `.rpm`; CI instaluje `.deb` i uruchamia okno z instalacji | VizRS CG Playout 26.11.41 |
| Trio na Fedorze / openSUSE tylko AppImage | `.rpm` (`deploy/rpm/build.sh`), wydanie instaluje go w kontenerze Fedory | VizRS CG System 26.11.17 |
| Ta sama ikona trzech aplikacji | własna ikona każdej aplikacji z napisem VizRS (od 26.12.7; wcześniej litera T / A / P na wspólnej ikonie) | AppManager 26.12.7 |
| Czcionka okna niezależna od stron | Inter z tych samych plików co strony pakietu (podzbiory latin / latin-ext 400, 600, 700 z CG System, `tools/sync-cg.sh`), logo i nagłówki 700 jak `.brand` (PLAN-ui U1) | AppManager 26.12.9 (znacznik 26.12.8 bez wydania – sprawdzanie sum czcionki w Git Bash na Windows) |
| Kontrolki okna jak strony pakietu | przyciski, pigułki stanu z kropką, nagłówek sekcji, karta, uwaga, pasek górny z logo i pasek stanu z funkcji `src/theme.rs` odwzorowujących komponenty `vizrs-ui.css` (PLAN-ui U6); strzałki i 🌐 z czcionek zapasowych egui | AppManager 26.12.10 |
| Instalatory Windows wymagające administratora | uruchamiane przez `Start-Process -Verb RunAs` (okno UAC), anulowanie = komunikat | AppManager |

AppManager wybiera pierwszą paczkę z listy, która **jest** w wydaniu – ze starszym wydaniem (bez `.deb` / `.rpm`) bierze
AppImage. Kopię okna panelu zainstalowaną dla użytkownika przez 26.11.39–26.11.40 trzeba odinstalować ręcznie.

Otwarte: **podpisy** – paczki Windows i macOS bez podpisu (brak certyfikatów Authenticode / Apple Developer ID; LUKI #19
CG System). AppManager pobiera je sam, więc macOS nie dokłada kwarantanny, ale paczki dalej nie mają Developer ID.
