# GrantOrbit — Apple signing and notarization kit

This folder contains the latest release application and the configuration/scripts needed to prepare a website download. The initial app is a **local verification build**, not an Apple-notarized download. Check `notarization-status.json` for the actual current state.

## Files

- `GrantOrbit.app` — current release build. It contains application resources and the verified public funding snapshot, not your workspace database or saved user profile.
- `tauri.release.conf.json` — enables Hardened Runtime while preserving the project's existing bundle identifier and settings.
- `build-release.sh` — builds/copies a release app with an explicit Developer ID identity, or a clearly labelled local verification signature. Building does not upload to Apple.
- `configure-credentials.command` — prompts for notarization credentials and stores them in macOS Keychain, outside this folder.
- `notarize.sh` — rejects inappropriate signatures, explicitly submits the app to Apple, saves the result/log, staples an accepted ticket, validates it and creates the final website ZIP/checksum.
- `verify.sh` — verifies the app signature and, by default, the stapled ticket and Gatekeeper assessment. `--local` checks local structure/signature only.
- `release-info.py`, `build-info.json`, `notarization-status.json` — record version, architecture and actual signing/notarization state. No passwords/private keys are recorded.
- `SUBMISSION_CHECKLIST.md` — prerequisites and publication checks.
- `reports/` and `downloads/` — created as the scripts run. Final website downloads appear only after acceptance and validation. Older app copies are preserved in `previous/` when rebuilding.

## Start here for version 0.9.0

The bundled `GrantOrbit.app` is the Apple Silicon verification build. The current signing status is recorded in `notarization-status.json`. To submit today, first install your **Developer ID Application** certificate and its private key in Keychain, then follow the three commands below. The signing check on 11 December 2026 found an Apple Development identity only.

In Xcode, open Settings → Accounts, select your Developer Program team and choose **Manage Certificates**. If your account can issue a **Developer ID Application** certificate, use the + menu to create or add it. You can also import an existing valid identity, including its private key, or follow [Apple’s certificate creation guide](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/). The certificate and its matching private key must appear together in Keychain. Keep private keys and account credentials in Keychain.

The repaired [Xcode project](../xcode/GrantOrbit.xcodeproj) provides a runnable local app. Open the project in this source checkout, select **GrantOrbit → My Mac**, and choose **Product → Run** (⌘R). The scheme builds the app and launches it directly. To attach LLDB, enable **Debug executable** under **Product → Scheme → Edit Scheme → Run**. The build uses installed Node.js and stable Rust. For Developer ID distribution, use the scripts below.

## 2. Build the signed app

These commands assume this folder remains directly inside the GrantOrbit source project, with Node.js, stable Rust, Python 3 and Xcode installed. From Terminal:

```bash
cd /Users/gopisetty/Mine_all/Job_search_Germany/GrantOrbit/GrantOrbit_notarization
security find-identity -v -p codesigning
./build-release.sh --developer-id
./notarize.sh --preflight
```

`--developer-id` selects the single valid Developer ID Application identity in Keychain. If there are multiple, use `--identity "Developer ID Application: YOUR NAME (TEAMID)"` with the exact identity. The build preserves your previous app in `previous/`. Preflight checks the signature, secure timestamp and Hardened Runtime locally.

The initial build is for Apple Silicon (`arm64`). To support Intel and Apple Silicon in one download, install both Rust standard-library targets and rebuild:

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./build-release.sh --identity "Developer ID Application: YOUR NAME (TEAMID)" --target universal-apple-darwin
```

Universal signing/build support is provided, but the initial arm64 artifact does not imply Intel testing has been performed. If Rust/rustup is not available in Terminal, install/configure the official Rust toolchain first.

To rebuild for local verification before obtaining a certificate:

```bash
./build-release.sh --local
./verify.sh --local
```

Do not use the Xcode local verification script to re-sign a finished distribution app: that workflow applies an ad-hoc signature. Do not change the app after notarization; rebuild/re-submit updates.

## 3. Configure notarization credentials

Create an app-specific password in your Apple Account's sign-in/security settings. Then run:

```bash
./configure-credentials.command GrantOrbit-notary
```

Apple's `notarytool` prompts for your Apple Account email, Developer Team ID and app-specific password, validates them, and stores them in Keychain. Do not put these credentials in scripts, Git, this folder or chat. The script does not copy an existing private key or create credentials for you.

## 4. Explicitly submit to Apple

This step uploads your signed app to Apple's notary service:

```bash
./notarize.sh GrantOrbit-notary
```

The script requires a Developer ID Application signature, secure timestamp and Hardened Runtime before it can upload anything. It waits for **Accepted**, saves Apple's submission result and detailed log under `reports/`, staples the ticket and verifies it. On failure it stops without creating a new public download. Review the saved log for warnings even on acceptance.

## 5. Verify and publish

```bash
./verify.sh
```

After acceptance, `downloads/` contains the **ZIP of the stapled app** and its SHA-256 checksum. Upload only that final ZIP/checksum to your website; do not upload this whole folder. Download through your website on a clean Mac and test launch, user-profile persistence, document import, funding browsing, in-app model download and selection, Copilot, and backup/restore with synthetic data. Version 0.7.0 adds **Settings → Backup & restore**; see [the backup guide](../docs/RELEASE-0.7.0.md). Version 0.8.0 adds **Other local server** for user-selected local chat models; see [the local model guide](../docs/RELEASE-0.8.0.md). State the tested macOS versions, CPU architectures and optional Ollama/model requirements on your download page.

No app has been submitted, notarized or published merely by preparing this folder. The JSON status is updated by the actual workflow, not by the presence of these instructions.

Official references:

- [Apple Developer ID certificates](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/)
- [Apple notarization requirements](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution/)
- [Apple custom notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow)
- [Tauri macOS signing](https://v2.tauri.app/distribute/sign/macos/)
