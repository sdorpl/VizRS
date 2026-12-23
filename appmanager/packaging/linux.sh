#!/bin/sh
# Paczki Linux VizRS AppManagera z gotowej binarki: vizrs-appmanager_<wersja>_amd64.deb, vizrs-appmanager-<wersja>-1.x86_64.rpm
# (gdy jest rpmbuild), VizRS-AppManager-<wersja>-x86_64.AppImage i archiwum VizRS-AppManager-<wersja>-linux-x86_64.tar.gz.
# Program w /usr/bin, wpis w menu, ikona. appimagetool: $APPIMAGETOOL albo pobierany (jak deploy/appimage/build.sh CG System).
# AppImage z informacją o aktualizacji i .zsync (appimage-update-info.sh – kopia z CG System) – gdy jest zsyncmake
# (w CI wymagany: VIZRS_ZSYNC=1).
# Zależności: biblioteki, które okno (winit, glutin) wczytuje dopiero w działaniu – `ldd` ich nie pokazuje; bez
# libxkbcommon-x11, libXcursor i libXi okno na X11 się nie otwiera. Te same instaluje test zasobnika w appmanager.yml.
# Użycie: packaging/linux.sh ŚCIEŻKA/vizrs-appmanager WERSJA [katalog-wyjściowy]
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="$(realpath "$1")"; VER="$2"; OUT="$(realpath -m "${3:-.}")"
[ -x "$BIN" ] && [ -n "$VER" ] || { echo "Użycie: $0 vizrs-appmanager wersja [wyjście]" >&2; exit 1; }
case "$VER" in *[!0-9A-Za-z.-]*|-*) echo "linux.sh: zła wersja: $VER" >&2; exit 1 ;; esac
mkdir -p "$OUT"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
R="$TMP/root"
mkdir -p "$R/usr/bin" "$R/usr/share/applications" "$R/usr/share/icons/hicolor/256x256/apps" "$R/usr/share/doc/vizrs-appmanager"
install -m755 "$BIN" "$R/usr/bin/vizrs-appmanager"
install -m644 "$HERE/../assets/icons/appmanager.png" "$R/usr/share/icons/hicolor/256x256/apps/vizrs-appmanager.png"
cat > "$R/usr/share/applications/vizrs-appmanager.desktop" <<D
[Desktop Entry]
Type=Application
Name=VizRS AppManager
Comment=Instalacja, aktualizacja i uruchamianie aplikacji pakietu VizRS
Exec=/usr/bin/vizrs-appmanager
Icon=vizrs-appmanager
Terminal=false
Categories=AudioVideo;Video;Utility;
StartupWMClass=vizrs-appmanager
D
cp "$HERE/../THIRD-PARTY.md" "$HERE/../assets/fonts/OFL-Inter.txt" "$R/usr/share/doc/vizrs-appmanager/"

# .deb
mkdir -p "$R/DEBIAN"
cat > "$R/DEBIAN/control" <<C
Package: vizrs-appmanager
Version: $VER
Section: video
Priority: optional
Architecture: amd64
Maintainer: VizRS <noreply@github.com>
Depends: libc6, libgl1, libxkbcommon0, libxkbcommon-x11-0, libxcursor1, libxi6
Recommends: policykit-1 | pkexec
Installed-Size: $(du -ks "$R/usr" | cut -f1)
Homepage: https://github.com/sdorpl/VizRS
Description: VizRS AppManager – aplikacje pakietu VizRS w jednym miejscu
 Instaluje (systemowo), aktualizuje i uruchamia okna pakietu VizRS: VizRS Trio,
 VizRS CG Artist i okno panelu VizRS CG Playout, z ich wydań na GitHubie
 (paczki sprawdzane sumą SHA-256).
C
find "$R" -type d -exec chmod 755 {} +
find "$R/usr" -type f -exec chmod 644 {} +
chmod 755 "$R/usr/bin/vizrs-appmanager"
dpkg-deb --root-owner-group -Zxz --build "$R" "$OUT/vizrs-appmanager_${VER}_amd64.deb" >/dev/null
rm -rf "$R/DEBIAN"

