#!/bin/bash
# Explicitly run this script to upload the signed application to Apple's service.
set -euo pipefail
KIT_DIR="$(cd "$(dirname "$0")" && pwd)"
APP="$KIT_DIR/GrantOrbit.app"
preflight=false
if [ "${1:-}" = "--preflight" ]; then preflight=true; shift; fi
profile="${1:-GrantOrbit-notary}"
if [ ! -d "$APP" ]; then echo "Build the app first." >&2; exit 2; fi
codesign --verify --deep --strict --verbose=2 "$APP"
info=$(codesign -dv --verbose=4 "$APP" 2>&1)
for required in 'Authority=Developer ID Application:' 'Timestamp='; do
  if ! printf '%s\n' "$info" | grep -Fq "$required"; then echo "NOT SUBMITTED: signature lacks $required. Build with your Developer ID Application certificate first." >&2; exit 2; fi
done
if ! printf '%s\n' "$info" | grep -Eq 'flags=.*[(,]runtime[,)]'; then
  echo "NOT SUBMITTED: signature lacks Hardened Runtime. Rebuild with the release configuration." >&2; exit 2
fi
if $preflight; then
  echo "Developer ID Application signature, secure timestamp and Hardened Runtime verified."
  exit 0
fi
mkdir -p "$KIT_DIR/reports" "$KIT_DIR/downloads"
ditto -c -k --keepParent "$APP" "$KIT_DIR/reports/GrantOrbit-submission.zip"
# Only this command uploads the app. No Apple password appears in its arguments.
set +e
xcrun notarytool submit "$KIT_DIR/reports/GrantOrbit-submission.zip" --keychain-profile "$profile" --wait --output-format json > "$KIT_DIR/reports/notary-result.json"
submit_exit=$?
set -e
submission_id=$(python3 - "$KIT_DIR/reports/notary-result.json" <<'PY'
import json,sys
try:print(json.load(open(sys.argv[1])).get('id',''))
except (ValueError,OSError):print('')
PY
)
if [ -n "$submission_id" ]; then xcrun notarytool log "$submission_id" --keychain-profile "$profile" "$KIT_DIR/reports/notary-log.json"; fi
if [ "$submit_exit" -ne 0 ] || ! python3 - "$KIT_DIR/reports/notary-result.json" <<'PY'
import json,sys
try:sys.exit(0 if json.load(open(sys.argv[1])).get('status')=='Accepted' else 1)
except (ValueError,OSError):sys.exit(1)
PY
then
  echo "Apple has not accepted this submission. Inspect reports/notary-result.json and notary-log.json; no public download was produced." >&2
  exit 1
fi
xcrun stapler staple "$APP"
"$KIT_DIR/verify.sh"
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$APP/Contents/Info.plist")
arch=$(lipo -archs "$APP/Contents/MacOS/grantorbit" | tr ' ' '-')
filename="GrantOrbit-$version-mac-$arch.zip"
ditto -c -k --keepParent "$APP" "$KIT_DIR/downloads/$filename"
(cd "$KIT_DIR/downloads" && shasum -a 256 "$filename" > "$filename.sha256")
python3 "$KIT_DIR/release-info.py" "$KIT_DIR" notarized
echo "Final stapled download: $KIT_DIR/downloads/$filename"
echo "Review reports/notary-log.json and test this downloaded ZIP on a clean Mac before publishing."
