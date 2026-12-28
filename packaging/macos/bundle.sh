#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_NAME="JotMD"
VERSION="1.1.1"
TARGET_TRIPLE="${1:-}"

if [[ -n "$TARGET_TRIPLE" ]]; then
  BIN_PATH="$ROOT_DIR/target/$TARGET_TRIPLE/release/jotmd"
  ARCH_SUFFIX="$TARGET_TRIPLE"
else
  BIN_PATH="$ROOT_DIR/target/release/jotmd"
  ARCH_SUFFIX="$(uname -m)"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Binary not found at $BIN_PATH. Build with cargo build --release first." >&2
  exit 1
fi

OUT_DIR="$ROOT_DIR/bundle/macos"
APP_DIR="$OUT_DIR/${APP_NAME}.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN_PATH" "$APP_DIR/Contents/MacOS/jotmd"
chmod +x "$APP_DIR/Contents/MacOS/jotmd"
cp "$ROOT_DIR/packaging/macos/Info.plist" "$APP_DIR/Contents/Info.plist"
cp "$ROOT_DIR/assets/icons/icon.icns" "$APP_DIR/Contents/Resources/icon.icns"

# Ad-hoc sign so macOS Gatekeeper / LaunchServices treat the bundle cleanly locally
codesign --force --deep --sign - "$APP_DIR" >/dev/null 2>&1 || true

echo "Bundled $APP_DIR ($(du -sh "$APP_DIR" | awk '{print $1}'))"

if [[ "${CREATE_DMG:-0}" == "1" ]]; then
  DMG_STAGE="$OUT_DIR/dmg-stage"
  rm -rf "$DMG_STAGE"
  mkdir -p "$DMG_STAGE"
  cp -R "$APP_DIR" "$DMG_STAGE/"
  ln -s /Applications "$DMG_STAGE/Applications"
  DMG_PATH="$OUT_DIR/${APP_NAME}_${VERSION}_${ARCH_SUFFIX}.dmg"
  rm -f "$DMG_PATH"
  hdiutil create -volname "$APP_NAME" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_PATH"
  rm -rf "$DMG_STAGE"
  echo "Created $DMG_PATH"
fi
