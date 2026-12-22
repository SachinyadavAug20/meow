#!/usr/bin/env bash
# Build a portable AppImage for Meow.
#
# Usage: ./build_appimage.sh [release|debug]
#
# Produces: Meow-x86_64.AppImage in the current directory.

set -euo pipefail

PROFILE="${1:-release}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APPDIR="${REPO_ROOT}/tmp_appdir"
APPNAME="Meow"
APPBIN="meow"
ICON_SRC="${REPO_ROOT}/docs/screenshots/meow-logo.svg"
DESKTOP_SRC="${REPO_ROOT}/packaging/linux/meow.desktop"

# --- Build the binary if needed ---
if [ ! -x "${REPO_ROOT}/target/${PROFILE}/meow" ]; then
  echo "Building meow (${PROFILE})..."
  cargo build --profile "${PROFILE}" --locked --offline --manifest-path "${REPO_ROOT}/Cargo.toml"
fi

# --- Prepare AppDir ---
rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin"
mkdir -p "${APPDIR}/usr/share/applications"
mkdir -p "${APPDIR}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${APPDIR}/meta"

cp "${REPO_ROOT}/target/${PROFILE}/meow" "${APPDIR}/usr/bin/${APPBIN}"
cp "${DESKTOP_SRC}" "${APPDIR}/usr/share/applications/${APPNAME}.desktop"
cp "${ICON_SRC}" "${APPDIR}/usr/share/icons/hicolor/scalable/apps/${APPNAME}.svg"

# --- AppImage metadata ---
cat > "${APPDIR}/meta/AppRun" <<'APPRUN_EOF'
#!/usr/bin/env bash
set -euo pipefail
APPDIR="$(dirname "$(readlink -f "$0")")"
exec "${APPDIR}/usr/bin/meow" "$@"
APPRUN_EOF
chmod +x "${APPDIR}/meta/AppRun"
ln -sf meta/AppRun "${APPDIR}/AppRun"

cat > "${APPDIR}/meow.desktop" <<DESKTOP_EOF
[Desktop Entry]
Name=Meow
GenericName=Modal Code Editor
Comment=Modal code editor with live tool-calling agent loop
Exec=meow %F
Icon=meow
Type=Application
Categories=Development;TextEditor;
MimeType=text/plain;text/x-rs;text/x-python;text/x-go;text/x-javascript;text/x-typescript;
StartupNotify=true
DESKTOP_EOF

# --- Bundle appimagetool if missing ---
APPIMAGETOOL="${REPO_PREFIX:-/tmp}/appimagetool-x86_64.AppImage"
if [ ! -x "${APPIMAGETOOL}" ]; then
  echo "appimagetool not found at ${APPIMAGETOOL}"
  echo "Download it from https://github.com/AppImage/AppImageKit/releases"
  exit 1
fi

ARCH=x86_64 "${APPIMAGETOOL}" "${APPDIR}" "Meow-x86_64.AppImage"
echo "Done: Meow-x86_64.AppImage"
