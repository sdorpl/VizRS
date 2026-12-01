#!/bin/sh
# Bramka języków interfejsu VizRS AppManagera: każdy słownik `i18n/i18n-<język>.js` ma przekład każdego tekstu z polską
# literą (tools/i18n-extract.mjs check). Źródła: `lang::t/tf/tr("…")` w src/ i wszystkie napisy src/catalog.rs (opisy
# aplikacji). Nowy język: `node tools/i18n-extract.mjs missing i18n/i18n-<kod>.js src src/catalog.rs` → przekład →
# `merge` → słownik w `lang::init` (src/main.rs). Plan: ../PLAN-i18n.md (I6).
set -e
cd "$(dirname "$0")/.."
bad=0
for d in i18n/i18n-*.js; do
  node tools/i18n-extract.mjs check "$d" src src/catalog.rs || bad=1
done
exit $bad
