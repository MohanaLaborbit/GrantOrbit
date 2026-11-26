BEGIN IMMEDIATE;
CREATE TABLE advisor_analyses (
    id TEXT PRIMARY KEY,
    grant_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    task TEXT NOT NULL,
    question TEXT NOT NULL,
    answer TEXT NOT NULL,
    model TEXT NOT NULL,
    routing_reason TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK ((grant_id IS NULL) != (project_id IS NULL))
);
CREATE INDEX idx_advisor_grant ON advisor_analyses(grant_id,created_at);
CREATE INDEX idx_advisor_project ON advisor_analyses(project_id,created_at);
PRAGMA user_version = 3;
COMMIT;
