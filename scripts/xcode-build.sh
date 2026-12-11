#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:$PATH"
# Existing installations can retain a toolchain without the cargo shim on PATH.
if ! command -v cargo >/dev/null 2>&1; then
  for toolchain in "$HOME"/.rustup/toolchains/stable-*/bin; do
    if [ -x "$toolchain/cargo" ]; then export PATH="$toolchain:$PATH"; break; fi
  done
fi
command -v node >/dev/null || { echo 'Install Node.js LTS before building GrantOrbit.' >&2; exit 1; }
command -v cargo >/dev/null || { echo 'Install the stable Rust toolchain before building GrantOrbit.' >&2; exit 1; }
if [ ! -d node_modules ]; then npm ci; fi
# Tauri owns the bundle, including its Info.plist and resources. Hand it to
# Xcode as the scheme's application product so Product > Run launches it.
case "${CONFIGURATION:-Debug}" in
  Debug) profile=debug; flags=(--debug) ;;
  Release) profile=release; flags=() ;;
  *) echo "Unsupported Xcode configuration: $CONFIGURATION" >&2; exit 2 ;;
esac
export CARGO_TARGET_DIR="$PWD/src-tauri/target"
# Cargo's C dependencies need the absolute macOS SDK path on clean builds.
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
unset MACOSX_DEPLOYMENT_TARGET
env -u APPLE_ID -u APPLE_PASSWORD -u APPLE_TEAM_ID -u APPLE_API_ISSUER -u APPLE_API_KEY -u APPLE_API_KEY_PATH \
  APPLE_SIGNING_IDENTITY=- npm run tauri -- build --bundles app ${flags[@]+"${flags[@]}"}
destination="${TARGET_BUILD_DIR:-$PWD/xcode/build}/${FULL_PRODUCT_NAME:-GrantOrbit.app}"
mkdir -p "$(dirname "$destination")"
if [ -d "$destination" ]; then rm -rf -- "$destination"; fi
ditto "$CARGO_TARGET_DIR/$profile/bundle/macos/GrantOrbit.app" "$destination"
codesign --force --deep --sign - "$destination"
codesign --verify --deep --strict "$destination"
test -x "$destination/Contents/MacOS/grantorbit"
