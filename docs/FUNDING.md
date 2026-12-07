# Funding catalogue — GrantOrbit 0.6.0

The existing grant libraries, projects, document editors, privacy settings and advisor remain available. **Discover Funding** adds a separate public funding catalogue. It does not import proposal documents, API keys or researcher profiles into a shared service. No hosted database or paid API account is provisioned.

## Initial catalogue and browsing

The desktop app bundles the verified 7 December 2026 snapshot and inserts missing public records when Discover Funding opens. This works offline and supplements existing imports without replacing newer local facts or preferences. The UI displays the snapshot date, preserves each record's fetched date and provides Sync official sources for updates. No successful live sync is claimed for bundled data. **Open grant calls** is the default view, restricted to official application-call pages marked open with a remaining cutoff; users can explicitly include source-listed open calls without a deadline. Any call year is selected initially and the next cutoff controls sorting. Closed/history, upcoming, unknown-status and project-result records are excluded. **Add a call document (optional)** remains on the same page. See [the open-call rules](RELEASE-0.5.5.md). See [the delivery fix](RELEASE-0.5.4.md).

## Working coverage

As verified on **7 December 2026**, the expanded collectors retained **5,658 records**: **3,734 Grants.gov** and **1,924 EU topics**. **4,246** records had a documented 2026 opening or deadline date, including **1,746 closed** and **1,530 archived** records before dynamic expiry calculation. Counts describe a verification snapshot and change with source data.

| Source / connector | Current state | Evidence / limitation |
|---|---|---|
| Grants.gov `search2` API | Enabled, full all-status scan tested | Walks all status pages and retains open/forecasted calls plus current-year dated closed/archived calls. Public API ignored unsupported calendar filter parameters, so those are not used. |
| Grants.gov `fetchOpportunity` API | Enabled | At most 25 detail checks per sync; applicant categories are partial evidence, not full rules. |
| EU Funding & Tenders API | Enabled, complete scoped sync tested | Correctly typed multipart JSON; collects open/upcoming topics and closed topics with current-year opening or cutoff dates. Deduplicates topic identifiers across index documents and query scopes. Metadata only; third-party call documents and inferred applicant countries are not copied. |
| Grants.gov RSS | Disabled | Documented feed returned HTML. |
| UKRI / Japan JSPS / South Africa NRF | Disabled | Published reuse terms or permission requirements remain unresolved. |
| Australia GrantConnect RSS | Disabled | Probe returned HTTP 403. No access bypass attempted. |
| India DST | Directory only | Attributed reuse and robots access are permitted; a reliable published-call adapter for the client-rendered site has not been verified. |
| Other directory candidates | Disabled | Endpoints, permitted access, terms and schema need review. |

There are **28 source registry entries and 2 active collectors**. Geographic filters include **250 countries and territories** (249 ISO entries plus GeoNames XK), all seven continents, and a separate EU programme-origin grouping. Countries with no records remain visible as coverage gaps. **This is not a complete worldwide funding database.** No active domestic collector is claimed for Africa, Asia, Oceania or South America. EU programmes are not automatically assigned to every member state or eligible applicant country. Official country-directory sources remain accessible where registered.

Official references:

