# GrantOrbit 0.7.0 — Backup and restore

## Using backups

Open **Settings → Backup & restore**. Save edits in any document/spreadsheet editor first; snapshots include saved data only. Close other copies of GrantOrbit, especially before restoring.

1. Select **Local storage / external drive**, **Cloud-synced storage**, or **Network storage / NAS**.
2. Browse to an existing destination folder, or enter its absolute path. Choose a folder outside the active app-data and document workspace folders. A disconnected destination fails; GrantOrbit does not silently choose another location.
3. For cloud storage, use an installed provider's locally accessible sync folder, such as iCloud Drive, Dropbox, Google Drive or OneDrive. For a network share, mount SMB/NFS/NAS in Finder first.
4. Review the private-data notice, authorise the selected destination, and choose **Create backup**. Keep the app and connection open. The completed folder ends in `.grantorbitbackup`; retain the whole folder and its `manifest.json`.
5. For cloud storage, confirm upload completion in the provider's app. GrantOrbit confirms a verified local write, not remote upload or retention.

Backups are manual. There is no direct cloud-provider login, background upload, cloud account subscription, automated backup schedule, or live multi-computer database synchronisation. Any provider that supplies an ordinary readable/writable local folder can be used; provider-specific and live NAS services have not been independently certified. File-provider placeholders must be available to read. Network access, credentials, permissions, quotas, cloud conflict resolution and retention are managed by the operating system/provider.

## What is included

- A consistent SQLite snapshot of `grantorbit.db`: project and grant libraries, links, saved documents and all versions/chunks, office editor drafts, saved analyses and history tables, profile and app settings.
- A consistent SQLite snapshot of `funding.db`: discovered/saved calls, source history, preferences, alerts and remembered document-search candidates.
- Managed workspace `grants/`, `projects/`, and `exports/` files, plus the app's `vectors/` folder if present.
- A versioned manifest with timestamps, app/schema versions, record counts, file sizes and SHA-256 hashes.

Keychain API keys, Apple signing/notarization credentials, Ollama model downloads, application executables, unsaved edits, browser-preview data, caches outside the listed folders, arbitrary files in the workspace root, and existing backups/temp folders are excluded. Files intentionally kept under the managed folders are included, even if they are no longer referenced by the database.

Backups are **not encrypted by GrantOrbit**. They contain private proposal documents, profile details and saved outputs. Choose protected storage and trusted providers. The manifest detects accidental corruption/incompleteness; it is not a cryptographic signature proving who created a backup. Restore only backups you trust.

## Restoring

1. Download the entire cloud backup locally or reconnect/mount the original drive/share.
2. Under **Restore from a backup**, choose the `.grantorbitbackup` folder itself, then **Validate backup**.
3. Check its creation date, version and record counts. Validation reads every file, checks sizes/hashes, SQLite integrity/foreign keys, supported schemas, and document-file references. Unsafe paths, symbolic links, duplicate/unexpected files, missing documents and unsupported formats are rejected.
4. Save edits, close other app copies and explicitly confirm replacement of the current app data. Choose **Restore backup**.
5. GrantOrbit rechecks and stages the backup locally, then creates a verified recovery backup of the current saved data under the app-data folder's `recovery-backups/`. If this recovery backup fails, active databases are not replaced.
6. Documents are restored into a new `restored-workspaces/<unique>/workspace` folder under local app data. The previous document folder is left intact. Database contents are replaced using SQLite's backup API. A handled failure during replacement attempts to roll back both databases and the vector folder, and reports the recovery path.
7. On success, the app displays the recovery and restored-workspace paths. Choose **Reload GrantOrbit** to refresh every view. Keep the recovery copy until you have checked your projects, documents, drafts, saved analyses and funding calls.

A recovery backup uses the same format and can be selected in the same restore screen. Restoring is a snapshot replacement, not a merge. The app executable is not reinstalled. Enough local free space is needed for staging plus a full recovery backup; old document folders/recovery copies are retained and are not automatically deleted. Interrupted restores or hardware/storage failure can require selecting a recovery backup manually; replacement of the two databases is not one crash-atomic transaction across both files.

Storage paths are remapped to this Mac. AI processing returns to local Ollama at `http://localhost:11434`; external API consent and daily funding sync are reset for review. Existing Keychain entries are left untouched, but are never imported from a backup. Download missing models or reconfigure API access as appropriate before resuming AI work. Daily sync can be enabled again in Discover Funding.

## Format and compatibility

Format version 1 supports the current GrantOrbit schema version 5. Unsupported/future schemas are rejected; there is no import from arbitrary SQLite databases, ZIP archives or third-party backup formats. Each snapshot is a separate folder, written under a hidden `.partial` staging name and renamed only after verification. SQLite online backup captures committed data, including live WAL contents, into standalone database files; it never copies a live `.db` without its WAL.

Limits: at most 100,000 payload files, a 32 MiB manifest, and 64 levels of nesting. Symbolic links and special files in managed folders are rejected rather than followed. Files are streamed; there is no whole-workspace memory allocation. Cloud/network synchronisation is not a transaction, so always wait for all files to sync; an incomplete folder fails validation. Backups have no retention cleanup or incremental deduplication.

## Verification

Automated native tests cover a portable full round trip and restoring the recovery backup; saved documents, editor drafts, project/library links, profile, analyses, public calls and vectors; remapped paths and reset consent/sync; corrupted/missing files; unsafe/duplicate/unknown/future manifest entries; rehashed modified database schemas and document paths; stale preview tokens; active funding leases; unavailable destinations; symbolic links; and an injected failure after the first database replacement with rollback of both databases and vectors. Local/cloud/network destination types are exercised using temporary filesystem folders, not actual external provider accounts or a live NAS.

Frontend bridge tests ensure browser preview cannot fabricate a completed backup and that desktop requests carry destination type, validated manifest token and explicit restore confirmation. Existing frontend, native, funding and notarization-preflight checks are rerun for this release. Native desktop verification uses an isolated debug data folder and synthetic documents, never the user's real workspace or external storage.

Verified for this delivery: TypeScript check; 17 frontend tests; 28 native tests (9 backup-specific), with one pre-existing live Ollama test skipped; 34 offline funding tests; native Clippy with warnings denied; two notarization-kit tests; optimized release build; Xcode Debug build; and local app signature verification. An existing optional live-network test is not enabled. The native UI round trip created a backup, saved a different profile, validated/restored the backup, reloaded and confirmed the original profile, project and document list. File inspection confirmed the restored document's hash, the untouched original file and the changed profile in the recovery backup.

The notarization kit also now recognises Hardened Runtime when codesign reports combined flags such as `(adhoc,runtime)`; this corrects status reporting without treating an ad-hoc signature as Developer ID or Apple acceptance. The release build completed despite a local Rust debug-info stripping warning caused by a missing `libLLVM.dylib`; signature verification passed.

The delivery app remains a local verification build until it is signed with Developer ID and accepted by Apple's notarization service. Follow the [notarization kit](../GrantOrbit_notarization/README.md) before publishing it on a website.
