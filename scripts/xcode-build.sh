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
npm run tauri -- build --debug --bundles app
mkdir -p xcode/build
# Copy only the generated app into the Xcode verification output.
ditto src-tauri/target/debug/bundle/macos/GrantOrbit.app xcode/build/GrantOrbit.app
# Sign the complete local-verification bundle after copying. The Rust executable's
# development signature alone does not seal the app's copied resources.
codesign --force --deep --sign - xcode/build/GrantOrbit.app
