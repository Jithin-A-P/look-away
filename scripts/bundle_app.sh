#!/usr/bin/env bash
set -euo pipefail

APP_NAME="LookAway"
BIN_NAME="look-away"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="${ROOT_DIR}/target/release/${APP_NAME}.app"
CONTENTS_DIR="${APP_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"

echo "Building ${APP_NAME} (release)..."
cargo build --release --manifest-path "${ROOT_DIR}/Cargo.toml"

rm -rf "${APP_DIR}"
mkdir -p "${MACOS_DIR}"

cp "${ROOT_DIR}/target/release/${BIN_NAME}" "${MACOS_DIR}/${APP_NAME}"
chmod +x "${MACOS_DIR}/${APP_NAME}"

cat > "${CONTENTS_DIR}/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>LookAway</string>
    <key>CFBundleIdentifier</key>
    <string>com.local.look-away</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>LookAway</string>
    <key>CFBundleDisplayName</key>
    <string>LookAway</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

echo "Created app bundle at: ${APP_DIR}"
echo "To install: cp -R \"${APP_DIR}\" /Applications/"
echo "To launch:  open \"${APP_DIR}\""
