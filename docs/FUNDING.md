# Funding catalogue — GrantOrbit 0.5

The existing grant libraries, projects, document editors, privacy settings and advisor remain available. **Discover Funding** adds a separate public funding catalogue. It does not import proposal documents, API keys or researcher profiles into a shared service. No hosted database or paid API account is provisioned.

## Working coverage

As verified on **7 December 2026**, the enabled Grants.gov connector retrieved **1,345 unique opportunities**, representing **151 distinct funder labels**. These are US federal portal records, including agencies and overseas missions; they do not represent 151 independently verified connectors or worldwide applicant eligibility. Counts change with the source. Two obvious source test records were excluded from the 1,347 search hits.

| Source / connector | Current state | Evidence / limitation |
|---|---|---|
| Grants.gov `search2` API | Enabled, live tested | Keyless POST, paginated posted and forecasted search. All pages validate before ingestion. |
| Grants.gov `fetchOpportunity` API | Enabled, live tested | At most 25 detail requests per sync; oldest checked records rotate first. Descriptions and applicant categories are partial evidence, not the complete call rules. First enrichment run checked 25 notices, 17 with descriptions/categories. |
| Grants.gov RSS | Parser tested; collection disabled | The documented feed returned HTML on 7 December. HTML is rejected, not parsed as funding data. |
| European Commission Funding & Tenders | Registry entry, disabled | Official API documentation found. Two small multipart probes returned HTTP 500. No EU grants ingested or coverage claimed. |
| UKRI RSS | Registry entry, disabled | Published copyright/reuse terms include noncommercial restrictions. Commercial redistribution permission is unresolved. |
| 23 national funder directory candidates | Disabled | Homepages and countries are directory hints, not verified integrations. Endpoint, current URL, automated access, terms and schema need review. |
| Permitted website collection | Tested connector framework; no active source | A reviewed source needs explicit CSS selectors, HTTPS endpoint, licence/access reference, and `review: verified`. Conservative robots handling blocks any non-empty `Disallow` and any unsuccessful robots fetch. No login, paywall, CAPTCHA or robots bypass. |

There are **27 registry entries**. Exactly **one source connector is enabled**. The registry includes Europe, North America, South America, Africa, Asia and Oceania; this is a roadmap, not a complete global database.

Official references:

