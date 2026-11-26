# GrantOrbit 0.3 — local advisor and interface redesign

## Available

| Area | Working features |
| --- | --- |
| Workspace | Grant libraries; separate applicant projects; explicit project-to-library links; status changes |
| Documents | Local managed copies; imports and pasted text; active/inactive controls; retained versions; text/version inspection; open original |
| Preparation | Text extraction/chunks for TXT, Markdown, CSV, HTML, JSON, XML |
| Advisor | Local Ollama questions, summaries, preliminary reviews, compliance checklists, gap analysis |
| Evidence | SQL-enforced workspace scope; active latest versions; saved source snapshots; inspectable excerpt references |
| Models | Local discovery and capability checks; task-aware automatic routing; size cap; manual override; no automatic download/cloud fallback |
| Reports | Saved analysis history; Markdown exports to workspace/exports |
| Organisation | Dashboard counts/recent work; keyword search; funder/internal deadline list |
| Personalisation | Light, dark, system themes; Ollama endpoint/model changes; Keychain-backed provider credentials |

## Important limits

- A model’s size and reasoning capability are selection signals, not proof of quality. No hardware-memory probing or benchmark-based routing.
- The default 12 GB model-size cap may allow only one installed model. In that case the same model serves quick and deep tasks. Larger models require enough memory and a higher explicit cap.
- No cloud generation. Choosing a cloud provider preserves its credentials but the document advisor asks you to switch back to Ollama.
- PDF/Office files are stored, not parsed. Paste relevant text for AI analysis.
- Retrieval ranks keywords, not embeddings; it supplies a bounded selection, not every page. Review findings cannot certify eligibility/compliance.
- AI citations need human verification. Sources are untrusted input; model instructions reduce but cannot eliminate prompt-injection risk.
- Local storage is not application-level encrypted. Protect the Mac account and use appropriate disk encryption/backups.
- Existing document storage cannot be moved by changing the settings path; the app blocks changes that would strand files.
- Deleting workspaces/documents is permanent after confirmation. Back up the workspace and database before destructive changes.
- Generation runs one request at a time. Keep the app open; closing it interrupts generation. If you leave the workspace, a successful result is still saved and appears when reopened.

## Next expected grant-management capabilities

1. PDF/Office extraction and OCR; semantic retrieval; page-accurate citations and broader document coverage.
2. Edit project/library metadata and deadlines; task ownership, reminders, submission checklists.
3. Budget and cost-category validation; evaluation rubrics, scoring, and revision comparison.
4. Backup/restore with integrity checks; recovery/trash; portable workspace migration.
5. Explicitly consented cloud generation, provider testing, usage/cost controls.
6. Structured report editing and DOCX/PDF exports; optional collaboration and audit trails.

These are listed as planned in the app, not exposed as working buttons.

## Verification

- Production TypeScript/Vite build passed.
- Nine automated Rust tests passed: local-only endpoints, model eligibility/routing, document isolation, Unicode chunking, safe filenames, source scope/latest-active filtering, saved analysis/search/version access, and upgrade from schema version 2 with existing project data preserved.
- Separate live integration test passed with local Ollama and `mistral:latest`. Only a synthetic grant deadline excerpt was sent.
- Browser interface checks: onboarding, light/dark appearance, navigation, project creation, and advisor task presentation. Native commands are tested separately; browser preview does not perform AI generation.
- Packaged macOS app launched successfully, displayed existing workspace records, connected to Ollama, and previewed real automatic routing. At the default 12 GB limit both quick and review tasks selected `mistral:latest` (4.1 GB).
- Apple Silicon `.app` and `.dmg` release bundles built successfully.

## Mac distribution

The app is built with Tauri, React, and Rust. It is a macOS desktop app, not a native Swift/Xcode project. The local build targets this Mac’s Apple Silicon architecture. It is not notarized for public distribution.
