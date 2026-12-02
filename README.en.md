<!-- translation-source: README.md 7cadc10d4162 -->
[Polski](README.md) · **English**

# VizRS – TV graphics and playout suite

**Project hub and wiki for the VizRS suite.** Here you will find an overview of the entire suite: what each application does, how they work together, what interfaces they expose, which versions are compatible, and what the production stack looks like — plus an index of all project documentation.
The code lives in three application repositories: [VizRS-CG-System](https://github.com/sdorpl/VizRS-CG-System),
[VizRS-CG-Artist](https://github.com/sdorpl/VizRS-CG-Artist), and [VizRS-CG-Playout](https://github.com/sdorpl/VizRS-CG-Playout).
The former separate repository [VizRS-Live-Playout](https://github.com/sdorpl/VizRS-Live-Playout) was merged into CG Playout (`panel/`) and is archived.

## Project documentation index

### Suite (this repository)

| Document | Contents |
|---|---|
| [README.en.md](README.en.md) (this file) | application map (§1), **what each application does** (§2) and native apps for Linux, Windows, macOS (§2.4) |
| [README.md](README.md) (in Polish) | the full version: also who talks to whom (§3), interfaces at a glance (§4), shared code (§5), tech stack (§6), production stack and ports (§7), glossary (§8), merge status (§9) |
| [STYKI.md](STYKI.md) (in Polish) | all suite interfaces: VizRS protocol, scene formats, Live API, VizRS Bridge, panel API, ErsatzTV, shared code, suite logging; interface change rules |
| [ZGODNOSC.md](ZGODNOSC.md) (in Polish) | current application releases (images, packages) and minimum neighbor versions |
| [ZASADY.md](ZASADY.md) (in Polish) | suite-wide rules: where they live and how they change, shared blocks in brief, application-derived rules (Z1–Z13), inconsistencies to remove (N1–N8) |
| [PLAN-i18n.md](PLAN-i18n.md) (in Polish) | **multilingual interface** across all applications (web pages and windows): Polish as source language, `i18n-<lang>.js` dictionaries (English for now), language detection and manual selection, shared `i18n.js` and `lang.rs` from CG System, items I1–I8 |
| [PLAN-appmanager.md](PLAN-appmanager.md) (in Polish) | **VizRS AppManager** (`appmanager/`, egui) – installing, updating, and launching suite desktop apps from GitHub releases; "entire suite on egui" analysis and decision (AppManager only), stages E1–E5 |
| [PLAN-gtk4.md](PLAN-gtk4.md) (in Polish) | suite desktop windows (vizrs-shell, Artist, panel window) on GTK 4 and WebKitGTK 6.0 on Linux – proposal with decisions D1–D5, Tauri 2.13 (K0) first |
| [PLAN-PORZADKOWANIA.md](PLAN-PORZADKOWANIA.md) (in Polish) | decisions D1–D10 and merging VizRS Live with CG Playout (completed 2026-11-16) – historical record |
| [PLAN-REFAKTORYZACJI.md](PLAN-REFAKTORYZACJI.md) (in Polish) | suite refactoring (completed, released 2026-11-19) – historical record |
| [zrzuty/](zrzuty/) | Trio and panel screenshots from deployments |

### Application documentation

Behavior details, options, APIs, and guides live in the application repositories (suite rule: one place for each piece of information).

| | [VizRS CG System](https://github.com/sdorpl/VizRS-CG-System) | [VizRS CG Artist](https://github.com/sdorpl/VizRS-CG-Artist) | [VizRS CG Playout](https://github.com/sdorpl/VizRS-CG-Playout) |
|---|---|---|---|
| Introduction | [README](https://github.com/sdorpl/VizRS-CG-System/blob/main/README.en.md) | [README](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/README.en.md) | [README](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/README.en.md) |
| Behavior and options | [DOKUMENTACJA](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/DOKUMENTACJA.md) (in Polish) | [DOKUMENTACJA](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/DOKUMENTACJA.md) (in Polish) | [DOKUMENTACJA](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) (in Polish) (sidecar §1–§8, panel §9–§15) |
| API (provider) | [API](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/API.md) (in Polish) (HTTP, TCP, OSC, webhook), [COMPANION](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/COMPANION.md) (in Polish) | – (CG System client) | [API](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md) (in Polish) (Live API, panel API, bridge) |
| User guide | [GUIDE-beginner](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/GUIDE-beginner.en.md) | in [DOKUMENTACJA](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/DOKUMENTACJA.md) | [GUIDE](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/GUIDE.en.md) (operator, scheduler) |
| Deployment and troubleshooting | [RUNBOOK](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/RUNBOOK.md) (in Polish) | – | [RUNBOOK](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/RUNBOOK.md) (in Polish) |
| Changes | [CHANGELOG](https://github.com/sdorpl/VizRS-CG-System/blob/main/CHANGELOG.md) (in Polish) | [releases](https://github.com/sdorpl/VizRS-CG-Artist/releases) | [CHANGELOG](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CHANGELOG.md) (in Polish) |
| Work status and known gaps | [STATUS](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/STATUS.md) (in Polish), [LUKI](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/LUKI.md) (in Polish) | [STATUS](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/STATUS.md) (in Polish), [LUKI](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/LUKI.md) (in Polish) | [STATUS](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/STATUS.md) (in Polish), [LUKI](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/LUKI.md) (in Polish) |
| Plans | [docs/plany](https://github.com/sdorpl/VizRS-CG-System/tree/main/docs/plany) | [docs/plany](https://github.com/sdorpl/VizRS-CG-Artist/tree/main/docs/plany) | [docs/plany](https://github.com/sdorpl/VizRS-CG-Playout/tree/main/docs/plany) |
| Releases (downloads) | [releases](https://github.com/sdorpl/VizRS-CG-System/releases) | [releases](https://github.com/sdorpl/VizRS-CG-Artist/releases) | [releases](https://github.com/sdorpl/VizRS-CG-Playout/releases) |
| Working rules (humans and agents) | [CLAUDE.md](https://github.com/sdorpl/VizRS-CG-System/blob/main/CLAUDE.md) (in Polish), [AGENCI](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/AGENCI.md) (in Polish) – source of suite rules | [CLAUDE.md](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/CLAUDE.md) (in Polish) | [CLAUDE.md](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/CLAUDE.md) (in Polish) |
| File map | [STRUKTURA](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/STRUKTURA.md) (in Polish) | [STRUKTURA](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/STRUKTURA.md) (in Polish) | [STRUKTURA](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/STRUKTURA.md) (in Polish) |

## Application and stack map

> Post-merge status (decision D1 of 2026-11-15). Source: repository analysis and code verification of key claims
> (ports, interfaces, shared files, versions). Cleanup plan and implementation status: [PLAN-PORZADKOWANIA.md](PLAN-PORZADKOWANIA.md).
>
> VizRS Live was merged into **VizRS CG Playout** (one product: sidecar + `panel/` + bridge + stack).
> The suite has 3 applications: CG System, CG Artist, CG Playout – see §2 (what each does), §9 and the [merge plan](PLAN-PORZADKOWANIA.md#3-plan-połączenia-vizrs-live--vizrs-cg-playout).

## 1. Three applications in one sentence

| Application | Directory / repo | Version | What it does | Who uses it |
|---|---|---|---|---|
| **VizRS CG System** | `VizRS CG System` · `sdorpl/VizRS-CG-System` | 26.11.13 | **Graphics engine and page playout**: stores the Show (scenes, pages, assets), manages on-air state (TAKE / CONTINUE / OUT / UPDATE) for the main air and up to 64 channel buses, provides the **Trio** operator workstation and transparent `/output` 1920×1080 | graphics operator (Trio), OBS/vMix, Companion, other suite apps |
| **VizRS CG Artist** | `VizRS CG Artist` · `sdorpl/VizRS-CG-Artist` | 26.11.12 | **Scene and animation editor** (desktop app, Tauri 2): template design, timeline, motion presets, dock rules; runs locally without a server, deploys scenes to the `vizrs` server or as a `.cgpack` package | graphics designer, graphics package author |
| **VizRS CG Playout** | `VizRS CG Playout` · `sdorpl/VizRS-CG-Playout` | 26.11.31 | **Channel playout automation and MCR panel** over ErsatzTV: burns VizRS graphics into channel video on schedule, takes over a channel with a studio feed (RTMP / SRT / RTSP / HLS / YouTube), provides the channel panel (schedule, media, EPG, preview, multiview, as-run log, accounts) and native operator window (AppImage) | playout operator, scheduler, station admin; viewers receive streams |

External, **unmodified** stack component: **ErsatzTV legacy** (.NET; database, scanner, scheduling, HLS/TS transcoding) with the new **ErsatzTV Next** playout engine.
The former separate VizRS Live repository (`sdorpl/VizRS-Live-Playout`) now forms the `panel/` subdirectory in CG Playout and is archived.

## 2. What each application does

Feature overview for readers who want to know *what* each application does and where its scope ends. Details and configuration are in each application's documentation (linked under the headings).

### 2.1. VizRS CG System – graphics engine and Trio

Documentation: [`docs/DOKUMENTACJA.md`](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/DOKUMENTACJA.md), [`docs/API.md`](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/API.md), [`docs/COMPANION.md`](https://github.com/sdorpl/VizRS-CG-System/blob/main/docs/COMPANION.md).

Real-time TV graphics server (equivalent to the "engine + Trio" pair): stores graphics, decides what is on air, and draws it on a transparent output consumed by OBS, vMix, switchers, and CG Playout.

**Components**

- **`vizrs`** *(CLI + web)* – server (Rust, zero external dependencies): HTTP/1.1 with web UI, SSE event stream `/events`, TCP 6100 text commands, OSC (UDP), webhooks; atomic Show saves and event log.
- **Trio (`/trio`)** – graphics operator workstation: selecting and filling pages, TAKE / CONTINUE / OUT, preview, Rundown, carousels, macros; layout adapts to phones and tablets.
- **Output (`/output`)** – transparent 1920×1080 page rendered by `renderer.js`; parameters select layers, bus (`bus=preview`, `bus=ch-N`), background, Fill / Key mode for switchers, reduced frame rate for channels without GPU.
- **`vizrs-shell`** *(native window)* – native window (Tauri 2) for Trio and output: menu, multi-monitor, tray icon, global shortcuts, login with token or panel account; `vizrs trio|output|artist` also opens a chromeless Chromium/Edge window.
- **`vizrs-render`** *(CLI only)* – native CPU renderer (tiny-skia, rustybuzz) without a browser: frame stream for channel playout (`stream`), thumbnails (`thumb`), graphics bounding boxes (`bounds`); supports 2D motion presets and WebP images.
- **`/artist`** – former web scene editor, frozen (new design features are only in VizRS CG Artist).
- Distribution: binaries, `.deb` / `.rpm` / AppImage, Windows installer, Docker image `ghcr.io/sdorpl/vizrs` (~3 MB, amd64 / arm64).

**Graphics: scenes and pages**

- **Scenes** (templates) have nodes, fillable fields, and animations with pause points: in (TAKE), subsequent phases (CONTINUE), out (OUT). **Pages** are numbered scene fills (e.g., `TAKE 7510`).
- **Layers** (`back`, `main`, `front`, custom `z<N>_…`) – graphics on different layers play simultaneously, on the same layer they replace each other; changing a template's layer in Trio moves the graphic without interrupting animation.
- **Text**: field fitting (`textFit`), Polish typography (non-breaking spaces), RichText, automatic abbreviation replacement; backgrounds and frames adapt to text, masks clip slide-ins.
- **Dock**: a scene shifts away from other lower thirds on air based on their current bounding box.
- **Motion presets**: ins, outs, loops, and cascades without manual keyframes.
- **Ticker** – scrolling tape (`crawl`) and boards (`roll`, `wipe`, `whip`) with categories; messages updated on the fly.
- **Clocks, stopwatches, countdowns** (including to the start of the next program) and locally generated **QR codes**.
- **`.cgpack` packages** – export and import of scenes, pages, graphics, and fonts with an import plan (no duplicates).

**On-air and control**

- TAKE, CONTINUE, OUT, CLEAR, UPDATE (swap content without re-animating), ARM to the preview output (`bus=preview`) before going on air.
- **Channel buses** – up to 64 independent buses (`@N` in TCP, `?channel=N`, `bus=ch-N`): shared pages, separate layers, Rundowns, and carousels; used by CG Playout for multi-channel setups.
- **Rundown** (manual queue with NEXT / F8), **carousels** (timed page loop driven by the server), **macros** (command sequences with delays).
- **Page schedule rules** (`playout`) – e.g. "60 s before program end"; read by CG Playout.
- External control: HTTP API, TCP 6100, OSC, state variables for Companion / Stream Deck (`/api/variables`), `onAir` / `offAir` / `error` webhooks.

**Security**

- Two tokens: **operator** (full control) and **output** (read-only: `/output`, events, fonts, graphics – for OBS and panel preview).
- Optional **login with VizRS CG Playout panel accounts** (Trio and Artist), session checked against the panel every 15 s.
- Token brute-force throttling, cross-origin request blocking, connection limits, audit log, revision check on concurrent edits.

**Limits**: does not output SDI / NDI / SRT / RTMP (output is the `/output` page or raw `vizrs-render` frames); no built-in TLS (expose via reverse proxy); Rundown does not advance by clock on its own; does not fetch RSS feeds for the ticker; no 3D graphics and no audio.

### 2.2. VizRS CG Artist – scene editor

Documentation: [`docs/DOKUMENTACJA.md`](https://github.com/sdorpl/VizRS-CG-Artist/blob/main/docs/DOKUMENTACJA.md).

Desktop application for the graphics designer (equivalent to the Artist editor): designs and animates scenes that CG System later plays.
By default it runs fully locally without a server; it can also work directly against a remote `vizrs` server.

**Components**

- **`vizrs-cg-artist`** – Tauri 2 app (WebKitGTK 4.1 / WebView2 / WKWebView); each window has a local server on `127.0.0.1` (fixed port in 20000–31999) that serves the UI and proxies to the local store or a remote server. The local store runs in a separate windowless process (`--store-daemon`), shared by local windows.
- **Editor window** (1:1 canvas, scene tree, properties, timeline, system menus, shortcuts) and **"Connect to server" window** (up to 20 saved servers, token or panel account).
- Separate instances (since 26.12.4): each window has its own working mode (local or another server), several independent local windows on one data directory (scene locks), shared element clipboard; opening a `.cgpack` file passes it to the running window.
- Packages: `.deb`, `.rpm`, AppImage, `.msi`, `.exe`, `.dmg` (no Docker).

**Features**

- **Canvas**: multi-select and bulk editing, resize and rotation handles, alignment and distribution, cross-scene clipboard, inline text editing on canvas, per-corner rounding.
- **Guides and preview backgrounds**: grids, safe zones (EBU R 95, 4:3, 14:9), backdrops (solid color, chroma key, checkerboard).
- **Timeline**: motion presets (in, loop, out, text animations) and property keyframes in one view; exploding a preset into keyframes and creating a preset from selected keyframes; masks from another node.
- **Reference scenes and dock**: other project scenes in the background (by layer), spacing measurement (Alt), collision warnings; dock rules with motion preview and drag-to-set offset.
- **Local store** in server format (`show.json`, `assets/`, presets) validated by `vizrs-model`; directory lock against concurrent server access, backups on every save, working copies for crash recovery.
- **Deploy to server**: per-scene status (new, modified, foreign, name conflict, on air) and deploying selected scenes with assets, with revision check; token or account session stays in the app and never reaches the web page.
- **`.cgpack`**: package export and import with conflict resolution plan; deduplication of graphics and fonts.
- Linux: WebKitGTK acceleration modes for NVIDIA, fractional scaling (XWayland), dark theme.

**Limits**: does not play out graphics and does not provide `/output`; has no Trio (pages, Rundowns, carousels, macros); has no knowledge of channels, schedules, or live; does not connect to ErsatzTV, OBS, or Companion. Windows and macOS installers are unsigned.

### 2.3. VizRS CG Playout – playout automation and channel panel

Documentation: [`docs/DOKUMENTACJA.md`](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/DOKUMENTACJA.md) (sidecar §1–§8, panel §9–§15), [`docs/API.md`](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/API.md), [`docs/GUIDE.en.md`](https://github.com/sdorpl/VizRS-CG-Playout/blob/main/docs/GUIDE.en.md).

Playout product built around unmodified ErsatzTV: ErsatzTV manages the media database, schedule, and transcoding, while CG Playout adds VizRS graphics into channel video, studio channel takeovers, and a panel for running the station. One version and one release for all components.

**Components**

- **`vizrs-cg`** (sidecar, Rust) *(CLI + API, no own UI)* – sends graphics commands to CG System based on what is playing in the schedule; runs the channel renderer (headless Chromium or `vizrs-render`), ticker tape, graphics zones, live receivers; exposes Live API (`:7700`) to the panel.
- **`vizrs-ffmpeg`** – wrapper replacing ffmpeg in the ErsatzTV container: burns graphics and watermarks into channel video, switches the channel to a live feed (takeover) without interrupting viewers.
- **`vizrs-etv-client`** – ErsatzTV "script" item client: passes item data (title, next item, times) to the sidecar.
- **VizRS Bridge** (C# / .NET 10) – plugin loaded into ErsatzTV legacy: executes whitelisted MediatR commands (channels, schedules, playouts, media, sessions); does not modify ErsatzTV code.
- **`vizrs-live`** *(CLI + web)* – panel server (Rust, zero dependencies) with built-in SPA, operator accounts, and proxy to the bridge and sidecar (`:8090`).
- **Panel window** (`panel/desktop/`, Tauri 2: AppImage, Windows installer, macOS `.dmg`) *(native window)* – native client for the server's channel panel for the operator workstation: token and account session stay in the app; stream preview (bundled GStreamer) and VizRS graphics via local proxy.
- **Viewer proxy** (Caddy, `:8409`) – exposes only HLS / TS streams, M3U playlists, XMLTV EPG, and HDHomeRun; legacy web GUI and bridge are blocked.
- Docker images: `vizrs-cg`, `vizrs-seed` (seed data), `vizrs-live`, `vizrs-live-legacy` (ErsatzTV with bridge); compose stack with `grafika` and `ingest` profiles.

**Graphics in channel video**

- Commands at the start and end of each item (TAKE / UPDATE / OUT) with schedule data: `{title}`, `{next_title}`, `{next_start_iso}` (countdown to the next program), and more.
- Graphics removed during commercials and restored with the first regular program.
- **Secondary events** – lower thirds and promos at a given second of an item, for a specific item or file path, with a validity period; approved by an administrator.
- Automatic graphics zones (`area: auto`) – overlay draws only where graphics are present (less CPU); native renderer for simple pages, Chromium for effects `vizrs-render` cannot render.
- ErsatzTV **watermarks** drawn above VizRS graphics; page thumbnails selectable in the panel.

**Live ingest – studio on air**

- Channel takeover via RTMP / SRT feed, RTSP / HLS link, or YouTube stream (account cookie refresh via yt-dlp); input selection in the panel.
- **TAKE OFF / PUT ON AIR** – operator decides whether the studio goes on air; separate graphics and watermark during live (program vs studio outside a program).
- **LIVE programs in schedule** – scheduled live items with a fallback slate when the studio is not broadcasting; live runs at channel resolution.

**Channel panel (MCR)**

- **On air**: what is playing now and next on each channel, progress bar, VizRS layers with Continue / Take off / Take page buttons, take off all graphics, start / restart / stop playout, `/output` graphics preview and channel stream preview, **multiview** (0–16 previews).
- **Schedule**: channels (numbering, logo), classic and block schedules, day templates, deco, calendar, playouts, CSV / XML import, schedule validation (gaps, overlaps, missing files, ending playouts), EPG guide.
- **Media**: libraries, external sources (Jellyfin, Emby, Plex), media browser with direct playback, collections, playlists, fillers, watermarks, encoding profiles (x264, NVENC, QSV, VAAPI).
- **As-run and logs**: what actually aired (items, graphics pages, takeovers) and playout system logs on a single timeline, CSV export.
- **Accounts and alerts**: admin and operator accounts (initial setup with a code from the log), shared login across the suite (Trio, Artist), panel alerts (visual and audio) and alert webhook.
- Stream preview in browser and window (MSE: H.264, AAC, HEVC, and AC-3 where the browser decodes them).

**Limits**: does not modify ErsatzTV code and does not write to its database (everything goes through the bridge); no built-in TLS (panel behind reverse proxy); ingest does not transcode the studio feed (requires H.264 + AAC); one live feed per channel at a time; does not edit config files on volumes.

### 2.4. Native applications – Linux, Windows, macOS

The suite has three desktop apps on **Tauri 2** and the **VizRS AppManager** launcher on egui (no WebView, [PLAN-appmanager.md](PLAN-appmanager.md)), which installs, updates, and launches them. Tauri windows use the system web engine: **WebKitGTK 4.1** (Linux), **WebView2** (Windows), and **WKWebView** (macOS). Suite servers (`vizrs`, `vizrs-cg`, `vizrs-live`) and ErsatzTV run separately – the desktop apps either start a local server or connect to a remote server through an embedded proxy that holds the token or account session (the web page inside the window never sees them).

| App | Suite application | Purpose | Linux | Windows | macOS |
|---|---|---|---|---|---|
| **VizRS Trio** (`vizrs-shell`) | CG System | Trio and output preview window; without a remote server, starts local `vizrs` as a separate process (a window crash does not drop air); with `--connect`, connects to a remote server (token or panel account); tray, global shortcuts TAKE / CONTINUE / OUT, multi-monitor | AppImage `VizRS-Trio-…-x86_64.AppImage`, `vizrs_…_amd64.deb`, `vizrs-…-1.x86_64.rpm` (since 26.11.17), `.tar.gz` archive (x86_64) | installer `VizRS-Trio-…-windows-x86_64-setup.exe` (Start Menu, per-user or all users), `.zip` archive | `VizRS-Trio-…-macos-arm64.dmg` with **VizRS Trio.app** (Apple Silicon, since 26.11.15) and `…-macos-x86_64.dmg` (Intel, since 26.12.1), `.tar.gz` archive with binaries |
| **VizRS CG Artist** (`vizrs-cg-artist`) | CG Artist | scene and animation editor; runs locally without a server or on a remote `vizrs` server; opens `.cgpack` files | `.deb`, `.rpm`, AppImage (x86_64) | `.msi` and `.exe` installer (x86_64) | `.dmg` (Apple Silicon – `_aarch64.dmg`, Intel – `_x64.dmg` since 26.12.1) |
| **VizRS CG Playout window** (`vizrs-cg-playout`, until 26.11.38 `vizrs-live-desktop`) | CG Playout | native client for the server's channel panel (token or operator account); stream preview (bundled GStreamer) and VizRS `/output` graphics via local proxy, Trio and links open in system browser | `VizRS-CG-Playout-…-amd64.deb`, `…-x86_64.rpm` (since 26.11.41), AppImage `VizRS-CG-Playout-…-x86_64.AppImage` | installer `VizRS-CG-Playout-…-windows-x86_64-setup.exe` (since 26.11.39; all users since 26.11.41) | `VizRS-CG-Playout-…-macos-arm64.dmg` (Apple Silicon, since 26.11.39) and `…-macos-x86_64.dmg` (Intel, since 26.12.1) |
| **VizRS AppManager** (`vizrs-appmanager`) | hub (`appmanager/`) | launcher: installs (system-wide), updates, and launches the three apps above from their GitHub releases, packages verified with SHA-256; egui interface (no WebView) matching suite styling | `vizrs-appmanager_…_amd64.deb`, `vizrs-appmanager-…-1.x86_64.rpm`, AppImage `VizRS-AppManager-…-x86_64.AppImage` (since 26.11.2), `.tar.gz` | installer `VizRS-AppManager-…-windows-x86_64-setup.exe` (Start Menu, since 26.11.3), `.zip` archive | `.dmg` (Apple Silicon; Intel since 26.12.4) |

**CLI + web only components (no native window):** started from the command line, as a service, or in Docker, and operated via browser or API.

| Component | Application | Operation | Systems |
|---|---|---|---|
| `vizrs` server | CG System | CLI (`vizrs serve`, options and `VIZRS_*` env vars) + web: Trio `/trio`, output `/output`, frozen `/artist` in browser | Linux, Windows, macOS (archives, systemd / launchd / NSSM service), Docker |
| `vizrs-render` | CG System | CLI only (`stream`, `thumb`, `bounds`), no UI – launched by sidecar | Linux, in `vizrs-cg` image |
| `vizrs-cg` sidecar (+ `vizrs-ffmpeg`, `vizrs-etv-client`) | CG Playout | CLI / service + Live API HTTP `:7700`, no own UI – operated via panel | Linux x86_64 / arm64 (archives), Docker |
| `vizrs-live` panel server | CG Playout | CLI (options and `VIZRS_LIVE_*` env vars) + web: channel panel in browser (`:8090`); native window on Linux, Windows, and macOS (since 26.11.39) | Linux x86_64 / arm64 (archives), Docker; panel in browser on any OS |
| VizRS Bridge | CG Playout | no UI – plugin inside ErsatzTV process, HTTP `/vizrs-bridge/*` | Docker (`vizrs-live-legacy`) |
| ErsatzTV legacy / Next | external | legacy web GUI (operator works in VizRS panel; blocked for viewers) | Docker |

Notes:

- **UI languages** (since VizRS CG System 26.11.19, VizRS CG Artist 26.11.16, VizRS CG Playout 26.11.44): web pages and windows are in Polish or English – language is detected from the browser or OS, and selected from the list on the page (Trio, Artist, panel) or in the window menu **Widok → Język · Language** (one choice for all windows on the machine). Adding a new language means adding an `i18n-<code >.js` dictionary in each application ([PLAN-i18n.md](PLAN-i18n.md), interface – `STYKI.md` §9).
- **Without a native window**, everything works in a browser: Trio and `/output` from the `vizrs` server, the channel panel from the `vizrs-live` server. `vizrs trio|output|artist` also opens a chromeless Chromium / Edge app window (all platforms), and `vizrs-app` on Windows launches it from a shortcut without a console window.
- **CG Playout panel window** has been released for all three platforms since 26.11.39, and as `.deb` and `.rpm` (Linux) since 26.11.41; the NSIS installer installs for all users (Program Files); 26.11.39–26.11.40 installed per-user – uninstall that copy.
- **VizRS AppManager** picks the first available package for the OS from the release (Linux: `.deb` or `.rpm`, then AppImage; Windows: `.msi`, Inno installer, NSIS; macOS: `.dmg`), verifies it against `SHA256SUMS.txt`, and installs it system-wide (pkexec / UAC / `/Applications`) without installer windows; it does not replace a running app. It also recognises installations made outside it and under former names (AppImage from Gear Lever, the `viz-rs-live` package, "VizRS Live" in Programs and Features, an `.app` outside `/Applications`). Since 26.12.3 it also updates itself from `appmanager-v*` releases (package in the format it was installed with, then a restart).
- **Signing:** Windows installers and macOS packages are unsigned (SmartScreen and Gatekeeper warn on first launch) – no Authenticode / Apple Developer ID certificates.
- **Linux:** windows require system WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`); AppImage is built on Ubuntu 22.04 (older glibc). Shared window modules (`gpu.rs`, `scale.rs`, `screen.rs`) select acceleration for NVIDIA GPUs and handle fractional scaling (XWayland under KDE).
- **Servers across platforms:** `vizrs` (CG System) runs on Linux, Windows, and macOS (archives, systemd / launchd / NSSM service) and in Docker; `vizrs-cg` sidecar and `vizrs-live` panel – Linux only (x86_64, arm64) and Docker images; the production stack is Linux with Docker.

Sections 3–9 of the Polish [README](README.md) (who talks to whom, interfaces, shared code, tech stack, production stack and ports, glossary, work status) and the developer documentation are available in Polish only.

## License

MIT – [LICENSE](LICENSE). The suite integrates with [ErsatzTV](https://ersatztv.org) (legacy: zlib, Next: MIT) and contains none of its code – powered by ErsatzTV.
