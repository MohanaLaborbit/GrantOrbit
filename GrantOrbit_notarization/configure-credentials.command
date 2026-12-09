#!/bin/bash
set -euo pipefail
# Apple ID, Team ID and app-specific password are prompted securely and stored in
# Keychain by Apple's tool. They are never written to this folder.
profile="${1:-GrantOrbit-notary}"
xcrun notarytool store-credentials "$profile"
