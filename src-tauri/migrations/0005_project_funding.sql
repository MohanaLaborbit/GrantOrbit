BEGIN;
CREATE TABLE IF NOT EXISTS project_funding_links (
 project_id TEXT NOT NULL REFERENCES proposal_projects(id) ON DELETE CASCADE,
 opportunity_id TEXT NOT NULL,
 PRIMARY KEY(project_id,opportunity_id)
);
PRAGMA user_version=5;
COMMIT;
