#!/bin/sh
# Construye el AppImage del launcher desde la fuente de `launcher/`.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out=${1:-$root/VI-LAUNCHER-x86_64.AppImage}
work=$root/target/appimage
pkg=$root/launcher/packaging/appimage
appdir=$work/AppDir

cargo build --release --manifest-path "$root/launcher/Cargo.toml"

rm -rf "$work"
mkdir -p \
  "$appdir/usr/bin" \
  "$appdir/usr/share/applications" \
  "$appdir/usr/share/icons/hicolor/256x256/apps"

cp "$root/launcher/target/release/victory-launcher" "$appdir/usr/bin/victory-launcher"
chmod 755 "$appdir/usr/bin/victory-launcher"

cp "$pkg/AppRun" "$appdir/AppRun"
chmod 755 "$appdir/AppRun"
cp "$pkg/victory-launcher.desktop" "$appdir/victory-launcher.desktop"
cp "$pkg/victory-launcher.desktop" "$appdir/usr/share/applications/"
cp "$pkg/victory-launcher.svg" "$appdir/"
cp "$pkg/victory-launcher.png" "$appdir/"
cp "$pkg/victory-launcher.png" \
  "$appdir/usr/share/icons/hicolor/256x256/apps/"
ln -sf victory-launcher.png "$appdir/.DirIcon"

chmod -R a+rX "$appdir"

tool=${APPIMAGETOOL:-$HOME/AppImages/.victory-appimage/tools/appimagetool-x86_64.AppImage}
if [ ! -x "$tool" ]; then
  tool=$work/appimagetool-x86_64.AppImage
  echo "descargando appimagetool…"
  curl -fsSL -o "$tool" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$tool"
fi

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "$appdir" "$out"
chmod +x "$out"
sha256sum "$out"
