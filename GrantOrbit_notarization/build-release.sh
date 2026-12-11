#!/bin/bash
# Build locally without uploading anything to Apple. See README.md.
set -euo pipefail
KIT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$KIT_DIR/.." && pwd)"
local_build=false
auto_identity=false
identity="${GRANTORBIT_SIGNING_IDENTITY:-}"
target=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --local) local_build=true; shift;;
    --developer-id) auto_identity=true; shift;;
    --identity) identity="${2:?Supply the complete Developer ID Application identity}"; shift 2;;
    --target) target="${2:?Supply a Rust target}"; shift 2;;
    *) echo "Usage: $0 --local | --developer-id | --identity 'Developer ID Application: NAME (TEAMID)' [--target universal-apple-darwin]" >&2; exit 2;;
  esac
done
if $auto_identity; then
  if $local_build || [ -n "$identity" ]; then echo "Choose one signing mode." >&2; exit 2; fi
  identity=$(security find-identity -v -p codesigning | awk -F '"' '$2 ~ /^Developer ID Application: / { print $2 }')
  case "$identity" in
    '') echo "Install a valid Developer ID Application certificate with its private key in Keychain." >&2; exit 2;;
    *$'\n'*) echo "Multiple Developer ID Application identities found. Use --identity with the exact identity for your team." >&2; exit 2;;
  esac
fi
if $local_build; then
  if [ -n "$identity" ]; then echo "Choose either --local or --identity." >&2; exit 2; fi
  identity="-"
else
  case "$identity" in 'Developer ID Application: '*) ;; *) echo "A Developer ID Application identity is required. Apple Development/ad-hoc signatures cannot be notarized. Use --local for a verification-only build." >&2; exit 2;; esac
  if ! security find-identity -v -p codesigning | grep -Fq -- "\"$identity\""; then echo "The requested signing identity and private key were not found in Keychain." >&2; exit 2; fi
fi
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
  for toolchain in "$HOME"/.rustup/toolchains/stable-*/bin; do
    if [ -x "$toolchain/cargo" ]; then export PATH="$toolchain:$PATH"; break; fi
  done
fi
for tool in npm cargo python3 xcrun codesign ditto; do command -v "$tool" >/dev/null || { echo "Missing required tool: $tool" >&2; exit 2; }; done
stage=$(mktemp -d "$KIT_DIR/.build.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
python3 - "$identity" "$stage/signing.json" <<'PY'
import json,sys
json.dump({'bundle':{'macOS':{'signingIdentity':sys.argv[1]}}},open(sys.argv[2],'w'))
PY
cd "$PROJECT_DIR"
export CARGO_TARGET_DIR="$PROJECT_DIR/src-tauri/target"
if [ ! -d node_modules ]; then npm ci; fi
args=(--bundles app --config "$KIT_DIR/tauri.release.conf.json" --config "$stage/signing.json")
if [ -n "$target" ]; then args+=(--target "$target"); fi
# Use the separate notarize.sh step for Apple upload; inherited credentials cannot
# accidentally trigger Tauri's automatic notarization during a build.
env -u APPLE_ID -u APPLE_PASSWORD -u APPLE_TEAM_ID -u APPLE_API_ISSUER -u APPLE_API_KEY -u APPLE_API_KEY_PATH \
  APPLE_SIGNING_IDENTITY="$identity" npm run tauri -- build "${args[@]}"
if [ -n "$target" ]; then built="$PROJECT_DIR/src-tauri/target/$target/release/bundle/macos/GrantOrbit.app"; else built="$PROJECT_DIR/src-tauri/target/release/bundle/macos/GrantOrbit.app"; fi
ditto "$built" "$stage/GrantOrbit.app"
codesign --verify --deep --strict --verbose=2 "$stage/GrantOrbit.app"
if [ -d "$KIT_DIR/GrantOrbit.app" ]; then
  mkdir -p "$KIT_DIR/previous"
  mv "$KIT_DIR/GrantOrbit.app" "$KIT_DIR/previous/GrantOrbit-$(date -u +%Y%m%dT%H%M%SZ)-$$.app"
fi
mv "$stage/GrantOrbit.app" "$KIT_DIR/GrantOrbit.app"
python3 "$KIT_DIR/release-info.py" "$KIT_DIR" built
if $local_build; then echo "Saved local verification build. Developer ID signing and Apple notarization are still required."; else echo "Saved Developer ID build. Run ./notarize.sh after configuring Keychain credentials."; fi
