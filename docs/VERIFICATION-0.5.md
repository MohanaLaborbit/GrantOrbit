# GrantOrbit 0.5 verification

Verified locally on **7 December 2026**, Apple Silicon macOS, Xcode 27.0, installed stable Rust, Python 3.14 and the existing npm installation.

## Frontend checks

- `npm run check`: passed TypeScript checks.
- `npm test`: 2 tests passed. Tests execute the actual transpiled funding module: combined local search/filter behavior, empty browser preview and rejection of native actions outside the desktop shell.
- `npm run build`: passed. Existing Office dependencies produce large-chunk warnings and an existing static/dynamic import warning. No build error.

## Funding engine checks

- `cargo test --locked --manifest-path funding-core/Cargo.toml`: 16 tests passed.
- `cargo clippy --manifest-path funding-core/Cargo.toml --all-targets -- -D warnings`: passed.
- Coverage includes registry approval gating, API schema rejection, invalid dates, official-link validation, tracking URL normalization, duplicate/update behavior, atomic source writes, dynamic expiry, conservative eligibility semantics, RSS entities/DTD/HTML rejection, multilingual labels, snapshot validation, alert idempotency/read persistence, scheduler opt-in/lease, permission-gated web parser and robots policy, identifier-bound detail enrichment, and unlisted detection only after a successful complete listing.

## Existing native app checks

- `cargo test --locked --manifest-path src-tauri/Cargo.toml`: 13 tests passed; 1 pre-existing live Ollama test remains ignored by default.
- Existing migration, project/document isolation, retained versions, editor conflicts, cloud consent, loopback-only Ollama validation, provider-format parsing and task routing tests passed.
- Added a test rejecting missing cloud approval, changed recipient/base URL and missing privacy acceptance before secrets or network are accessed.
- Existing schemas and SQLite migrations were not changed. The new catalogue uses a separate database.

## Live integration checks

- A complete paginated Grants.gov search succeeded twice and retained **1,345 unique records**, with **151 distinct funder labels**. The search reported 1,347 hits; two obvious test records were excluded. The initial result had 771 posted and 574 forecasted records before date-based expiry calculation.
- 724 records had source-provided closing dates. Dates were normalized from the source; no missing deadline was filled in.
- A bounded detail pass checked **25 notices**, with **17 source descriptions and applicant-category lists**. Records without a synopsis retained their missing-field state and recorded the detail check timestamp.
- Grants.gov RSS returned HTML and remained disabled.
- European Commission API returned HTTP 500 for both small probes and remained disabled.
- UKRI terms were inspected; restricted reuse prevented activation. Remaining funder-directory entries have not been independently endpoint-tested.
- Live verification SQLite and JSON outputs are retained locally under `output/funding-verification/` and are excluded from source commits. They contain public source data only. They are separate from the isolated UI test profile.

## Native UI checks

Launched the generated application with `GRANTORBIT_VERIFY_DATA_DIR=/tmp/grantorbit-verify`. Existing user data was not used for test mutations.

Observed through the native interface:

- Existing navigation and workspace screens were present, with the added Discover Funding screen.
- The catalogue rendered 1,345 records and the 27-entry registry.
- Searching `climate` returned 3 records from the test snapshot.
- Saving an isolated research profile created 3 matching alerts; marking one read reduced the unread count to 2.
- Source monitoring displayed disabled/restricted sources and the daily-sync opt-in.
- Selecting a public NOAA opportunity and asking Copilot produced a local `mistral:latest` response containing the supplied official URL and source opening/closing dates. No paid AI API was called.
- Found and corrected an inherited absolute-position status-badge conflict in the new funding cards. The final output was rebuilt after the fix.

The local model response is a functional integration check, not a systematic hallucination, translation-quality or eligibility-accuracy evaluation. A live paid BYOK call was not made. Keychain access and API provider behavior beyond the existing tests were not reauthorized with a paid request.

## Xcode checks

`xcodebuild -project xcode/GrantOrbit.xcodeproj -scheme GrantOrbit -configuration Debug -derivedDataPath /tmp/grantorbit-xcode build` passed and produced `xcode/build/GrantOrbit.app`.

The shared Xcode scheme builds the existing Tauri app. This is a debug macOS verification package, not an iOS port, release notarization or App Store submission. Xcode build was verified; launching through the Xcode Run button itself was not separately verified. The generated app was launched directly.

## GitHub and scheduled execution

- Confirmed the repository remote and read access to `MohanaLaborbit/GrantOrbit`.
- Local and remote initial commits had unrelated histories. The feature branch includes a normal merge of the remote history, preserving both roots and the two local-only generated-image files.
- Application changes are isolated on `codex/global-funding`; `main` was not rewritten.
- HTTPS push dry-run failed because Git authentication was absent. The GitHub plugin connection was requested; publication depends on confirmed authenticated access.
- The daily GitHub workflow and shared `funding-data` branch have not run or been published as of this verification. The workflow is explicitly gated by `ENABLE_FUNDING_SYNC=true`. No GitHub Actions billing setting or paid service was enabled.
- `python3 tests/publish-funding.py` passed against a disposable local bare remote: first publication contained only `funding.db` and `catalogue.json`, a subsequent refresh preserved history without force-push, and the application branch was unchanged.
- The scheduled workflow uses the tested local engine and publication script, but the actual GitHub runner, repository permissions and scheduled execution are not claimed as live-verified.
