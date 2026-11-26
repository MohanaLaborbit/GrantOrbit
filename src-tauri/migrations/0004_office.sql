BEGIN IMMEDIATE;
CREATE TABLE editor_drafts (
    document_id TEXT PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
    source_document_id TEXT REFERENCES documents(id) ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK(kind IN ('word','sheet')),
    revision INTEGER NOT NULL,
    content_json TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
PRAGMA user_version=4;
COMMIT;
