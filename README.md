# GrantOrbit

GrantOrbit is a local-first AI grant advisor and grant-management desktop application for macOS. Use Ollama with automatic model selection, choose another local model server, or explicitly choose your own cloud API. API use requires acceptance of the privacy disclaimer and approval before sending proposal excerpts. Keys stay in macOS Keychain.

## Version 0.9.0 — Download local models

Open **Settings → AI provider → Ollama → Download local models** to search the featured catalogue or enter an exact Ollama library tag. Install the model, choose it under **Installed chat models**, then save the selection for Copilot. Start Ollama from the same settings screen. Model download sizes are estimates. Other compatible model servers manage their own model downloads.

To launch the development build, open [GrantOrbit.xcodeproj](xcode/GrantOrbit.xcodeproj), choose **GrantOrbit → My Mac**, and use **Product → Run**. The build uses the Node and Rust toolchains and produces a runnable Tauri application. For website distribution see the [Apple signing and notarization kit](GrantOrbit_notarization/README.md).

## Version 0.8.0 — Your choice of local model server

Choose **Other local server** in setup or Settings to use a model served by LM Studio, llama.cpp, Jan or another OpenAI-compatible local server. Discover models or enter an identifier, test it, and optionally save an endpoint-scoped token in Keychain. All Copilots use this selection; Ollama and cloud BYOK remain available. See [setup, compatibility and verification](docs/RELEASE-0.8.0.md).

## Version 0.7.0 — Workspace backup and restore

**Settings → Backup & restore** creates verified snapshots in local/external folders, locally available cloud-sync folders, or mounted network/NAS shares. Restore checks every file, previews saved contents, saves a local recovery copy, and restores documents into a new local folder. Keys and downloaded AI models are excluded; direct cloud-provider login and scheduled automatic backups are not included. See [the workflow, format and limits](docs/RELEASE-0.7.0.md). The latest local verification app is in [GrantOrbit_notarization](GrantOrbit_notarization/README.md).

## Version 0.6.1 — User profile and website-distribution kit

Save Name, Position and Organization under **Settings → Your profile**. Details persist locally and personalize the workspace label/avatar independently of AI settings. The [Apple notarization kit](GrantOrbit_notarization/README.md) contains the release app, configuration, scripts and checklist. Its initial app is for local verification; actual Developer ID signing and Apple acceptance are still required before website distribution.

## Version 0.6.0 — Proposal Project Copilot

Open a Proposal Project's **Copilot** tab to compare its proposal against explicitly linked grant calls and selected guideline libraries. Calls marked **Use in Copilot** in Discover Funding are saved and offered for project-specific linking. Ask about compliance, gaps or revisions; answers retain the exact proposal/guideline/public-call excerpts. Local Ollama and consent-controlled BYOK use existing settings. See [the workflow, source limits and verification](docs/RELEASE-0.6.0.md).

## Version 0.5.5 — Open application calls

Discover Funding now shows only source-listed **open calls**, with a remaining documented deadline by default, ordered by the next cutoff. Closed, expired, forecast and project-result records are excluded. Any call year is selected initially so older-year calls still accepting applications remain visible. Research/geographic filters, 1–12 month deadline windows and optional document upload remain available. See [the application-call rules and checks](docs/RELEASE-0.5.5.md).

## Version 0.5.4 — Grant-call list available immediately

The desktop app now includes the verified 7 December 2026 source catalogue: **5,658 calls**, including **4,246 dated 2026**. Missing records load locally without waiting for a network sync, while existing updates and imported calls are preserved. **Browse grant calls** is the default view; **Add a call document (optional)** expands alongside the list. Existing research, geographic and next-1–12-month filters remain available. See [the empty-catalogue fix and verification](docs/RELEASE-0.5.4.md).

## Version 0.5.3 — Document call lookup and deadline windows

Upload a call document to find its official online record, review the match, and remember it in Discover Funding for future source syncs. Grant Library call uploads open the same local preparation flow. Verified lookup supports Grants.gov and exact EU topic identifiers/full titles; other funders remain outside automatic import. Deadline filters cover the next **1–12 calendar months**, including multi-stage cutoffs and dates in the following year. This expands the local database without training an AI model or using paid services. See [workflow, safeguards and limits](docs/RELEASE-0.5.3.md).

## Version 0.5.2 — Research-area discovery

Discover Funding includes a searchable research-area picker with **13 broad areas and 184 specialties**, including life sciences, physics, AI, medicine, engineering, mathematics, environment, energy, agriculture, social sciences and humanities. Select multiple fields using any/all matching, or enter custom research keywords for specialties beyond the catalogue. Inferred labels refresh for existing calls without another sync. See [research filtering and verification](docs/RELEASE-0.5.2.md).

## Version 0.5.1 — Current-year calls and worldwide browsing

Discover Funding defaults to the current calendar year and includes closed and archived calls. A call matches through its documented opening or any cutoff date; unknown dates and years in prose do not establish its call year. Select a different year or all collected years when needed.

Verified collection now includes the European Commission Funding & Tenders API alongside Grants.gov. Country and continent filters expose 250 countries and territories across all seven continents, with explicit record/source counts and coverage gaps. **Geographic browsing does not mean every opportunity worldwide has been collected.** See [0.5.1 changes and verification](docs/RELEASE-0.5.1.md).

## Version 0.5.0 — Discover Funding

