PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS grant_knowledge_bases (
    id TEXT PRIMARY KEY,
    parent_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE RESTRICT,
    name TEXT NOT NULL,
    description TEXT,
    funder TEXT,
    programme TEXT,
    call_identifier TEXT,
    deadline TEXT,
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'ready', 'indexing', 'error', 'archived')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    archived_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_grants_parent ON grant_knowledge_bases(parent_id);
CREATE INDEX IF NOT EXISTS idx_grants_status ON grant_knowledge_bases(status);

CREATE TABLE IF NOT EXISTS proposal_projects (
    id TEXT PRIMARY KEY,
    applicant_name TEXT NOT NULL,
    title TEXT NOT NULL,
    acronym TEXT,
    reference_number TEXT,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'on_hold', 'submitted', 'awarded', 'declined', 'archived')),
    deadline TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    archived_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_projects_status ON proposal_projects(status);
CREATE INDEX IF NOT EXISTS idx_projects_deadline ON proposal_projects(deadline);

CREATE TABLE IF NOT EXISTS project_grant_links (
    project_id TEXT NOT NULL REFERENCES proposal_projects(id) ON DELETE CASCADE,
    grant_knowledge_base_id TEXT NOT NULL REFERENCES grant_knowledge_bases(id) ON DELETE RESTRICT,
    is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (project_id, grant_knowledge_base_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_one_primary_grant_per_project
    ON project_grant_links(project_id) WHERE is_primary = 1;

CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    grant_knowledge_base_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    proposal_project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    parent_document_id TEXT REFERENCES documents(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    document_type TEXT NOT NULL,
    source_kind TEXT NOT NULL CHECK (source_kind IN ('file', 'pasted_text', 'web_page')),
    source_url TEXT,
    category TEXT,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (
      (grant_knowledge_base_id IS NOT NULL AND proposal_project_id IS NULL) OR
      (grant_knowledge_base_id IS NULL AND proposal_project_id IS NOT NULL)
    )
);

CREATE INDEX IF NOT EXISTS idx_documents_grant ON documents(grant_knowledge_base_id);
CREATE INDEX IF NOT EXISTS idx_documents_project ON documents(proposal_project_id);

CREATE TABLE IF NOT EXISTS document_versions (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    version_number INTEGER NOT NULL CHECK (version_number > 0),
    managed_file_name TEXT NOT NULL,
    original_file_name TEXT,
    media_type TEXT,
    byte_size INTEGER NOT NULL DEFAULT 0 CHECK (byte_size >= 0),
    sha256 TEXT NOT NULL,
    page_count INTEGER,
    chunk_count INTEGER NOT NULL DEFAULT 0 CHECK (chunk_count >= 0),
    extraction_status TEXT NOT NULL DEFAULT 'pending' CHECK (extraction_status IN ('pending', 'processing', 'ready', 'error')),
    indexing_status TEXT NOT NULL DEFAULT 'not_indexed' CHECK (indexing_status IN ('not_indexed', 'indexing', 'indexed', 'error')),
    error_code TEXT,
    error_message TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (document_id, version_number),
    UNIQUE (document_id, sha256)
);

CREATE INDEX IF NOT EXISTS idx_document_versions_hash ON document_versions(sha256);
CREATE INDEX IF NOT EXISTS idx_document_versions_status ON document_versions(indexing_status);

CREATE TABLE IF NOT EXISTS document_sections (
    id TEXT PRIMARY KEY,
    document_version_id TEXT NOT NULL REFERENCES document_versions(id) ON DELETE CASCADE,
    parent_section_id TEXT REFERENCES document_sections(id) ON DELETE CASCADE,
    heading TEXT,
    ordinal INTEGER NOT NULL,
    page_start INTEGER,
    page_end INTEGER,
    extracted_text TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_sections_version ON document_sections(document_version_id, ordinal);

CREATE TABLE IF NOT EXISTS document_chunks (
    id TEXT PRIMARY KEY,
    document_version_id TEXT NOT NULL REFERENCES document_versions(id) ON DELETE CASCADE,
    section_id TEXT REFERENCES document_sections(id) ON DELETE SET NULL,
    ordinal INTEGER NOT NULL,
    page_start INTEGER,
    page_end INTEGER,
    heading TEXT,
    content TEXT NOT NULL,
    content_sha256 TEXT NOT NULL,
    token_count INTEGER,
    vector_partition TEXT NOT NULL,
    embedding_model TEXT NOT NULL,
    indexed_at TEXT,
    UNIQUE (document_version_id, ordinal)
);

CREATE INDEX IF NOT EXISTS idx_chunks_version ON document_chunks(document_version_id);
CREATE INDEX IF NOT EXISTS idx_chunks_partition ON document_chunks(vector_partition);

CREATE TABLE IF NOT EXISTS ingestion_jobs (
    id TEXT PRIMARY KEY,
    grant_knowledge_base_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    proposal_project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('incremental', 'rebuild', 'single_document')),
    status TEXT NOT NULL DEFAULT 'queued' CHECK (status IN ('queued', 'running', 'completed', 'failed', 'cancelled')),
    total_items INTEGER NOT NULL DEFAULT 0,
    processed_items INTEGER NOT NULL DEFAULT 0,
    failed_items INTEGER NOT NULL DEFAULT 0,
    started_at TEXT,
    finished_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    error_summary TEXT,
    CHECK (
      (grant_knowledge_base_id IS NOT NULL AND proposal_project_id IS NULL) OR
      (grant_knowledge_base_id IS NULL AND proposal_project_id IS NOT NULL)
    )
);

CREATE TABLE IF NOT EXISTS conversations (
    id TEXT PRIMARY KEY,
    grant_knowledge_base_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    proposal_project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (
      (grant_knowledge_base_id IS NOT NULL AND proposal_project_id IS NULL) OR
      (grant_knowledge_base_id IS NULL AND proposal_project_id IS NOT NULL)
    )
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('system', 'user', 'assistant')),
    content TEXT NOT NULL,
    model TEXT,
    requires_human_review INTEGER NOT NULL DEFAULT 0 CHECK (requires_human_review IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_messages_conversation ON messages(conversation_id, created_at);

CREATE TABLE IF NOT EXISTS retrieval_runs (
    id TEXT PRIMARY KEY,
    message_id TEXT NOT NULL UNIQUE REFERENCES messages(id) ON DELETE CASCADE,
    query_text TEXT NOT NULL,
    scope_json TEXT NOT NULL,
    embedding_model TEXT NOT NULL,
    chat_model TEXT NOT NULL,
    top_k INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS retrieval_hits (
    id TEXT PRIMARY KEY,
    retrieval_run_id TEXT NOT NULL REFERENCES retrieval_runs(id) ON DELETE CASCADE,
    chunk_id TEXT NOT NULL REFERENCES document_chunks(id) ON DELETE RESTRICT,
    rank INTEGER NOT NULL,
    vector_score REAL,
    rerank_score REAL,
    UNIQUE (retrieval_run_id, rank),
    UNIQUE (retrieval_run_id, chunk_id)
);

CREATE TABLE IF NOT EXISTS citations (
    id TEXT PRIMARY KEY,
    message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    retrieval_hit_id TEXT NOT NULL REFERENCES retrieval_hits(id) ON DELETE RESTRICT,
    marker TEXT NOT NULL,
    answer_char_start INTEGER,
    answer_char_end INTEGER,
    cited_text TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (message_id, marker)
);

CREATE TABLE IF NOT EXISTS saved_outputs (
    id TEXT PRIMARY KEY,
    proposal_project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    grant_knowledge_base_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    source_message_id TEXT REFERENCES messages(id) ON DELETE SET NULL,
    output_type TEXT NOT NULL,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (proposal_project_id IS NOT NULL OR grant_knowledge_base_id IS NOT NULL)
);

CREATE TABLE IF NOT EXISTS prompt_templates (
    id TEXT PRIMARY KEY,
    parent_id TEXT REFERENCES prompt_templates(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    prompt_text TEXT NOT NULL,
    action_type TEXT,
    is_system INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS deadlines (
    id TEXT PRIMARY KEY,
    proposal_project_id TEXT REFERENCES proposal_projects(id) ON DELETE CASCADE,
    grant_knowledge_base_id TEXT REFERENCES grant_knowledge_bases(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    due_at TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'completed', 'cancelled')),
    notes TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (proposal_project_id IS NOT NULL OR grant_knowledge_base_id IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_deadlines_due ON deadlines(due_at, status);

CREATE TABLE IF NOT EXISTS audit_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_type TEXT NOT NULL,
    entity_type TEXT,
    entity_id TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

