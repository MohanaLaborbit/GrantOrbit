# GrantOrbit 0.5.3 — call documents and upcoming deadlines

Discover Funding now has **Deadline within → Next 1–12 months** and an **Import call document** tab. Existing workspace documents, research filters and current-year browsing are preserved.

## Deadline windows

Each window starts today and ends the requested number of calendar months later, inclusive. Month ends clamp correctly (31 January → 28/29 February), using this Mac's local calendar date and date-only comparisons that avoid daylight-saving shifts. Any documented multi-stage cutoff can match. Unknown, invalid and past deadlines cannot establish an upcoming deadline; an opening date alone cannot match.

Selecting a window switches Call year to All collected years so a December search includes next-year deadlines. Users can narrow the call year afterward. Country, continent, research, profile-match and status filters still apply. The deadline filter is a date filter: select an open status separately to exclude closed calls with a future documented date.

## Document-assisted discovery

1. Open **Discover Funding → Import call document**, then choose a PDF, Word (.docx), text or Markdown file (up to 30 MB), or enter a public identifier directly.
2. The app extracts text locally and suggests a title/identifier from readable text. PDFs need a text layer; scanned PDFs require OCR. PDF hyperlink annotations alone may not supply visible identifiers.
3. Review/edit the short public query and choose an official API. **Find online** sends only that query to the selected API. It does not send the file or full text to a search engine or AI service.
4. Review the returned identifier, title, source link, dates and status. **Confirm match & remember call** adds the official record to the local catalogue. Existing URLs are updated without duplication. No document text becomes an authoritative grant record.
5. The call stays in Discover Funding across restarts. Imported identifiers are retained separately from ordinary listings and are included in future manual/daily source syncs, even when outside the normal current-year collection scope. Refresh rotates through 20 remembered calls per sync (up to 200 remembered calls). Failures retain existing records and appear in Source monitoring. Daily refresh requires the existing daily-sync setting and a running app.

In **Grant Library**, uploading into **Call Documents** opens the same lookup panel with the uploaded text prepared locally. Only the first new file in a batch opens automatically; use each document's **Find call online** button for the others or existing documents. Lookup is an optional action and does not change document storage or project knowledge-source selection.

Remembering calls expands the persistent local database. No model weights are trained, no AI key is required and no paid service is invoked. It does not automatically grant permission to crawl new domains or discover all later editions of a call.

## Verified scope and safeguards

- **Grants.gov:** keyword/title/call-number search and numeric detail identifiers. Numeric IDs resolve through the fixed official detail API to an opportunity number for exact lookup. All published statuses can be returned.
- **EU Funding & Tenders:** exact topic identifier or full official title, including historical topics. Partial-title lookup is not supported. The API's free-text parameter can return unrelated results, so structured exact matching is required.
- Other funders/countries remain outside document import until an official connector is implemented and reviewed. An unmatched document remains local and does not create a fabricated grant.
- Only fixed, reviewed API endpoints are contacted. URLs in documents are parsed for known call identifiers; arbitrary document URLs are never fetched. Query limits are enforced by the native backend.
- The frontend can remember only a native cached result fetched from an official API within the last 24 hours; it cannot submit arbitrary grant payloads. Official-domain and date validation apply again on save. Shared catalogue snapshots do not include document text, search queries or the local remembered-call tracking table.
- Source metadata can omit a description, deadline or eligibility. Such fields remain unknown. Imported calls may be hidden by filters; clear filters or select All collected years to inspect them.

## Validation

Automated checks cover all twelve windows, month ends and leap years, cross-year and multi-stage cutoffs, combined filters, public identifier suggestions, rejected/expired import candidates, source validation, persistent deduplication and preservation of richer existing source details. An explicit opt-in integration test exercises real lookup, confirmation, duplicate confirmation, persistence and refresh against both official APIs, including an EU no-match result. It uses an isolated temporary database and never adds fixtures to the user's catalogue.

Passed: 11 frontend tests, 30 funding-engine tests, 13 native workspace/privacy tests and the explicit live integration test (55 executed tests); the existing ignored native test remains ignored. TypeScript, funding-engine Clippy with warnings denied, and the Xcode debug macOS build passed. The Xcode verification bundle is signed locally after copying so its resources are sealed; this is not distribution signing/notarization.

Native UI verification in an isolated data folder confirmed all twelve deadline choices and the cross-year one-month window (7 December 2026–7 January 2027: 107 records in the verification snapshot). The import panel and native document picker opened. macOS accessibility automation timed out during file selection, so the complete native file-selection/confirmation sequence still requires manual verification. The live integration test separately verified the underlying online lookup/save/reopen/refresh path for both APIs. No private workspace documents were used for those checks.

API references: [Grants.gov search2](https://grants.gov/api/common/search2), [Grants.gov API guide](https://www.grants.gov/api/api-guide), [EU Funding & Tenders APIs](https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/support/apis). Existing worldwide collection limits remain in [FUNDING.md](FUNDING.md).
