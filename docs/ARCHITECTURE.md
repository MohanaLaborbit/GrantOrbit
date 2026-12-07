# GrantOrbit technical architecture

## Decision summary

GrantOrbit uses a Tauri 2 desktop shell, React with strict TypeScript for the interface, and Rust for trusted local capabilities. SQLite is the system of record. A later Phase 2 vector adapter will use LanceDB locally, while vector metadata and source lineage remain in SQLite. Ollama is the private default and is accessed at its loopback address by Rust, not directly by web UI code. Optional cloud providers are disabled until the user explicitly selects one and supplies a credential.

This split keeps the presentation layer replaceable, gives file and network access a narrow typed boundary, supports macOS and Windows, and avoids bundling a general-purpose local web server.

## Repository structure

```text
src/                         React application
  components/                reusable UI and application shell
  features/setup/            first-run setup
  features/settings/         settings and diagnostics
  lib/                       typed native bridge and domain types
  styles/                    design system and layouts
src-tauri/                   trusted desktop process
  capabilities/              explicit Tauri permissions
  migrations/                append-only SQLite schema
  src/                       commands, storage, Ollama client
docs/                        architecture and operational decisions
```

Future domain modules live below `src/features` and `src-tauri/src`: grants, projects, documents, ingestion, rag, chat, review, compliance, citations, search, export, settings, and security. Parsers that are unsafe or substantially better in Python may later run in an isolated, bundled sidecar with a narrow JSON-lines protocol; Python is not required for Phase 1.

## Data model and boundaries

`grant_knowledge_bases` owns reusable grant material. `proposal_projects` owns applicant work. A project can explicitly select one or more knowledge bases through `project_grant_links`; there is no implicit cross-grant link. Documents belong to exactly one scope, enforced by a check constraint: either a grant knowledge base or a proposal project, never both.

Conversations follow the same exclusive scope rule. Every message, generated output, retrieval run, and citation is persisted. Retrieval runs record the project and the exact selected grant IDs so an answer is reproducible and auditable.

The complete Phase 1 schema is in `src-tauri/migrations/0001_initial.sql`. Important entities are:

- settings and schema migrations;
- grant knowledge bases and proposal projects;
- explicit project-to-grant links;
- documents, versions, extracted sections, chunks, and index jobs;
- conversations, messages, retrieval runs, retrieval hits, and citations;
- saved outputs, deadlines, prompt templates, and audit events.

Foreign keys are enabled. Deletes cascade only within an owned aggregate. File deletion will be a separate, recoverable application operation rather than a database cascade side effect.

## Local RAG architecture

1. The query is attached to one project or one grant knowledge base.
2. A context policy resolves allowed scope IDs from explicit links and the user's current selection.
3. Ollama creates a query embedding locally.
4. The vector adapter searches only partitions for those allowed IDs.
5. SQLite filters inactive, superseded, or deleted sources and supplies canonical metadata.
6. A reranker balances semantic relevance, document priority, heading proximity, and freshness.
7. The prompt builder places proposal evidence and grant evidence in separately labelled blocks with stable source tokens.
8. Ollama generates an answer with source tokens. The citation validator rejects unknown tokens and records exact retrieval hits.
9. If evidence is insufficient, the response must state that it cannot be verified from selected sources.

Vector rows use opaque chunk IDs. They never become the metadata authority. Rebuilding a vector partition cannot lose document history or citations because those remain in SQLite.

## Document ingestion

An append-only document version is created after safe filename normalisation, canonical-path validation, content hashing, and a copy into managed storage. A job then detects type, extracts local text and tables, runs OCR only when needed, cleans without destroying page boundaries, identifies headings, creates semantic chunks with overlap, requests embeddings from Ollama, writes a scope-specific vector partition, and atomically marks the version indexed. The SHA-256 content hash prevents unchanged files from being reprocessed. Failures remain visible and retryable; the original file is never silently discarded.

Parsers run locally. Web import is a separate explicit user action; fetched pages preserve the requested URL, retrieval time, page title, content hash, and a local snapshot.

## Ollama integration

The Rust `OllamaClient` accepts loopback endpoints only and has bounded timeouts. Phase 1 implements health/model discovery via `/api/tags`; later phases add `/api/chat` and `/api/embed`, streaming cancellation, request-size limits, and structured errors. Model names come from Ollama dynamically and are stored separately for chat and embeddings. OpenAI, Anthropic, Google Gemini, and OpenAI-compatible providers may be configured explicitly; GrantOrbit never falls back to them automatically.

## Citations

Every chunk has stable lineage to a document version, page range, section, heading, and source URL where applicable. A `retrieval_run` freezes scope and model configuration; `retrieval_hits` store rank and score; `citations` connect an answer to the hit and quoted character range. The UI will open the locally stored source at the cited location. Generated claims without validated evidence are labelled as unverified rather than receiving invented citations.

## Security and privacy

- Tauri capabilities expose only the minimum native commands; the webview has no shell or arbitrary filesystem permission.
- The content security policy blocks all network destinations except loopback Ollama.
- The Rust layer validates that Ollama endpoints are loopback and owns database/file paths.
- No telemetry, analytics, remote logging, automatic cloud AI fallback, or account system is included.
- Cloud API keys are stored in the operating system credential vault and are never written to SQLite or application logs.
- Logs contain identifiers, durations, and error classes—not document bodies or prompts.
- Managed files use random IDs; user-facing names are metadata, preventing traversal.
- Temporary files use OS-private locations and are removed after successful processing.
- Later application lock support should store derived credentials in the OS credential vault and optionally encrypt backups.

The app can access the internet only through a future explicit web-import command, never through the general AI path.

## UI and navigation

The permanent sidebar provides Overview, Grant Library, Proposal Projects, Review Centre, and Settings. A persistent status pill shows that Local AI keeps data on this computer. First launch is a six-step setup flow: welcome, Ollama detection, chat model, embedding model, storage location, and local AI test/confirmation.

Routes are represented as typed application views in Phase 1 and can move to a router once deep linking is needed. Screens that depend on future phases state that clearly; they do not use mock uploads, fake indexing, or fabricated AI results.

## Delivery sequence

- Phase 1: shell, navigation, database, settings, Ollama discovery, storage structure.
- Phase 2: grant library, ingestion, embeddings, vector partitions, grant chat, citations.
- Phase 3: applicant projects, explicit grant selection, project RAG, conversations.
- Phase 4: reviews, compliance, evaluation, gap analysis, saved analyses.
- Phase 5: version comparison, selected-text assistance, exports, scorecards.
- Phase 6: dashboard, deadlines, search, templates, backup and restore.
- Phase 7: packaging, migrations, performance, security review, and broad tests.


## Funding catalogue (0.5)

The `funding-core` Rust package owns public source collection, normalization, classification, source monitoring, profile matches, alerts and snapshot import/export. Both its headless CLI and the Tauri bridge use the same code. The native app uses a separate `funding.db`; existing workspace migrations are unchanged. Public catalogue exports contain opportunities only. Keys remain in Keychain and private workspace content never enters collection jobs. The native scheduler is opt-in and shares a SQLite lease with manual and CLI syncs.

The new funding Copilot retrieves selected database IDs in the native process, bounds source context, exposes the exact excerpts, and uses the existing local-model/BYOK boundary. Cloud approval is bound to the current provider, API base URL and model. This catalogue is local plus an optional GitHub-published snapshot; it is not a hosted multi-tenant database. See [FUNDING.md](FUNDING.md) for active coverage and [VERIFICATION-0.5.md](VERIFICATION-0.5.md) for tested behavior and limitations.
