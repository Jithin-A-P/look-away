#!/usr/bin/env bash
set -euo pipefail

APP_NAME="LookAway"
BIN_NAME="look-away"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="${ROOT_DIR}/target/release/${APP_NAME}.app"
CONTENTS_DIR="${APP_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

VERSION=""
ARCH="native"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      VERSION="${2:-}"
      shift 2
      ;;
    --arch)
      ARCH="${2:-}"
      shift 2
      ;;
    -h|--help)
      echo "Usage: $0 [--version X.Y.Z] [--arch native|universal|arm64|x86_64]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

if [[ -z "${VERSION}" ]]; then
  VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "${ROOT_DIR}/Cargo.toml")"
fi

VERSION="${VERSION#v}"
if [[ ! "${VERSION}" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "Invalid version: ${VERSION}" >&2
  exit 1
fi

BUILD_NUMBER="$(printf '%s' "${VERSION}" | sed 's/[^0-9.]//g')"
if [[ -z "${BUILD_NUMBER}" ]]; then
  BUILD_NUMBER="1"
fi

rm -rf "${APP_DIR}"
mkdir -p "${MACOS_DIR}" "${RESOURCES_DIR}"

case "${ARCH}" in
  native)
    echo "Building ${APP_NAME} v${VERSION} (native release)..."
    cargo build --release --locked --manifest-path "${ROOT_DIR}/Cargo.toml"
    cp "${ROOT_DIR}/target/release/${BIN_NAME}" "${MACOS_DIR}/${APP_NAME}"
    ;;
  arm64)
    echo "Building ${APP_NAME} v${VERSION} (arm64 release)..."
    cargo build --release --locked --target aarch64-apple-darwin --manifest-path "${ROOT_DIR}/Cargo.toml"
    cp "${ROOT_DIR}/target/aarch64-apple-darwin/release/${BIN_NAME}" "${MACOS_DIR}/${APP_NAME}"
    ;;
  x86_64)
    echo "Building ${APP_NAME} v${VERSION} (x86_64 release)..."
    cargo build --release --locked --target x86_64-apple-darwin --manifest-path "${ROOT_DIR}/Cargo.toml"
    cp "${ROOT_DIR}/target/x86_64-apple-darwin/release/${BIN_NAME}" "${MACOS_DIR}/${APP_NAME}"
    ;;
  universal)
    echo "Building ${APP_NAME} v${VERSION} (universal arm64 + x86_64 release)..."
    cargo build --release --locked --target aarch64-apple-darwin --manifest-path "${ROOT_DIR}/Cargo.toml"
    cargo build --release --locked --target x86_64-apple-darwin --manifest-path "${ROOT_DIR}/Cargo.toml"
    lipo -create \
      "${ROOT_DIR}/target/aarch64-apple-darwin/release/${BIN_NAME}" \
      "${ROOT_DIR}/target/x86_64-apple-darwin/release/${BIN_NAME}" \
      -output "${MACOS_DIR}/${APP_NAME}"
    ;;
  *)
    echo "Unsupported --arch value: ${ARCH} (expected native, universal, arm64, or x86_64)" >&2
    exit 1
    ;;
esac

chmod +x "${MACOS_DIR}/${APP_NAME}"

if [[ -f "${ROOT_DIR}/assets/AppIcon.icns" ]]; then
  cp "${ROOT_DIR}/assets/AppIcon.icns" "${RESOURCES_DIR}/AppIcon.icns"
fi

cat > "${CONTENTS_DIR}/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>LookAway</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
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
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${BUILD_NUMBER}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

echo "Signing ${APP_NAME}.app (ad-hoc)..."
codesign --force --deep --sign - "${APP_DIR}"
codesign --verify --deep --strict "${APP_DIR}"

echo "Created app bundle at: ${APP_DIR} (v${VERSION}, arch=${ARCH})"
echo "To install: cp -R \"${APP_DIR}\" /Applications/"
echo "To launch:  open \"${APP_DIR}\""
