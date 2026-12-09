use crate::database::Database;
use crate::error::CommandError;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantInput {
    pub name: String,
    pub description: Option<String>,
    pub funder: Option<String>,
    pub programme: Option<String>,
    pub call_identifier: Option<String>,
    pub deadline: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantSummary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub funder: Option<String>,
    pub programme: Option<String>,
    pub call_identifier: Option<String>,
    pub deadline: Option<String>,
    pub status: String,
    pub document_count: i64,
    pub processed_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub applicant_name: String,
    pub title: String,
    pub acronym: Option<String>,
    pub funding_scheme: Option<String>,
    pub grant_call: Option<String>,
    pub deadline: Option<String>,
    pub internal_deadline: Option<String>,
    pub reviewer: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub applicant_name: String,
    pub title: String,
    pub acronym: Option<String>,
    pub funding_scheme: Option<String>,
    pub grant_call: Option<String>,
    pub deadline: Option<String>,
    pub internal_deadline: Option<String>,
    pub reviewer: Option<String>,
    pub notes: Option<String>,
    pub status: String,
    pub document_count: i64,
    pub selected_grant_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentUpload {
    pub owner_type: String,
    pub owner_id: String,
    pub category: String,
    pub name: String,
    pub media_type: Option<String>,
    pub bytes: Vec<u8>,
    #[serde(default)]
    pub prepared_text: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastedTextInput {
    pub owner_type: String,
    pub owner_id: String,
    pub category: String,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSummary {
    pub id: String,
    pub title: String,
    pub document_type: String,
    pub source_kind: String,
    pub category: Option<String>,
    pub is_active: bool,
    pub version_number: i64,
    pub original_file_name: Option<String>,
    pub byte_size: i64,
    pub extraction_status: String,
    pub indexing_status: String,
    pub chunk_count: i64,
    pub error_message: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceStats {
    pub grant_count: i64,
    pub project_count: i64,
    pub document_count: i64,
    pub upcoming_deadline_count: i64,
}

pub fn stats(database: &Database) -> Result<WorkspaceStats, CommandError> {
    let connection = lock(database)?;
    Ok(WorkspaceStats {
        grant_count: connection.query_row(
            "SELECT COUNT(*) FROM grant_knowledge_bases WHERE archived_at IS NULL",
            [],
            |row| row.get(0),
        )?,
        project_count: connection.query_row(
            "SELECT COUNT(*) FROM proposal_projects WHERE archived_at IS NULL",
            [],
            |row| row.get(0),
        )?,
        document_count: connection.query_row("SELECT COUNT(*) FROM documents", [], |row| row.get(0))?,
        upcoming_deadline_count: connection.query_row(
            "SELECT COUNT(*) FROM proposal_projects WHERE archived_at IS NULL AND deadline IS NOT NULL AND deadline != '' AND date(deadline) >= date('now')",
            [],
            |row| row.get(0),
        )?,
    })
}

pub fn list_grants(database: &Database) -> Result<Vec<GrantSummary>, CommandError> {
    let connection = lock(database)?;
    let mut statement = connection.prepare(
        "SELECT g.id, g.name, g.description, g.funder, g.programme, g.call_identifier,
         g.deadline, g.status, COUNT(d.id),
         COALESCE(SUM(CASE WHEN v.extraction_status = 'ready' THEN 1 ELSE 0 END), 0), g.updated_at
         FROM grant_knowledge_bases g
         LEFT JOIN documents d ON d.grant_knowledge_base_id = g.id
         LEFT JOIN document_versions v ON v.id = (SELECT id FROM document_versions WHERE document_id = d.id ORDER BY version_number DESC LIMIT 1)
         WHERE g.archived_at IS NULL GROUP BY g.id ORDER BY g.updated_at DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(GrantSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            funder: row.get(3)?,
            programme: row.get(4)?,
            call_identifier: row.get(5)?,
            deadline: row.get(6)?,
            status: row.get(7)?,
            document_count: row.get(8)?,
            processed_count: row.get(9)?,
            updated_at: row.get(10)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn create_grant(
    database: &Database,
    root: &Path,
    input: GrantInput,
) -> Result<GrantSummary, CommandError> {
    let name = required(&input.name, "Enter a name for the grant library.")?;
    let id = new_id("grant");
    fs::create_dir_all(root.join("grants").join(&id).join("documents"))
        .map_err(|_| storage_error())?;
    let connection = lock(database)?;
    connection.execute(
        "INSERT INTO grant_knowledge_bases (id,name,description,funder,programme,call_identifier,deadline,status) VALUES (?1,?2,?3,?4,?5,?6,?7,'draft')",
        params![id, name, clean(input.description), clean(input.funder), clean(input.programme), clean(input.call_identifier), clean(input.deadline)],
    )?;
    drop(connection);
    list_grants(database)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| {
            CommandError::new(
                "database_error",
                "The grant library was created but could not be reopened.",
            )
        })
}

pub fn delete_grant(database: &Database, root: &Path, id: &str) -> Result<(), CommandError> {
    validate_managed_owner(database, "grant", id)?;
    let connection = lock(database)?;
    connection.execute("DELETE FROM grant_knowledge_bases WHERE id=?1", params![id])?;
    drop(connection);
    remove_managed_dir(root.join("grants").join(id), root)?;
    Ok(())
}

pub fn list_projects(database: &Database) -> Result<Vec<ProjectSummary>, CommandError> {
    let connection = lock(database)?;
    let mut statement = connection.prepare(
        "SELECT p.id,p.applicant_name,p.title,p.acronym,p.funding_scheme,p.grant_call,p.deadline,p.internal_deadline,p.reviewer,p.notes,p.status,
         (SELECT COUNT(*) FROM documents d WHERE d.proposal_project_id=p.id),
         (SELECT COUNT(*) FROM project_grant_links l WHERE l.project_id=p.id),p.updated_at
         FROM proposal_projects p WHERE p.archived_at IS NULL ORDER BY p.updated_at DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ProjectSummary {
            id: row.get(0)?,
            applicant_name: row.get(1)?,
            title: row.get(2)?,
            acronym: row.get(3)?,
            funding_scheme: row.get(4)?,
            grant_call: row.get(5)?,
            deadline: row.get(6)?,
            internal_deadline: row.get(7)?,
            reviewer: row.get(8)?,
            notes: row.get(9)?,
            status: row.get(10)?,
            document_count: row.get(11)?,
            selected_grant_count: row.get(12)?,
            updated_at: row.get(13)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn create_project(
    database: &Database,
    root: &Path,
    input: ProjectInput,
) -> Result<ProjectSummary, CommandError> {
    let applicant = required(
        &input.applicant_name,
        "Enter the applicant or project name.",
    )?;
    let title = required(&input.title, "Enter the proposal title.")?;
    let id = new_id("project");
    for folder in ["documents", "reviews", "analyses", "exports"] {
        fs::create_dir_all(root.join("projects").join(&id).join(folder))
            .map_err(|_| storage_error())?;
    }
    let connection = lock(database)?;
    connection.execute(
        "INSERT INTO proposal_projects (id,applicant_name,title,acronym,status,deadline,funding_scheme,grant_call,internal_deadline,reviewer,notes)
         VALUES (?1,?2,?3,?4,'active',?5,?6,?7,?8,?9,?10)",
        params![id, applicant, title, clean(input.acronym), clean(input.deadline), clean(input.funding_scheme), clean(input.grant_call), clean(input.internal_deadline), clean(input.reviewer), clean(input.notes)],
    )?;
    drop(connection);
    list_projects(database)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| {
            CommandError::new(
                "database_error",
                "The proposal project was created but could not be reopened.",
            )
        })
}

pub fn delete_project(database: &Database, root: &Path, id: &str) -> Result<(), CommandError> {
    validate_managed_owner(database, "project", id)?;
    let connection = lock(database)?;
    connection.execute("DELETE FROM proposal_projects WHERE id=?1", params![id])?;
    drop(connection);
    remove_managed_dir(root.join("projects").join(id), root)?;
    Ok(())
}

pub fn selected_grants(database: &Database, project_id: &str) -> Result<Vec<String>, CommandError> {
    let connection = lock(database)?;
    let mut statement = connection.prepare("SELECT grant_knowledge_base_id FROM project_grant_links WHERE project_id=?1 ORDER BY added_at")?;
    let rows = statement.query_map(params![project_id], |row| row.get(0))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn set_selected_grants(
    database: &Database,
    project_id: &str,
    grant_ids: Vec<String>,
) -> Result<(), CommandError> {
    let mut connection = lock(database)?;
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM project_grant_links WHERE project_id=?1",
        params![project_id],
    )?;
    for (index, grant_id) in grant_ids.iter().enumerate() {
        transaction.execute(
            "INSERT INTO project_grant_links (project_id,grant_knowledge_base_id,is_primary) VALUES (?1,?2,?3)",
            params![project_id, grant_id, if index == 0 { 1 } else { 0 }],
        )?;
    }
    transaction.execute(
        "UPDATE proposal_projects SET updated_at=CURRENT_TIMESTAMP WHERE id=?1",
        params![project_id],
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn list_documents(
    database: &Database,
    owner_type: &str,
    owner_id: &str,
) -> Result<Vec<DocumentSummary>, CommandError> {
    let owner_column = owner_column(owner_type)?;
    let connection = lock(database)?;
    let sql = format!(
        "SELECT d.id,d.title,d.document_type,d.source_kind,d.category,d.is_active,
         v.version_number,v.original_file_name,v.byte_size,v.extraction_status,v.indexing_status,v.chunk_count,v.error_message,v.created_at
         FROM documents d JOIN document_versions v ON v.id=(SELECT id FROM document_versions WHERE document_id=d.id ORDER BY version_number DESC LIMIT 1)
         WHERE d.{owner_column}=?1 ORDER BY d.updated_at DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![owner_id], |row| {
        Ok(DocumentSummary {
            id: row.get(0)?,
            title: row.get(1)?,
            document_type: row.get(2)?,
            source_kind: row.get(3)?,
            category: row.get(4)?,
            is_active: row.get::<_, i64>(5)? == 1,
            version_number: row.get(6)?,
            original_file_name: row.get(7)?,
            byte_size: row.get(8)?,
            extraction_status: row.get(9)?,
            indexing_status: row.get(10)?,
            chunk_count: row.get(11)?,
            error_message: row.get(12)?,
            created_at: row.get(13)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn import_document(
    database: &Database,
    root: &Path,
    upload: DocumentUpload,
) -> Result<DocumentSummary, CommandError> {
    validate_owner(database, &upload.owner_type, &upload.owner_id)?;
    if upload.bytes.is_empty() {
        return Err(CommandError::new(
            "empty_file",
            "The selected file is empty.",
        ));
    }
    if upload.bytes.len() > 30 * 1024 * 1024 {
        return Err(CommandError::new(
            "file_too_large",
            "Import files up to 30 MB at a time.",
        ));
    }
    let name = required(&upload.name, "Choose a file with a valid name.")?;
    let owner_column = owner_column(&upload.owner_type)?;
    let owner_folder = if upload.owner_type == "grant" {
        "grants"
    } else {
        "projects"
    };
    let document_type = extension(name);
    let sha = hex_sha(&upload.bytes);
    let mut connection = lock(database)?;
    let existing: Option<String> = connection
        .query_row(
            &format!("SELECT id FROM documents WHERE {owner_column}=?1 AND title=?2 LIMIT 1"),
            params![upload.owner_id, name],
            |row| row.get(0),
        )
        .optional()?;
    let document_id = existing.unwrap_or_else(|| new_id("doc"));
    let next_version: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version_number),0)+1 FROM document_versions WHERE document_id=?1",
        params![document_id],
        |row| row.get(0),
    )?;
    let duplicate: Option<i64> = connection
        .query_row(
            "SELECT version_number FROM document_versions WHERE document_id=?1 AND sha256=?2",
            params![document_id, sha],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(version) = duplicate {
        return Err(CommandError::new(
            "duplicate_document",
            format!("This exact file is already saved as version {version}."),
        ));
    }
    let version_id = new_id("version");
    let relative = PathBuf::from(owner_folder)
        .join(&upload.owner_id)
        .join("documents")
        .join(&document_id)
        .join(format!("v{next_version}-{}", safe_file_name(name)));
    let destination = root.join(&relative);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|_| storage_error())?;
    }
    fs::write(&destination, &upload.bytes).map_err(|_| storage_error())?;
    let text = upload
        .prepared_text
        .filter(|s| !s.trim().is_empty() && s.len() <= 8_000_000)
        .or_else(|| extract_text(name, &upload.bytes));
    let (extraction_status, indexing_status, message) = if text.is_some() {
        ("ready", "indexed", None)
    } else {
        ("pending", "not_indexed", Some("Stored locally. Text extraction for this file type is not available in this build."))
    };
    let transaction = connection.transaction()?;
    if next_version == 1 {
        let (grant_id, project_id) = if upload.owner_type == "grant" {
            (Some(upload.owner_id.as_str()), None)
        } else {
            (None, Some(upload.owner_id.as_str()))
        };
        transaction.execute(
            "INSERT INTO documents (id,grant_knowledge_base_id,proposal_project_id,title,document_type,source_kind,category) VALUES (?1,?2,?3,?4,?5,'file',?6)",
            params![document_id, grant_id, project_id, name, document_type, upload.category],
        )?;
    } else {
        transaction.execute(
            "UPDATE documents SET updated_at=CURRENT_TIMESTAMP,category=?2 WHERE id=?1",
            params![document_id, upload.category],
        )?;
    }
    transaction.execute(
        "INSERT INTO document_versions (id,document_id,version_number,managed_file_name,original_file_name,media_type,byte_size,sha256,extraction_status,indexing_status,error_message)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![version_id, document_id, next_version, relative.to_string_lossy(), name, upload.media_type, upload.bytes.len() as i64, sha, extraction_status, indexing_status, message],
    )?;
    if let Some(text) = text {
        store_chunks(
            &transaction,
            &version_id,
            &upload.owner_type,
            &upload.owner_id,
            &text,
        )?;
    }
    transaction.commit()?;
    drop(connection);
    list_documents(database, &upload.owner_type, &upload.owner_id)?
        .into_iter()
        .find(|item| item.id == document_id)
        .ok_or_else(|| {
            CommandError::new(
                "database_error",
                "The document was saved but could not be reopened.",
            )
        })
}

pub fn add_pasted_text(
    database: &Database,
    root: &Path,
    input: PastedTextInput,
) -> Result<DocumentSummary, CommandError> {
    let title = required(&input.title, "Enter a title for the pasted text.")?;
    if input.content.trim().is_empty() {
        return Err(CommandError::new(
            "empty_text",
            "Paste some text before saving.",
        ));
    }
    import_document(
        database,
        root,
        DocumentUpload {
            owner_type: input.owner_type,
            owner_id: input.owner_id,
            category: input.category,
            name: format!("{title}.txt"),
            media_type: Some("text/plain".into()),
            bytes: input.content.into_bytes(),
            prepared_text: None,
        },
    )
}

pub fn delete_document(database: &Database, root: &Path, id: &str) -> Result<(), CommandError> {
    let connection = lock(database)?;
    let paths = {
        let mut statement = connection
            .prepare("SELECT managed_file_name FROM document_versions WHERE document_id=?1")?;
        let rows = statement.query_map(params![id], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    connection.execute("DELETE FROM documents WHERE id=?1", params![id])?;
    drop(connection);
    for relative in paths {
        let path = root.join(relative);
        if path.starts_with(root) {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

pub fn toggle_document(database: &Database, id: &str, active: bool) -> Result<(), CommandError> {
    let connection = lock(database)?;
    connection.execute(
        "UPDATE documents SET is_active=?2,updated_at=CURRENT_TIMESTAMP WHERE id=?1",
        params![id, active as i32],
    )?;
    Ok(())
}

pub fn open_document(database: &Database, root: &Path, id: &str) -> Result<(), CommandError> {
    let connection = lock(database)?;
    let relative: String = connection.query_row(
        "SELECT managed_file_name FROM document_versions WHERE document_id=?1 ORDER BY version_number DESC LIMIT 1",
        params![id], |row| row.get(0),
    )?;
    let path = root.join(relative);
    if !path.starts_with(root) || !path.exists() {
        return Err(CommandError::new(
            "file_missing",
            "The local file could not be found.",
        ));
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|_| CommandError::new("open_failed", "The document could not be opened."))?;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    Err(CommandError::new(
        "open_failed",
        "Open document is currently supported on macOS.",
    ))
}

pub(crate) fn store_chunks(
    transaction: &rusqlite::Transaction<'_>,
    version_id: &str,
    owner_type: &str,
    owner_id: &str,
    text: &str,
) -> Result<(), CommandError> {
    let section_id = new_id("section");
    transaction.execute(
        "INSERT INTO document_sections (id,document_version_id,ordinal,extracted_text) VALUES (?1,?2,0,?3)",
        params![section_id, version_id, text],
    )?;
    let chunks = chunk_text(text, 1800, 200);
    let partition = format!("{owner_type}:{owner_id}");
    for (ordinal, chunk) in chunks.iter().enumerate() {
        transaction.execute(
            "INSERT INTO document_chunks (id,document_version_id,section_id,ordinal,content,content_sha256,token_count,vector_partition,embedding_model,indexed_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'local-text-index',CURRENT_TIMESTAMP)",
            params![new_id("chunk"), version_id, section_id, ordinal as i64, chunk, hex_sha(chunk.as_bytes()), (chunk.chars().count() / 4) as i64, partition],
        )?;
    }
    transaction.execute(
        "UPDATE document_versions SET chunk_count=?2 WHERE id=?1",
        params![version_id, chunks.len() as i64],
    )?;
    Ok(())
}

fn extract_text(name: &str, bytes: &[u8]) -> Option<String> {
    let ext = extension(name);
    if !matches!(
        ext.as_str(),
        "txt" | "md" | "markdown" | "csv" | "tsv" | "html" | "htm" | "json" | "xml"
    ) {
        return None;
    }
    let raw = String::from_utf8_lossy(bytes).replace('\0', "");
    let cleaned = if matches!(ext.as_str(), "html" | "htm" | "xml") {
        strip_markup(&raw)
    } else {
        raw
    };
    let cleaned = cleaned
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    (!cleaned.trim().is_empty()).then_some(cleaned)
}

fn strip_markup(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut inside = false;
    for ch in value.chars() {
        match ch {
            '<' => inside = true,
            '>' => {
                inside = false;
                output.push(' ');
            }
            _ if !inside => output.push(ch),
            _ => {}
        }
    }
    output
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn chunk_text(value: &str, size: usize, overlap: usize) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + size).min(chars.len());
        result.push(
            chars[start..end]
                .iter()
                .collect::<String>()
                .trim()
                .to_string(),
        );
        if end == chars.len() {
            break;
        }
        start = end.saturating_sub(overlap);
    }
    result.into_iter().filter(|item| !item.is_empty()).collect()
}

pub(crate) fn validate_owner(
    database: &Database,
    owner_type: &str,
    owner_id: &str,
) -> Result<(), CommandError> {
    let table = if owner_type == "grant" {
        "grant_knowledge_bases"
    } else if owner_type == "project" {
        "proposal_projects"
    } else {
        return Err(CommandError::new(
            "invalid_owner",
            "Choose a grant library or proposal project.",
        ));
    };
    let connection = lock(database)?;
    let exists: i64 = connection.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE id=?1"),
        params![owner_id],
        |row| row.get(0),
    )?;
    if exists == 0 {
        return Err(CommandError::new(
            "not_found",
            "The selected workspace no longer exists.",
        ));
    }
    Ok(())
}

fn owner_column(owner_type: &str) -> Result<&'static str, CommandError> {
    match owner_type {
        "grant" => Ok("grant_knowledge_base_id"),
        "project" => Ok("proposal_project_id"),
        _ => Err(CommandError::new(
            "invalid_owner",
            "Choose a valid workspace.",
        )),
    }
}

pub(crate) fn lock(
    database: &Database,
) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, CommandError> {
    crate::backup::ensure_available()?;
    database
        .0
        .lock()
        .map_err(|_| CommandError::new("database_locked", "The local database is busy."))
}

fn required<'a>(value: &'a str, message: &'static str) -> Result<&'a str, CommandError> {
    let value = value.trim();
    if value.is_empty() {
        Err(CommandError::new("required_field", message))
    } else {
        Ok(value)
    }
}

fn clean(value: Option<String>) -> Option<String> {
    value.and_then(|item| {
        let item = item.trim().to_string();
        (!item.is_empty()).then_some(item)
    })
}
fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("file")
        .to_lowercase()
}
fn safe_file_name(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}
fn hex_sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn storage_error() -> CommandError {
    CommandError::new(
        "storage_error",
        "GrantOrbit could not write to the local workspace folder.",
    )
}
pub(crate) fn new_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let count = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{nanos:x}_{count:x}")
}

fn remove_managed_dir(path: PathBuf, root: &Path) -> Result<(), CommandError> {
    if path.starts_with(root) && path.exists() {
        fs::remove_dir_all(path).map_err(|_| storage_error())?;
    }
    Ok(())
}

fn validate_managed_owner(database: &Database, kind: &str, id: &str) -> Result<(), CommandError> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(CommandError::new(
            "invalid_owner",
            "Choose an existing workspace.",
        ));
    }
    validate_owner(database, kind, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_unicode_without_panicking() {
        let chunks = chunk_text("Funding € eligibility Müller".repeat(200).as_str(), 100, 10);
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|item| !item.is_empty()));
    }

    #[test]
    fn sanitizes_managed_file_names() {
        assert_eq!(
            safe_file_name("../Call guide 2027.pdf"),
            ".._Call_guide_2027.pdf"
        );
    }

    #[test]
    fn persists_separate_grant_and_project_documents() {
        let root = std::env::temp_dir().join(new_id("grantorbit_test"));
        fs::create_dir_all(&root).unwrap();
        let database = Database::open(&root.join("test.db")).unwrap();
        let grant = create_grant(
            &database,
            &root,
            GrantInput {
                name: "MSCA PF 2027".into(),
                description: None,
                funder: Some("European Commission".into()),
                programme: Some("Horizon Europe".into()),
                call_identifier: None,
                deadline: None,
            },
        )
        .unwrap();
        let project = create_project(
            &database,
            &root,
            ProjectInput {
                applicant_name: "Dr Example".into(),
                title: "Local-first research".into(),
                acronym: None,
                funding_scheme: None,
                grant_call: None,
                deadline: None,
                internal_deadline: None,
                reviewer: None,
                notes: None,
            },
        )
        .unwrap();
        import_document(
            &database,
            &root,
            DocumentUpload {
                owner_type: "grant".into(),
                owner_id: grant.id.clone(),
                category: "Call Documents".into(),
                name: "rules.md".into(),
                media_type: Some("text/markdown".into()),
                bytes: b"# Eligibility\nApplicants must meet the mobility rule.".to_vec(),
                prepared_text: None,
            },
        )
        .unwrap();
        set_selected_grants(&database, &project.id, vec![grant.id.clone()]).unwrap();

        let grant_documents = list_documents(&database, "grant", &grant.id).unwrap();
        let project_documents = list_documents(&database, "project", &project.id).unwrap();
        assert_eq!(grant_documents.len(), 1);
        assert_eq!(grant_documents[0].extraction_status, "ready");
        assert_eq!(grant_documents[0].chunk_count, 1);
        assert!(project_documents.is_empty());
        assert_eq!(
            selected_grants(&database, &project.id).unwrap(),
            vec![grant.id]
        );

        drop(database);
        fs::remove_dir_all(root).unwrap();
    }
}
