# GrantOrbit 0.5.1 — current-year calls and geographic coverage

Requested behavior: Discover Funding should show current-year calls, including closed calls, and expose country/continent coverage.

## Changes

- Defaults to the current calendar year, with all statuses included. Uses documented opening or any deadline date; old calls with unknown dates no longer appear simply because they were fetched recently. The current-year option advances automatically on a year change. Other years and all collected dates remain selectable.
- Fetches Grants.gov across all statuses, retaining live calls and current-year historical calls. Unsupported date filter parameters were verified as ineffective and are not relied upon.
- Adds a working EU Funding & Tenders collector. Typed multipart parts fixed the earlier HTTP 500 failures. Three scopes collect open/upcoming topics and current-year closed topics by opening and cutoff date. Duplicate index documents are merged by the publisher's topic identifier; repeating a whole page remains an error.
- Preserves EU multi-stage deadlines. Expiry and displayed next cutoff advance through every known source date.
- Adds country and continent filters, readable geographic names and a Worldwide coverage view. All 249 ISO country/territory entries plus GeoNames XK are available, grouped across all seven continents. EU programmes have a separate origin. Countries without data stay visible, with zero collected records and the actual source-review state.
- Expands the registry to 28 entries and records newly verified permission/access limitations. No unverified connector was activated, and no fabricated funding records were added.
- Includes source and licence attribution for EU metadata and GeoNames geographic metadata. No third-party call documents, images or logos are copied by the EU collector.
- Adds a 15-minute collection limit and an optional CLI source ID for targeted retries. Preserves existing private workspaces and settings.

## Live verification, 7 December 2026

- Grants.gov full scan retained **3,734** records.
- EU scoped sync retained **1,924** unique topics.
- Combined catalogue: **5,658** records, including **4,246** with a documented 2026 opening or cutoff.
- Among those 2026 records, source statuses included **1,746 closed**, **1,530 archived**, **581 open** and **389 upcoming**, before dynamic date-derived expiry.
- Counts are verification results, not guaranteed completeness or ongoing availability. Public verification artifacts are retained under the ignored `output/funding-verification/` folder.

## Tests and build

- Frontend: 5 tests cover combined filters, safe browser preview, closed current-year calls, exclusion of stale prose/fetch timestamps, multi-stage dates and country/continent coverage without invented records.
- Funding engine: 21 tests cover existing ingestion safeguards plus current-year history retention, EU metadata/date parsing, typed multipart requests, historical status preservation and rolling multi-stage expiry.
- Native app: 13 tests passed; the existing optional live-model test remains ignored by default.
- TypeScript check, funding-engine Clippy, and Xcode debug macOS build are checked for this release. Native UI is verified with isolated data under `/tmp/grantorbit-year-verify`.

## Coverage limits

The geographic directory covers all countries/territories and continents; **collection does not cover every opportunity in every country**. Active collectors are Grants.gov and EU Funding & Tenders. Pending or restricted sources are shown explicitly. A funder's origin is not an applicant's eligible country. No domestic collection is claimed for Africa, Asia, Oceania or South America. Antarctica-related funding may originate in agencies based elsewhere.

GitHub scheduled publication still requires the workflow on the default branch and the existing explicit repository-variable opt-in. No paid service or billing setting was enabled by this update.
