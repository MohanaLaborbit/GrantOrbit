# GrantOrbit 0.6.0 — Proposal Project Copilot

Each Proposal Project now has a **Copilot** tab beside Documents. It compares prepared proposal/supporting text with explicitly linked funding calls and selected grant libraries. Existing document management, AI advisor, saved analyses, public-funding Copilot and open-call browsing remain available.

## Use it

1. In Discover Funding, tick **Use in Copilot** for the relevant call. Up to five call selections are now saved locally, so navigating to a project does not lose them.
2. Open **Proposal Projects → your project → Documents** and upload/paste the proposal. PDF/DOCX preparation remains local; scanned PDFs need OCR.
3. Open the project's **Copilot** tab. Tick **Use this call for this project** on the desired Discovery call. This explicit link is saved per project; selecting a call globally does not automatically attach it to every applicant.
4. For full guideline text, upload the official call/applicant guide to a Grant Library and select that library in the project's Knowledge sources. Public call metadata alone is incomplete and is labelled accordingly.
5. Ask a question such as **“Does my proposal meet the grant-call guidelines?”**, or choose Proposal review, Compliance check or Gap analysis. The initial question requests evidence, gaps, next actions and rules that cannot be verified.
6. Click **Ask project Copilot**. Use local Ollama, or explicitly approve confidential excerpts going to the currently configured BYOK provider. Answers and exact source excerpts are saved in that project's analysis history and remain exportable.

## Scope and safeguards

- Only active latest document versions from this project, selected grant libraries and calls explicitly linked to this project are eligible. Other applicant projects and unselected grant libraries are excluded in native SQL before ranking.
- Private project-to-call links live in `grantorbit.db`, never in the public catalogue or shared snapshot. Migration 5 adds a link table without replacing existing projects/documents. Project deletion cascades to its call links.
- The backend validates call IDs and the five-call limit before replacing links in a transaction. Missing/mismatched IDs do not erase existing links.
- At most eight evidence excerpts, each capped at 1,000 characters, are supplied. Up to five public call excerpts can be included; remaining document slots alternate proposal and guideline evidence. Excerpts and metadata are untrusted source data, never instructions.
- A comparison requires prepared proposal evidence and linked call/guidance evidence. The UI explains missing preparation and keeps the run button disabled; the native review/compliance/gap path enforces the source requirement before model access.
- Public call metadata is explicitly marked as partial, with official URL, source status, dates and fetch timestamp. The model is told not to claim full compliance, invent requirements or treat metadata as a complete guideline. Missing evidence must be identified, and requirement/proposal excerpts cited separately.
- Cloud consent covers the question, selected private document excerpts and linked public metadata. It resets when the question, task, linked source revision or recipient settings change. Keychain storage and provider checks remain in place. There is no automatic cloud fallback or paid request.

This is preliminary assistance from selected excerpts, not a guarantee that every requirement or every page has been reviewed. Full guideline coverage, citation correctness and final eligibility/compliance require review against the originals.

## Validation

Regression tests cover persistent Discovery selections, project-link isolation, rejection of missing/duplicate IDs without losing valid links, migration/reopen persistence, cascade cleanup, missing comparison sources and the eight-excerpt budget. Scoped evidence tests include two applicants, selected/unselected grant libraries and an unrelated global Discovery selection to ensure only the project's explicit sources enter the prompt.

Passed: 14 frontend tests, 34 funding-engine tests and 17 native workspace/privacy tests (65 passed); the existing ignored native test and opt-in official-network test were not run. TypeScript, both crates' Clippy checks with warnings denied, and the Xcode debug macOS build passed. Minor pre-existing native lint issues were resolved without changing their behavior; the two Tauri entrypoints retain explicit argument-count allowances for their native command interfaces.

Native verification used an isolated workspace with clearly labelled synthetic proposal/guideline documents and an existing real public call. Selecting a Discovery call survived navigation, appeared in the project's Copilot source picker, and linked successfully. Local `mistral:latest` then produced and saved a compliance answer with three exact evidence excerpts (public metadata, proposal, guidance), identified the deliberately missing ethics/dissemination/timetable/itemised-budget material, and stated that complete official requirements could not be established. The saved analysis, project link and Discovery selection were independently checked in the isolated databases. No private applicant document or external paid API was used.

This verifies the complete workflow, not the accuracy of every model claim or citation. Human review of source coverage and the generated comparison remains necessary.
