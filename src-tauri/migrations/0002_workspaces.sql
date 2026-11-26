BEGIN IMMEDIATE;

ALTER TABLE proposal_projects ADD COLUMN funding_scheme TEXT;
ALTER TABLE proposal_projects ADD COLUMN grant_call TEXT;
ALTER TABLE proposal_projects ADD COLUMN internal_deadline TEXT;
ALTER TABLE proposal_projects ADD COLUMN reviewer TEXT;
ALTER TABLE proposal_projects ADD COLUMN notes TEXT;

CREATE INDEX IF NOT EXISTS idx_projects_internal_deadline
    ON proposal_projects(internal_deadline);

PRAGMA user_version = 2;
COMMIT;
