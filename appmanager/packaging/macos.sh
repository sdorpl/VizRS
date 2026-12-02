#!/bin/sh
# Paczka macOS VizRS AppManagera: „VizRS AppManager.app” w obrazie VizRS-AppManager-<wersja>-macos-<arch>.dmg
# (<arch> = arm64 na Apple Silicon, x86_64 na Intel – architektura maszyny budującej, jak w src/selfupdate.rs)
# (podpis ad hoc, bez Apple Developer ID – Gatekeeper pyta przy pierwszym uruchomieniu). Wymaga macOS (sips, iconutil, hdiutil).
# Użycie: packaging/macos.sh ŚCIEŻKA/vizrs-appmanager WERSJA [katalog-wyjściowy]
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="$1"; VER="$2"; OUT="${3:-.}"
[ -x "$BIN" ] && [ -n "$VER" ] || { echo "Użycie: $0 vizrs-appmanager wersja [wyjście]" >&2; exit 1; }
case "$VER" in *[!0-9A-Za-z.-]*|-*) echo "macos.sh: zła wersja: $VER" >&2; exit 1 ;; esac
NUM=${VER%%-*}
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
STAGE="$TMP/stage"; APP="$STAGE/VizRS AppManager.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m755 "$BIN" "$APP/Contents/MacOS/vizrs-appmanager"
# ikona .icns z PNG 256 px
IS="$TMP/am.iconset"; mkdir -p "$IS"
for s in 16 32 64 128 256; do sips -z $s $s "$HERE/../assets/icons/appmanager.png" --out "$IS/icon_${s}x${s}.png" >/dev/null; done
cp "$IS/icon_32x32.png" "$IS/icon_16x16@2x.png"; cp "$IS/icon_64x64.png" "$IS/icon_32x32@2x.png"; cp "$IS/icon_256x256.png" "$IS/icon_128x128@2x.png"
rm "$IS/icon_64x64.png"
iconutil -c icns "$IS" -o "$APP/Contents/Resources/appmanager.icns"
cat > "$APP/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>pl</string>
  <key>CFBundleDisplayName</key><string>VizRS AppManager</string>
  <key>CFBundleName</key><string>VizRS AppManager</string>
  <key>CFBundleExecutable</key><string>vizrs-appmanager</string>
  <key>CFBundleIdentifier</key><string>pl.vizrs.AppManager</string>
  <key>CFBundleIconFile</key><string>appmanager</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$NUM</string>
  <key>CFBundleVersion</key><string>$NUM</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
P
plutil -lint "$APP/Contents/Info.plist" >/dev/null
codesign --force --sign - --identifier pl.vizrs.AppManager "$APP"
codesign --verify --deep --strict "$APP"
"$APP/Contents/MacOS/vizrs-appmanager" --version
ln -s /Applications "$STAGE/Applications"
case "$(uname -m)" in arm64) ARCH=arm64 ;; x86_64) ARCH=x86_64 ;; *) echo "macos.sh: nieznana architektura $(uname -m)" >&2; exit 1 ;; esac
DMG="$OUT/VizRS-AppManager-$VER-macos-$ARCH.dmg"
rm -f "$DMG"
# hdiutil na runnerach macOS potrafi zwrócić „Resource temporarily unavailable” – do trzech prób
for i in 1 2 3; do
  rm -f "$DMG"
  hdiutil create -volname "VizRS AppManager $VER" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null && hdiutil verify "$DMG" >/dev/null && break
  [ "$i" = 3 ] && { echo "macos.sh: hdiutil nie utworzył obrazu" >&2; exit 1; }
  sleep 5
done
echo "$DMG"
