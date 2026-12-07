# GrantOrbit 0.5.5 — open calls accepting applications

Discover Funding now lists **open application calls**, rather than a mixed list of current-year historical, closed and forecast opportunities. The default covers any call year, so a call opened in an earlier year remains visible while applications are still open. Calls are sorted by the nearest remaining application cutoff.

## Application-call rules

- The source must mark the record **open**. Closed, archived, expired, withdrawn, unlisted, awarded/funded, unknown-status and upcoming records do not appear in the list.
- The record must link to the supported official application-call page: a Grants.gov opportunity-detail page with its matching numeric ID, or an EU Funding & Tenders topic-detail page with its matching identifier. Project-result, CORDIS project, metadata-only, unrelated-domain and arbitrary URLs are excluded. EU ingestion already requires grant-topic type `1`; its non-topic rejection remains in place. Titles containing the word “project” are not discarded: genuine open calls can fund proposed projects.
- A known opening date must have arrived. Invalid dates and calls whose every deadline has passed are excluded. A cutoff today remains visible for the date; exact closing times and source timezones still require checking the official notice.
- By default a documented deadline today or later is required. The explicit **Include source-listed open calls without a deadline** checkbox admits open-status records with no supplied closing date, clearly labelled for funder verification. Unknown status is never admitted.
- Multi-stage calls use the next remaining cutoff for display and sorting. All source cutoffs remain inspectable. Date filters for the next 1–12 calendar months, research subjects/keywords, profile relevance and geography continue to combine with these application rules.
- **Clear all filters** keeps the open-call restriction. There is no closed/history status selector in the application list. Country/source counts on the browsing/coverage page describe the same open-call pool.
- Document upload remains optional alongside browsing. Its search results now show only currently open official application calls among the first 20 API matches. Confirmed imports do not bypass the browsing rules.

Historical source records remain in the local database for source tracking and existing saved evidence; they are not shown as application opportunities. This does not delete local documents or saved analyses. Being open is not a determination that every researcher can apply: full nationality, host, institution, career, topic and other rules must still be checked.

## Verification

The 7 December 2026 bundled snapshot yields **937** open calls with known remaining deadlines and **47** additional open calls without supplied deadlines when explicitly included. One legacy EU metadata JSON URL is conservatively omitted because it is not an application-page link. These counts describe the dated snapshot, not exhaustive worldwide coverage or a permanent live count.

Frontend regression tests reject historical/future/status-unknown records and funded-project/result URLs even when they have future dates. They retain older-year open calls, today's cutoffs and multi-stage calls and test next-deadline sorting. The test also exercises the actual shipped snapshot.

Passed: 14 frontend tests, 33 funding-engine tests and 13 native workspace/privacy tests (60 passed), TypeScript checks, funding-engine Clippy with warnings denied and the Xcode debug build. The existing native ignored test and opt-in full network test remain outside this run.

Native UI verification in an isolated workspace confirmed the default 937 open calls across any call year, 30 open-application cards on the first page, no closed/upcoming cards, and nearest cutoffs first. The explicit no-deadline checkbox increased the pool to 984; disabling it restored 937. Opening the optional upload panel preserved the 937-call list.

Live public API probes on 7 December 2026 verified Grants.gov `posted` opportunity responses and EU grant-topic type `1` / open status `31094502` responses. Only small samples were inspected; this was not a new complete catalogue sync. Per-record fetched timestamps and the snapshot date remain visible. Use Sync official sources for a new collection.

References: [Grants.gov status definitions](https://www.grants.gov/help/search-grants/search-grants-tab), [EU Funding & Tenders APIs](https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/support/apis). Existing collection remains limited to the enabled official connectors described in [FUNDING.md](FUNDING.md).
