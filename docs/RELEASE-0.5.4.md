# GrantOrbit 0.5.4 — restore an immediately available call list

The delivered app opened the real local funding database with zero records and no sync history. The populated catalogue previously used for verification lived in an isolated folder and was not shipped with the app. Document upload had not removed the list component, but users could still see an empty list until a manual sync finished.

## Changes

- Ship the verified public source snapshot from **7 December 2026, 12:22 UTC**, containing **5,658 calls** (3,734 Grants.gov and 1,924 EU topics). **4,246** calls have documented 2026 opening/cutoff dates. These are fetched source records, not generated grants or a claim of complete worldwide coverage.
- When the native funding catalogue is first opened, validate the bundled snapshot and insert missing official records into the local database in one transaction. Existing calls, newer source facts, imported calls, profiles, preferences and remembered-call tracking are preserved. Reopening does not duplicate records or overwrite later sync results.
- Retain original per-call fetched timestamps and show the bundled snapshot's date. Bundling records does not create fictitious successful sync history or enable daily network access. The existing Sync official sources control remains available for current information.
- Make **Browse grant calls** the default tab. Put **Add a call document (optional)** beside the grant-call heading; upload expands an additional panel while the list remains on the same page. Research, country, continent, year, status and 1–12 month deadline filters remain available.
- Add **Clear all filters** and show a loading message instead of flashing an empty-catalogue notice while the database loads.
- Keep generated dated app deliveries out of source commits. The updated verification app is copied to the existing `2026-12-07/GrantOrbit.app` delivery path.

## Validation

Regression checks start with an empty database and verify the actual shipped snapshot yields 5,658 records and 4,246 dated 2026, with no fabricated sync result. Additional tests prove insertion is idempotent, supplements imported records, preserves existing source updates/profile preferences and rejects an invalid snapshot atomically.

Passed: 11 frontend tests, 33 funding-engine tests and 13 native workspace/privacy tests (57 passed). The existing native ignored test and opt-in network test were not run for this offline bootstrap fix. TypeScript, funding-engine Clippy with warnings denied and the Xcode debug build passed.

Native UI verification used a fresh isolated database with no prior funding file or sync. Discover Funding showed 5,658 fetched records and 4,246 results for 2026. Expanding the optional upload panel retained the same results and 30 visible official call links on the first page. Closing upload restored the normal browsing layout.

The snapshot remains a dated offline starting point; calls and their status/deadline can change. Refresh official sources and review the official notice. Collection scope remains Grants.gov and EU Funding & Tenders, not all funders worldwide. Browser-only preview remains empty by design; the shipped catalogue is loaded by the native desktop app.