- [Grants.gov search2](https://www.grants.gov/api/common/search2) and [fetchOpportunity](https://www.grants.gov/api/common/fetchopportunity).
- [Grants.gov API terms](https://www.grants.gov/api/terms-conditions) and [RSS documentation](https://www.grants.gov/connect/rss-feeds).
- [European Commission API documentation](https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/support/apis).
- [UKRI terms](https://www.ukri.org/who-we-are/terms-of-use/).

This product uses the Grants.gov API but is not endorsed or certified by the U.S. Department of Health and Human Services.

## Search, classification and data quality

- A Rust-owned `funding.db` SQLite catalogue is separate from the existing `grantorbit.db`. Search is local, with funder country, derived status, inferred discipline and potential profile-match filters. The interface pages results in groups of 30.
- Canonical official HTTPS URLs are hashed for stable IDs. URL fragments and `utm_` tracking parameters are removed; meaningful query parameters remain. Duplicate URLs are updated. Different calls with similar titles remain distinct; fuzzy title merging is intentionally absent.
- Each record retains official source ID, external identifier, original title, source link, original-language text, listing fetch timestamp and optional detail fetch timestamp. “Fetched” does not mean independently verified funding availability.
- Source metadata is preserved. Classification and normalized status are derived fields. Multilingual keyword rules cover a small English/German/French/Spanish vocabulary; these are hints, not authoritative research classifications.
- Search2 currently supplies English metadata. RSS/web records use `und` unless the connector establishes language. Original source text is retained. The Copilot can produce an explicitly unofficial translation into a requested language, using the configured model. There is no automatic cloud translation or paid classification pipeline.
- Past known deadlines become `expired` at read time. Date-only deadlines remain open throughout the stated date in UTC; a source-specific cutoff/timezone may differ. No deadline is invented when the field is absent.
- A record absent from a **complete successful** open/forecasted Grants.gov listing becomes `unlisted`. That means no longer in that listing, not confirmed withdrawal. Failed or incomplete batches retain the previous catalogue. RSS/web absence never closes an opportunity.
- Some source records have old titles, forecast dates, placeholder future deadlines or incomplete fields. They remain source-attributed; users must verify the official notice. The app does not infer a new deadline from a title or silently change the publisher's date.
- Requests have timeouts, disabled HTTP redirects, a response size limit, a pagination cap and pacing. Repeated page identifiers, schema errors, malformed non-empty dates, external-domain opportunity URLs, DTDs and HTML returned as RSS are rejected. There is no arbitrary URL-fetch UI.

## Matching and alerts

A profile contains country/residency context, research keywords and an optional career stage. It stays on this Mac. Matching is a count of keyword/career signals with visible reasons and unknowns. **Funder country never establishes applicant eligibility**, and applicant categories do not establish residency, institution, nationality or mobility eligibility. This release offers preliminary relevance matching and source-based eligibility assistance; it cannot certify eligibility or replace a full rules review.

Relevant source records generate in-app match alerts. A known deadline within 14 days generates a deadline alert. Alerts are idempotent for the same profile/record version/kind and can be marked read. Profile or material record changes may generate a new alert. Existing alerts are retained when a profile changes. No email, operating-system push or notification delivery while the app is closed is configured.

## Daily sync and shared catalogue

**Desktop:** enable the daily checkbox in Source monitoring. A native scheduler checks every minute and attempts a sync when 24 hours have elapsed since the previous attempt. On reopening the app, an overdue enabled sync runs. It is off by default. Manual sync is available. The lease prevents overlapping manual, scheduler and CLI runs against the same SQLite database. A crashed process's lease expires after two hours. Failed attempts are visible and can be retried manually; automatic retries wait for the next daily interval.

**GitHub:** `.github/workflows/funding-sync.yml` uses the same Rust engine and tests on Ubuntu. Its schedule is 05:17 UTC daily, subject to GitHub's scheduling delays. It is gated by repository variable `ENABLE_FUNDING_SYNC=true`, so it will not consume Actions usage until explicitly enabled. Scheduled workflows require the workflow to be on the default branch. Review GitHub Actions allowance/billing before enabling; no paid services were approved or activated in this change.

The job keeps the previous public SQLite state, fetches and validates the sources, uploads diagnostic artifacts, then makes a normal fast-forward commit on the separate `funding-data` branch. It never writes application branches. Failed syncs do not replace the published snapshot. Only public source data is collected by that job; do not copy private workspace databases into it. Repository rules must permit `GITHUB_TOKEN` writes to `funding-data`. The workflow has not yet been executed on GitHub.

**Download shared GitHub catalogue** imports the fixed public `funding-data/catalogue.json` URL into the local catalogue. Schema, enabled source IDs, records, timestamps and official link domains are validated before import. It returns an error until the data branch is published. There is no hosted API, login service, Supabase instance or multi-user administrator role. Local source monitoring displays source coverage and up to 100 recent sync runs; the database retains the latest 500 runs.

Headless collection:

```sh
cargo test --locked --manifest-path funding-core/Cargo.toml
cargo run --locked --manifest-path funding-core/Cargo.toml -- /tmp/funding.db /tmp/catalogue.json
```

The CLI refuses to publish a snapshot when any enabled source fails. The SQLite database retains diagnostics. `catalogue.json` exports public opportunities only, never profile preferences, alerts or AI keys.

## Copilot and secrets

Select one to five database opportunities, enter a question and choose a response language. The native process loads those exact IDs, uses bounded excerpts and supplies the source URLs and fetch dates to the model. The response includes the selected source records for inspection. Instructions prohibit invention and treat source text as untrusted. Source text is not executed or rendered as raw HTML.

Existing Ollama automatic/manual routing and cloud providers remain in Settings. BYOK keys remain in macOS Keychain and are never returned to the frontend, funding catalogue, workflow or repository. A cloud request requires the existing privacy acceptance and a new per-request approval tied to the currently selected provider and base URL. Changing question, selection, model or language clears the UI approval. No automatic provider fallback occurs. Local requests do not require a paid model API. AI output and translations remain preliminary; citations are not independently validated. Funding Copilot answers are session-local and are not saved to the shared catalogue.

## Xcode verification

Open `xcode/GrantOrbit.xcodeproj` and select the shared **GrantOrbit** scheme. This is an Xcode build wrapper around the actual Tauri macOS application, not a SwiftUI rewrite or an iOS port. Build runs `scripts/xcode-build.sh`, builds a debug app through the installed Tauri CLI and copies it to `xcode/build/GrantOrbit.app`. Open that app for local testing. The scheme's launch executable points to that generated app; if Xcode asks for an executable, select `xcode/build/GrantOrbit.app` under Scheme → Run → Executable.

```sh
npm ci
xcodebuild -project xcode/GrantOrbit.xcodeproj -scheme GrantOrbit \
  -configuration Debug -derivedDataPath /tmp/grantorbit-xcode build
open xcode/build/GrantOrbit.app
```

Prerequisites: Xcode, Node.js LTS and stable Rust. The helper also locates an existing stable Rust toolchain when the cargo shim is absent from PATH. Both Xcode configurations intentionally produce a debug verification app. It is not notarized or configured for App Store distribution.

Debug builds accept `GRANTORBIT_VERIFY_DATA_DIR=/absolute/path` for isolated test data. Release builds ignore this override. Verification used `/tmp/grantorbit-verify`, preserving the user's actual app data.
