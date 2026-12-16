#!/usr/bin/env bash
#
# Baut Lernstudio.app für macOS – auf einem Mac, nicht auf Windows.
#
#   bash apple/build-macos.sh                # Universal (Apple Silicon + Intel)
#   bash apple/build-macos.sh arm64          # nur Apple Silicon
#   bash apple/build-macos.sh x86_64         # nur Intel
#   bash apple/build-macos.sh universal --dmg --open
#
# Voraussetzungen (einmalig):
#   xcode-select --install
#   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
#
# Ergebnis: apple/dist/Lernstudio.app (und mit --dmg eine .dmg daneben).
#
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_NAME="Lernstudio"
BIN_NAME="lernstudio"
VERSION="1.0.0"
DIST="$ROOT/apple/dist"
APP="$DIST/$APP_NAME.app"

ARCH="${1:-universal}"
if [[ $# -gt 0 ]]; then shift; fi

MAKE_DMG=0
OPEN_AFTER=0
for arg in "$@"; do
  case "$arg" in
    --dmg) MAKE_DMG=1 ;;
    --open) OPEN_AFTER=1 ;;
    *) echo "Unbekannte Option: $arg" >&2; exit 2 ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Dieses Skript muss auf einem Mac laufen." >&2
  echo "Auf Windows lässt sich keine macOS-App bauen; siehe apple/README.md." >&2
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust fehlt. Einmalig installieren:" >&2
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
  exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
  echo "rustup fehlt (Rust wurde anders installiert). Bitte über https://rustup.rs installieren," >&2
  echo "damit die Bausteine für Apple Silicon und Intel dazukommen können." >&2
  exit 1
fi

case "$ARCH" in
  universal) TARGETS=(aarch64-apple-darwin x86_64-apple-darwin) ;;
  arm64 | aarch64) TARGETS=(aarch64-apple-darwin) ;;
  intel | x86_64) TARGETS=(x86_64-apple-darwin) ;;
  *)
    echo "Unbekannte Architektur: $ARCH (erlaubt: universal, arm64, x86_64)" >&2
    exit 2
    ;;
esac

BINARIES=()
for target in "${TARGETS[@]}"; do
  rustup target add "$target" >/dev/null 2>&1 || true
  echo "==> Baue für $target"
  cargo build --release --locked --target "$target"
  BINARIES+=("target/$target/release/$BIN_NAME")
done

if [[ ! -f apple/icon/Lernstudio.icns ]]; then
  echo "==> Erzeuge das App-Symbol"
  cargo run --release --example gen_apple_icons
fi

echo "==> Stelle $APP_NAME.app zusammen"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

if [[ ${#BINARIES[@]} -gt 1 ]]; then
  lipo -create "${BINARIES[@]}" -output "$APP/Contents/MacOS/$BIN_NAME"
else
  cp "${BINARIES[0]}" "$APP/Contents/MacOS/$BIN_NAME"
fi
chmod +x "$APP/Contents/MacOS/$BIN_NAME"

cp apple/Info.plist "$APP/Contents/Info.plist"
cp apple/icon/Lernstudio.icns "$APP/Contents/Resources/Lernstudio.icns"
printf 'APPL????' > "$APP/Contents/PkgInfo"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" \
  "$APP/Contents/Info.plist" >/dev/null 2>&1 || true

# Ad-hoc signieren, damit Apple Silicon die App startet. Mit CODESIGN_IDENTITY
# ("Developer ID Application: …") wird stattdessen echt signiert.
SIGN_ID="${CODESIGN_IDENTITY:--}"
if [[ "$SIGN_ID" == "-" ]]; then
  codesign --force --deep --sign - "$APP"
else
  codesign --force --deep --options runtime --timestamp --sign "$SIGN_ID" "$APP"
fi
codesign --verify --deep --strict "$APP"

if [[ $MAKE_DMG -eq 1 ]]; then
  DMG="$DIST/$APP_NAME-$VERSION-$ARCH.dmg"
  rm -f "$DMG"
  echo "==> Packe $DMG"
  hdiutil create -volname "$APP_NAME" -srcfolder "$APP" -ov -format UDZO "$DMG" >/dev/null
fi

echo
echo "Fertig: $APP"
if [[ $MAKE_DMG -eq 1 ]]; then
  echo "        $DMG"
fi
echo "Beim ersten Start: Rechtsklick auf die App → Öffnen."
if [[ $OPEN_AFTER -eq 1 ]]; then
  open "$APP"
fi
