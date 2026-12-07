# GrantOrbit 0.5.2 — research-area filtering

Discover Funding previously offered only four inferred research labels. It now has a searchable catalogue of **13 broad research areas and 184 specialties**, plus custom research keywords and an Other/unclassified option. Categories remain visible even when the current catalogue has no matching records.

The broad areas are life sciences; physics and astronomy; chemistry and materials; mathematics and statistics; computing and AI; engineering and technology; earth and environmental sciences; energy and transport; medicine and health sciences; agriculture, food and veterinary sciences; social sciences; humanities and arts; and interdisciplinary research/support.

## Behavior

- Use **Research areas → Choose** to find and select a broad area or individual specialties such as genomics, neuroscience, quantum physics, machine learning, cancer research or cybersecurity.
- Select multiple subjects and choose **Match any** for a union or **Match all** for an intersection. AI includes related subfields through explicit broader-field relationships: for example, deep learning also carries machine-learning and AI labels.
- **Find a subject to select** searches the catalogue; it does not apply a call filter until a checkbox is selected.
- **Research keywords in calls** filters call titles, descriptions and topical source keywords. All entered terms must match, with short acronyms matched as whole words. Use it for emerging specialties outside the predefined list.
- Active filters stay visible when the picker is closed and can be removed individually or cleared together. Research filters combine with the existing year, country, continent, status and profile-match filters.
- Counts are based on the other active filters, so selecting one research subject does not hide unrelated subjects or imply that zero-result subjects are unavailable worldwide.

## Classification and data

One authored JSON taxonomy is shared between native classification and the frontend. Its broad coverage spans the six major [OECD FORD domains](https://databrowser.uis.unesco.org/resources/glossary/2442), with practical subject groups and additional specialties. It is not the official OECD classification and is not an exhaustive research ontology.

Labels are inferred from available title, description and topical source keywords. Matching uses complete words/phrases, so `AI` does not match inside `training` or `retail`. Phrases do not cross separate keyword fields. Fields can have multiple labels. Source-provided keywords are retained from EU topic metadata and Grants.gov funding categories on future ingestion. Original source facts remain unchanged; classification alone does not change eligibility or create opportunities.

Existing catalogue records are reclassified when read, so this update works without another network sync. Older records with insufficient text remain unclassified. No AI API, paid service, new data source or database migration is needed. The Copilot receives bounded source keywords within the existing excerpt budget; inferred labels are not treated as official eligibility evidence.

## Verification

- Frontend tests cover catalogue completeness, zero-result subjects, any/all combinations, parent/AI relationships, legacy labels, custom keywords and acronym boundaries, alongside existing year/geographic filters.
- Native funding tests cover classification across requested fields, phrase boundaries, automatic reclassification of old records without database mutation, source keyword retention and taxonomy consistency/cycle detection.
- Passed: 8 frontend tests, 26 funding-engine tests and 13 native workspace/privacy tests (one existing ignored test), TypeScript checks, funding-engine Clippy with warnings denied, and the Xcode debug macOS build.
- Verified the native interface with the existing public verification catalogue in an isolated data folder: selecting Artificial intelligence (AI) returned 126 calls dated 2026 from that snapshot. Counts will change as the catalogue changes. No private workspace or paid AI endpoint was used.

Limitations: labels and keyword matches are preliminary. A funding call may support a subject that is absent from its available metadata. Use broader areas, Other/unclassified, custom terms and the official call to review such cases. Worldwide source coverage remains as documented in [FUNDING.md](FUNDING.md).