- [Grants.gov search2](https://www.grants.gov/api/common/search2) and [fetchOpportunity](https://www.grants.gov/api/common/fetchopportunity).
- [Grants.gov API terms](https://www.grants.gov/api/terms-conditions) and [RSS documentation](https://www.grants.gov/connect/rss-feeds).
- [European Commission API documentation](https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/support/apis).
- [GeoNames country data](https://download.geonames.org/export/dump/countryInfo.txt), [licence and continent definitions](https://download.geonames.org/export/dump/readme.txt).
- [European Commission reuse notice](https://commission.europa.eu/legal-notice_en).
- [UKRI terms](https://www.ukri.org/who-we-are/terms-of-use/).

This product uses the Grants.gov API but is not endorsed or certified by the U.S. Department of Health and Human Services.

## Search, classification and data quality

- The default call-year filter uses the current local calendar year, includes closed/archived/expired records, and matches a documented opening or any deadline/cutoff date. Fetch timestamps, source update timestamps and year mentions in titles/descriptions never establish a call year. The current-year option rolls forward automatically; other years cover collected data only, not a complete historical archive.
- A Rust-owned `funding.db` SQLite catalogue is separate from the existing `grantorbit.db`. Search is local, with call year, funder/programme origin, continent, derived status, inferred discipline and potential profile-match filters. The interface pages results in groups of 30.
- Canonical official HTTPS URLs are hashed for stable IDs. URL fragments and `utm_` tracking parameters are removed; meaningful query parameters remain. Duplicate URLs are updated. Different calls with similar titles remain distinct; fuzzy title merging is intentionally absent.
- Each record retains official source ID, external identifier, original title, source link, original-language text, listing fetch timestamp and optional detail fetch timestamp. “Fetched” does not mean independently verified funding availability.
- Source metadata is preserved. Classification and normalized status are derived fields. The research catalogue contains 13 broad areas and 184 specialties, with parent/broader relationships for fields such as AI and machine learning. Multi-select filtering supports any/all combinations; custom research keywords cover specialties outside the catalogue. Other/unclassified remains selectable, and zero-result subjects stay visible. Counts reflect the other active filters.
- Research labels are inferred from title, description and source-provided topical keywords, using word/phrase boundaries. Labels refresh when older records are read, without rewriting the database or fetching another source. Source keywords are retained on future ingestion (EU topic keywords and Grants.gov detail funding categories). Provider names and applicant categories are not used to invent a research discipline. These are keyword heuristics, not an authoritative or exhaustive classification, and limited metadata can miss relevant calls. Partial English/German/French/Spanish vocabulary is supported.
- All EU multi-stage cutoff dates are retained. The next known cutoff is displayed; after it passes, the next future cutoff is selected at read time. A call is not expired until every known cutoff has passed, unless the publisher explicitly marks it closed.
- Search2 currently supplies English metadata. RSS/web records use `und` unless the connector establishes language. Original source text is retained. The Copilot can produce an explicitly unofficial translation into a requested language, using the configured model. There is no automatic cloud translation or paid classification pipeline.
- Past known deadlines become `expired` at read time. Date-only deadlines remain open throughout the stated date in UTC; a source-specific cutoff/timezone may differ. No deadline is invented when the field is absent.
- An open/upcoming record absent from a **complete successful** Grants.gov collection becomes `unlisted`. That means no longer in that collection, not confirmed withdrawal. Previously closed/archived records retain their historical status. Failed or incomplete batches retain the previous catalogue. RSS/web absence never closes an opportunity.
- Some source records have old titles, forecast dates, placeholder future deadlines or incomplete fields. They remain source-attributed; users must verify the official notice. The app does not infer a new deadline from a title or silently change the publisher's date.
- Requests have timeouts, disabled HTTP redirects, a response size limit, a pagination cap and pacing. Repeated page identifiers, schema errors, malformed non-empty dates, external-domain opportunity URLs, DTDs and HTML returned as RSS are rejected. There is no arbitrary URL-fetch UI.

## Document lookup and deadline browsing

Use **Add a call document (optional)** in Discover Funding, or **Find call online** beside a Grant Library document. Text is prepared locally; the user reviews a short public query before sending it to the selected official API. Confirmed source records are deduplicated and remembered locally for future syncs. Lookup supports Grants.gov and exact EU identifiers/full titles only. No arbitrary URL fetch, paid search, document upload to a model or model retraining occurs. Remembered-call refresh rotates across 20 calls per source-sync run, with a 200-call local limit and visible failures. See [the complete workflow and validation](RELEASE-0.5.3.md).

**Deadline within** offers the next 1–12 calendar months, inclusive of today and the final date. Any documented cutoff can match; opening dates and unknown deadlines do not. Choosing a window switches to all collected years to include cross-year deadlines. Other filters still apply.

## Proposal Project Copilot

Discovery's **Use in Copilot** selection is saved on this Mac. Inside a Proposal Project, open **Copilot** and explicitly link a selected call to that project. Prepared project documents, selected grant-library guidelines and linked public metadata can then support preliminary compliance/gap questions. Private project links are held in the workspace database and excluded from shared funding snapshots. Full guidelines must be uploaded to a selected Grant Library; metadata is not the full call. See [project workflow and privacy](RELEASE-0.6.0.md).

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

The CLI refuses to publish a snapshot when any enabled source fails. Collection has a 15-minute overall limit; successful per-source data and diagnostics may remain local, but a failed run does not replace the published snapshot. To retry a single approved source, append its ID, for example `eu-sedia`, after the output path. The SQLite database retains diagnostics. `catalogue.json` exports public opportunities only, never profile preferences, alerts or AI keys.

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
