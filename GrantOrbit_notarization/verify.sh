#!/bin/bash
set -euo pipefail
KIT_DIR="$(cd "$(dirname "$0")" && pwd)"
APP="$KIT_DIR/GrantOrbit.app"
if [ ! -d "$APP" ]; then echo "Build GrantOrbit.app first." >&2; exit 2; fi
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=4 "$APP"
lipo -archs "$APP/Contents/MacOS/grantorbit"
if [ "${1:-}" = "--local" ]; then echo "Local structural/signature check only; this does not establish Apple notarization."; exit 0; fi
info=$(codesign -dv --verbose=4 "$APP" 2>&1)
if ! printf '%s\n' "$info" | grep -Fq 'Authority=Developer ID Application:'; then echo "NOT READY: a Developer ID Application signature is required." >&2; exit 2; fi
xcrun stapler validate "$APP"
spctl --assess --type execute --verbose=4 "$APP"
echo "Developer ID, stapled ticket and Gatekeeper checks passed. Test the final website download before publishing."
