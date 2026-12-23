# Składniki zewnętrzne – VizRS AppManager

| Składnik | Licencja | Gdzie |
|---|---|---|
| Czcionka [Inter](https://github.com/rsms/inter) (grubości 400, 600, 700; podzbiory latin i latin-ext – te same pliki co na stronach pakietu, z VizRS CG System, rozpakowane z woff2), © The Inter Project Authors | SIL Open Font License 1.1 | `assets/fonts/`, tekst licencji: `assets/fonts/OFL-Inter.txt` (kopia z CG System); wbudowana w program |
| Crate'y Rusta z `Cargo.lock` (egui / eframe, wgpu – Windows, tray-icon, ureq, rustls, serde_json, png i ich zależności) | MIT / Apache-2.0 i zgodne | zależności kompilacji |

Ikony aplikacji (`assets/icons/`) pochodzą z repozytoriów pakietu VizRS (MIT). Sposób działania wzorowany na
[storytold/craft-launcher](https://github.com/storytold/craft-launcher) (MIT / Apache-2.0) – bez kopiowania kodu.
