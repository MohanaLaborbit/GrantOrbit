# GrantOrbit 0.6.1 — local user profile and notarization kit

Settings now includes a separate **Your profile** panel with Name, Position and Organization. Saving it updates the workspace label and avatar initials immediately. The avatar opens Settings for editing. Empty fields can be saved to clear them.

The native backend trims the fields, validates their one-line lengths and writes them atomically to the existing private workspace settings table. Profile saving is independent of AI-provider configuration and does not change model, consent or credential settings. Existing users start with empty fields; no schema migration is required. Profile details are not automatically inserted into AI prompts or the public funding catalogue.

`GrantOrbit_notarization/` contains a release app plus a Hardened Runtime configuration, explicit build/signing, credential-setup, notarization and verification scripts, state manifests, a checklist and instructions. Credentials/private keys stay in Keychain and are not copied into the kit. Generated artifacts are excluded from source commits.

The initial app is a local verification build for Apple Silicon. Only an Apple Development identity was available during preparation; a Developer ID Application certificate is still required for website distribution. Building does not submit to Apple. The submission script blocks ad-hoc/Apple Development signatures, requires secure timestamp/runtime, then creates a website download only after Apple acceptance, stapling and verification.

Profile tests cover Unicode display, empty defaults, save/reopen persistence, input rejection without losing saved values and independence from provider settings. The existing grant discovery, project Copilot, privacy and document tests remain part of validation. No real user profile or document is embedded in the application or release artifacts.

Passed: 15 frontend tests, 34 funding-engine tests and 19 native tests (68 app tests), plus a notarization preflight test with ad-hoc and Apple Development signature cases. The preflight test substitutes an upload sentinel and proves neither case contacts the notary tool or produces an acceptance result. Both Rust Clippy checks pass with warnings denied, TypeScript passes, and both the optimized release and Xcode debug builds pass. Existing ignored native/official-network tests were not run for this change.

Native UI verification in an isolated data folder saved synthetic Name, Position and Organization values, observed updated workspace initials/name/details immediately, and confirmed the values reloaded after navigating away and reopening Settings. The real user's profile was not changed. The delivery app was built separately in release mode and passes its local code-signature/structure check. Its recorded signature/runtime/timestamp flags are actual results, not a claim of Developer ID signing or Apple acceptance.
