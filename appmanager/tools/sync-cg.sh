#!/bin/sh
# Pliki VizRS AppManagera wspólne z oknami pakietu – kopia ze źródła w VizRS CG System (nie edytuj w kopii):
#   src/lang.rs               ← source/shell/src/lang.rs (język tekstów okna, plik `lang`, VIZRS_LANG)
#   tools/i18n-extract.mjs    ← source/tools/i18n-extract.mjs (słownik i18n-<język>.js; i18n/ należy do AppManagera)
#   packaging/appimage-update-info.sh ← deploy/appimage/update-info.sh (.upd_info i .zsync AppImage AppManagera)
#   assets/fonts/inter-*.ttf  ← source/web/fonts/inter/inter-{latin,latin-ext}-{400,600,700}-normal.woff2 (czcionka
#                               stron pakietu; egui czyta TTF, więc kopia to rozpakowany woff2 – przy zmianie źródła
#                               potrzebny Node.js z pakietem npm wawoff2: WAWOFF2_DIR=<katalog z node_modules/wawoff2>);
#                               assets/fonts/SOURCES.sha256 – sumy plików źródłowych (--check porównuje je bez Node.js),
#                               assets/fonts/OFL-Inter.txt ← source/web/fonts/inter/LICENSE.txt
#   tools/sync-cg.sh [KATALOG-CG-SYSTEM]          – skopiuj
#   tools/sync-cg.sh --check [KATALOG-CG-SYSTEM]  – sprawdź, że kopie są identyczne ze źródłem (CI)
# Domyślnie ../../VizRS CG System (obok repozytorium centrum). Wersja źródła: CG_SYSTEM (pełny commit – CI pobiera go
# do --check). Plan: ../PLAN-i18n.md (I6).
set -e
CHECK=
[ "$1" = --check ] && { CHECK=1; shift; }
TOP="$(cd "$(dirname "$0")/.." && pwd)"
CG="${1:-$TOP/../../VizRS CG System}"
[ -f "$CG/source/shell/src/lang.rs" ] || { echo "Brak źródła CG System: $CG" >&2; exit 2; }
FILES="source/shell/src/lang.rs:src/lang.rs source/tools/i18n-extract.mjs:tools/i18n-extract.mjs deploy/appimage/update-info.sh:packaging/appimage-update-info.sh source/web/fonts/inter/LICENSE.txt:assets/fonts/OFL-Inter.txt"
# czcionka Inter (PLAN-ui U1): grubości używane w oknie (400 tekst, 600 przyciski i etykiety, 700 nagłówki i logo)
FONT_SRC="$CG/source/web/fonts/inter"
FONT_DST="$TOP/assets/fonts"
FONTS="inter-latin-400-normal inter-latin-ext-400-normal inter-latin-600-normal inter-latin-ext-600-normal inter-latin-700-normal inter-latin-ext-700-normal"
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
# „suma  plik”: Git Bash na Windows wypisuje „suma *plik”, a checkout może mieć CRLF – oba ujednolicone
font_sums() { (cd "$FONT_SRC" && for f in $FONTS; do sha256 "$f.woff2"; done) | tr -d '\r' | sed 's/ \*/  /'; }
saved_sums() { tr -d '\r' < "$FONT_DST/SOURCES.sha256"; }

if [ -n "$CHECK" ]; then
  bad=0
  for p in $FILES; do
    cmp -s "$CG/${p%%:*}" "$TOP/${p#*:}" || { echo "różni się: ${p#*:}" >&2; bad=1; }
  done
  [ "$(font_sums)" = "$(saved_sums)" ] || { echo "różni się: assets/fonts/ (czcionka Inter w CG System zmieniona – tools/sync-cg.sh z WAWOFF2_DIR)" >&2; bad=1; }
  for f in $FONTS; do [ -s "$FONT_DST/$f.ttf" ] || { echo "brak: assets/fonts/$f.ttf" >&2; bad=1; }; done
  [ $bad = 0 ] && echo "lang.rs, i18n-extract.mjs, appimage-update-info.sh i czcionka Inter zgodne z CG System ($(git -C "$CG" describe --tags --always 2>/dev/null || echo '?'))"
  exit $bad
fi

for p in $FILES; do cp "$CG/${p%%:*}" "$TOP/${p#*:}"; done
if [ "$(font_sums)" != "$(saved_sums)" ]; then
  [ -n "$WAWOFF2_DIR" ] && [ -d "$WAWOFF2_DIR/node_modules/wawoff2" ] || {
    echo "Czcionka Inter w CG System inna niż w assets/fonts/ – ustaw WAWOFF2_DIR (npm i wawoff2 w osobnym katalogu)" >&2; exit 2; }
  for f in $FONTS; do
    node -e 'const [m, i, o] = process.argv.slice(1); require(m).decompress(require("fs").readFileSync(i)).then((b) => require("fs").writeFileSync(o, Buffer.from(b)));' \
      "$WAWOFF2_DIR/node_modules/wawoff2" "$FONT_SRC/$f.woff2" "$FONT_DST/$f.ttf"
  done
  font_sums > "$FONT_DST/SOURCES.sha256"
fi
git -C "$CG" rev-parse HEAD > "$TOP/CG_SYSTEM"
echo "Skopiowano z CG System $(git -C "$CG" describe --tags --always 2>/dev/null || echo '?') – sprawdź: git diff --stat"