- A separate searchable public funding catalogue and a global source registry with explicit verification/coverage states.
- Live-tested Grants.gov API collection, bounded detail enrichment, URL deduplication, expiry, unlisted-call detection and monitored daily sync.
- Research profiles, preliminary relevance/eligibility assistance, in-app alerts and database-grounded multilingual Copilot using existing Ollama/BYOK settings.
- RSS and permitted-web connector tests, with unverified, broken or restricted sources disabled.
- An opt-in GitHub daily catalogue workflow and an Xcode project that builds the existing Tauri macOS app.

The initial 0.5.0 release collected Grants.gov only; 0.5.1 adds EU topics. The source registry remains a roadmap, not complete worldwide coverage. See [coverage, setup, privacy and limitations](docs/FUNDING.md) and [verification results](docs/VERIFICATION-0.5.md).

## Version 0.4.0 — Write, Sheets, and your own API

- OpenAI Responses, Anthropic Messages, Gemini, and HTTPS OpenAI-compatible API generation, alongside automatic/manual Ollama selection. No automatic provider fallback.
- Information-leakage disclaimer when configuring an API, native consent enforcement, and approval of the selected recipient for each analysis.
- Drag-and-drop DOCX, text-based PDF, and XLSX import, with local text preparation for the advisor.
- A Word-compatible rich-text editor with headings, fonts, colours, emphasis, alignment, lists, checklists, images, links, tables, find/replace, page breaks, paper size, orientation, margins, headers, footers and page numbers.
- A spreadsheet workspace with formulas, multiple sheets, row/column operations, formatting, sorting, filters, conditional formatting, validation and find/replace.
- Separate working copies, ten-second autosave, saved file versions, optimistic conflict detection, and original-upload retention. Saving a working copy makes the original inactive for analysis; it remains available in Documents.
- Export documents and analyses as Word/PDF; export spreadsheets as XLSX/PDF. Desktop exports are written to the workspace’s `exports` folder.

This is a practical Office-compatible editing workspace, not full Microsoft Word/Excel parity. DOCX import prioritises document structure; advanced layout, tracked changes, comments, footnotes and fields may be simplified. PDF conversion extracts text, not original layout or scanned images. XLSX interchange preserves core values, formulas, common formatting, merges and dimensions. Filter/validation/conditional-formatting editor features are saved in GrantOrbit’s snapshot but not currently translated into XLSX rules. Macros, charts and pivot tables are not supported. Review exported files before submission. See [the capabilities and verification notes](docs/RELEASE-0.4.md).

## Version 0.3.0

- Redesigned light, dark, and system themes with a modern dashboard, luminous cards, clear navigation, and keyboard focus states.
- Task-aware automatic Ollama selection, with manual override and an installed-model size limit.
- Local source-grounded questions, summaries, preliminary proposal reviews, compliance checklists, and gap analysis.
- Saved analyses with inspectable, versioned source excerpts and Markdown report export to the workspace’s `exports` folder.
- Local search (`⌘K`) across grant libraries, projects, latest document text, and saved analyses.
- Consolidated funder/internal deadlines, project status changes, and document text/version inspection.
- Explicit feature inventory in **Features & help**, distinguishing available features from planned work.

Open a library or project, add text sources, and choose **AI advisor & saved analyses**. For proposal reviews, add proposal text and select a grant library with prepared guidance. AI results are preliminary and require human verification.

Automatic mode selects only verified local chat models with sufficient advertised context. Questions/summaries use the smallest eligible model; review/compliance/gap tasks prefer reasoning capability and then size. This is a heuristic, not a benchmark or dynamic RAM monitor. It never downloads a model or falls back to a cloud model. Increase the size limit in Settings to allow larger installed models; runtime memory requirements exceed model disk size. If only one model is eligible, all tasks use that model.

## Working local workflows

This repository contains:

- a Tauri 2 desktop shell with a React and TypeScript interface;
- an onboarding wizard for local storage and Ollama model selection;
- a Rust-owned SQLite database with versioned migrations;
- native commands for settings, app status, and Ollama discovery;
- editable Ollama model selection and optional cloud-provider credentials stored in macOS Keychain;
- working grant-library creation and deletion;
- working proposal-project creation and deletion, including deadlines and reviewer metadata;
- drag-and-drop or picker-based document imports into UUID-backed managed folders;
- pasted-text sources, local file opening, active/inactive controls, and retained versions;
- immediate local text preparation and chunking for TXT, Markdown, CSV, HTML, JSON, and XML;
- explicit grant-library selection for each proposal project;
- live dashboard totals and review-readiness indicators;
- privacy indicators and light, dark, and system themes;
- architecture and privacy boundary documentation.

DOCX, text-based PDF, XLSX and supported text files are prepared locally during import. PowerPoint, legacy DOC/XLS, encrypted documents and scanned PDFs may need conversion/OCR in another application. Retrieval is keyword-ranked and restricted to active latest versions in the current workspace plus explicitly linked grant libraries. Each request uses up to eight excerpts, capped at 1,000 characters each, with at most two per document. Saved snapshots match the supplied excerpts. AI citation markers are not independently verified.

Funder-specific budget validation, editable workspace metadata, OCR, semantic retrieval, full-document compliance coverage, collaboration and backup/restore UI remain planned. Earlier [0.3 release notes](docs/RELEASE-0.3.md) are retained as historical documentation.

## Development

Prerequisites: the current Node.js LTS release, Rust stable, platform-specific Tauri prerequisites, and optionally Ollama.

```sh
npm install
npm run tauri dev
```

Frontend-only development is available with `npm run dev`. In a normal browser, native calls are unavailable and the UI uses safe preview data; no content is transmitted anywhere.

## Local data

By default, Tauri stores `grantorbit.db` and application data inside the operating system's app-data directory. A user-selected workspace root is recorded during onboarding. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for storage, schema, RAG, citation, and security decisions.