# .rpm (Fedora / openSUSE), gdy jest rpmbuild
if command -v rpmbuild >/dev/null; then
  RPMVER=$(printf %s "$VER" | tr - '~')
  cat > "$TMP/am.spec" <<SPEC
Name: vizrs-appmanager
Version: $RPMVER
Release: 1
Summary: VizRS AppManager – aplikacje pakietu VizRS w jednym miejscu
License: MIT
URL: https://github.com/sdorpl/VizRS
BuildArch: x86_64
Requires: libglvnd-glx, libxkbcommon, libxkbcommon-x11, libXcursor.so.1()(64bit), libXi.so.6()(64bit)
Recommends: polkit
AutoReqProv: no
%description
Instaluje (systemowo), aktualizuje i uruchamia okna pakietu VizRS z ich wydań na GitHubie.
%install
cp -a $R/. %{buildroot}/
%files
%attr(755,root,root) /usr/bin/vizrs-appmanager
/usr/share/applications/vizrs-appmanager.desktop
/usr/share/icons/hicolor/256x256/apps/vizrs-appmanager.png
%doc /usr/share/doc/vizrs-appmanager/THIRD-PARTY.md
%doc /usr/share/doc/vizrs-appmanager/OFL-Inter.txt
SPEC
  rpmbuild --quiet --define "_topdir $TMP/build" --define "_build_id_links none" -bb "$TMP/am.spec"
  cp "$TMP"/build/RPMS/x86_64/vizrs-appmanager-*.rpm "$OUT/vizrs-appmanager-$VER-1.x86_64.rpm"
fi

# AppImage: sam program (egui bez WebKitGTK i GStreamera – biblioteki OpenGL i xkbcommon z systemu), wpis i ikona
TOOL="${APPIMAGETOOL:-$TMP/appimagetool}"
if [ ! -x "$TOOL" ]; then
  curl -fsSL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
D="$TMP/VizRS-AppManager.AppDir"
mkdir -p "$D/usr/bin"
install -m755 "$BIN" "$D/usr/bin/vizrs-appmanager"
cat > "$D/AppRun" <<'S'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/vizrs-appmanager" "$@"
S
chmod 755 "$D/AppRun"
cp "$HERE/../assets/icons/appmanager.png" "$D/vizrs-appmanager.png"
sed 's#^Exec=.*#Exec=AppRun#' "$R/usr/share/applications/vizrs-appmanager.desktop" > "$D/vizrs-appmanager.desktop"
ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$D" "$OUT/VizRS-AppManager-$VER-x86_64.AppImage" >/dev/null 2>&1 ||
  ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$D" "$OUT/VizRS-AppManager-$VER-x86_64.AppImage"
chmod 755 "$OUT/VizRS-AppManager-$VER-x86_64.AppImage"
# aktualizacja przez Gear Lever / AppImageUpdate – ta sama informacja co w AppImage aplikacji pakietu
if [ -n "$VIZRS_ZSYNC" ] || command -v zsyncmake >/dev/null; then
  "$HERE/appimage-update-info.sh" "$OUT/VizRS-AppManager-$VER-x86_64.AppImage" \
    'gh-releases-zsync|sdorpl|VizRS|latest|VizRS-AppManager-*-x86_64.AppImage.zsync'
else
  echo "linux.sh: bez zsyncmake – AppImage bez informacji o aktualizacji" >&2
fi

# archiwum
A="$TMP/VizRS-AppManager-$VER-linux-x86_64"
mkdir -p "$A"
cp "$BIN" "$A/vizrs-appmanager"
cp "$HERE/../THIRD-PARTY.md" "$HERE/../assets/fonts/OFL-Inter.txt" "$A/"
tar -C "$TMP" -czf "$OUT/VizRS-AppManager-$VER-linux-x86_64.tar.gz" "VizRS-AppManager-$VER-linux-x86_64"
ls -1 "$OUT"
