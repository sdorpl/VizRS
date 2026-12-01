#!/bin/sh
# Pliki VizRS AppManagera wspólne z oknami pakietu – kopia ze źródła w VizRS CG System (nie edytuj w kopii):
#   src/lang.rs               ← source/shell/src/lang.rs (język tekstów okna, plik `lang`, VIZRS_LANG)
#   tools/i18n-extract.mjs    ← source/tools/i18n-extract.mjs (słownik i18n-<język>.js; i18n/ należy do AppManagera)
#   packaging/appimage-update-info.sh ← deploy/appimage/update-info.sh (.upd_info i .zsync AppImage AppManagera)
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
FILES="source/shell/src/lang.rs:src/lang.rs source/tools/i18n-extract.mjs:tools/i18n-extract.mjs deploy/appimage/update-info.sh:packaging/appimage-update-info.sh"

if [ -n "$CHECK" ]; then
  bad=0
  for p in $FILES; do
    cmp -s "$CG/${p%%:*}" "$TOP/${p#*:}" || { echo "różni się: ${p#*:}" >&2; bad=1; }
  done
  [ $bad = 0 ] && echo "lang.rs, i18n-extract.mjs i appimage-update-info.sh zgodne z CG System ($(git -C "$CG" describe --tags --always 2>/dev/null || echo '?'))"
  exit $bad
fi

for p in $FILES; do cp "$CG/${p%%:*}" "$TOP/${p#*:}"; done
git -C "$CG" rev-parse HEAD > "$TOP/CG_SYSTEM"
echo "Skopiowano z CG System $(git -C "$CG" describe --tags --always 2>/dev/null || echo '?') – sprawdź: git diff --stat"
