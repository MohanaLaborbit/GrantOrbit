use crate::{
    database::Database,
    error::CommandError,
    workspaces::{lock, new_id, store_chunks},
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorDraft {
    pub document_id: String,
    pub kind: String,
    pub revision: i64,
    pub content_json: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftInput {
    pub document_id: String,
    pub kind: String,
    pub expected_revision: i64,
    pub content_json: String,
    pub text: String,
    pub bytes: Vec<u8>,
}

pub fn get(database: &Database, id: &str) -> Result<Option<EditorDraft>, CommandError> {
    Ok(lock(database)?.query_row("SELECT document_id,kind,revision,content_json FROM editor_drafts WHERE document_id=?1 OR source_document_id=?1 ORDER BY updated_at DESC LIMIT 1",params![id],|r| Ok(EditorDraft{document_id:r.get(0)?,kind:r.get(1)?,revision:r.get(2)?,content_json:r.get(3)?})).optional()?)
}
pub fn read(database: &Database, root: &Path, id: &str) -> Result<Vec<u8>, CommandError> {
    let relative:String=lock(database)?.query_row("SELECT managed_file_name FROM document_versions WHERE document_id=?1 ORDER BY version_number DESC LIMIT 1",params![id],|r|r.get(0))?;
    let path = root
        .join(relative)
        .canonicalize()
        .map_err(|_| file_error())?;
    if !path.starts_with(root.canonicalize().map_err(|_| file_error())?) {
        return Err(file_error());
    }
    fs::read(path).map_err(|_| file_error())
}
fn file_error() -> CommandError {
    CommandError::new(
        "office_file",
        "Could not access this local document. Check that its workspace folder is available.",
    )
}

pub fn save(
    database: &Database,
    root: &Path,
    input: DraftInput,
) -> Result<EditorDraft, CommandError> {
    if !matches!(input.kind.as_str(), "word" | "sheet")
        || input.bytes.is_empty()
        || input.bytes.len() > 30 * 1024 * 1024
        || input.content_json.len() > 32_000_000
        || input.text.len() > 8_000_000
    {
        return Err(CommandError::new(
            "invalid_draft",
            "This working copy is too large or has an unsupported format.",
        ));
    }
    serde_json::from_str::<serde_json::Value>(&input.content_json).map_err(|_| {
        CommandError::new(
            "invalid_draft",
            "The editor could not save its document state.",
        )
    })?;
    let mut db = lock(database)?;
    let tx = db.transaction()?;
    let existing:Option<(String,i64)>=tx.query_row("SELECT document_id,revision FROM editor_drafts WHERE document_id=?1 OR source_document_id=?1",params![input.document_id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let current = existing.as_ref().map(|e| e.1).unwrap_or(0);
    if current != input.expected_revision {
        return Err(CommandError::new(
            "edit_conflict",
            "A newer copy has been saved. Close this editor and reopen it before editing again.",
        ));
    }
    let (grant,project,title,category):(Option<String>,Option<String>,String,Option<String>)=tx.query_row("SELECT grant_knowledge_base_id,proposal_project_id,title,category FROM documents WHERE id=?1",params![input.document_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
    let ext = if input.kind == "word" { "docx" } else { "xlsx" };
    let target = existing
        .as_ref()
        .map(|e| e.0.clone())
        .unwrap_or_else(|| new_id("doc"));
    let owner = grant.as_ref().or(project.as_ref()).ok_or_else(file_error)?;
    let owner_type = if grant.is_some() { "grant" } else { "project" };
    let relative = std::path::PathBuf::from(if grant.is_some() {
        "grants"
    } else {
        "projects"
    })
    .join(owner)
    .join("documents")
    .join(&target)
    .join(format!("edit-{}.{}", new_id("version"), ext));
    let dest = root.join(&relative);
    fs::create_dir_all(dest.parent().unwrap()).map_err(|_| file_error())?;
    fs::write(&dest, &input.bytes).map_err(|_| file_error())?;
    let file_title = if existing.is_some() {
        title.clone()
    } else {
        format!(
            "{} — working copy.{ext}",
            Path::new(&title)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
        )
    };
    if existing.is_none() {
        tx.execute("INSERT INTO documents(id,grant_knowledge_base_id,proposal_project_id,parent_document_id,title,document_type,source_kind,category) VALUES (?1,?2,?3,?4,?5,?6,'file',?7)",params![target,grant,project,input.document_id,file_title,ext,category])?;
        // Preserve the original but keep analysis focused on the edited copy.
        tx.execute(
            "UPDATE documents SET is_active=0 WHERE id=?1",
            params![input.document_id],
        )?;
    }
    let version: i64 = tx.query_row(
        "SELECT COALESCE(MAX(version_number),0)+1 FROM document_versions WHERE document_id=?1",
        params![target],
        |r| r.get(0),
    )?;
    let vid = new_id("version");
    let sha = format!("{:x}", Sha256::digest(&input.bytes));
    // No-op saves keep the existing version and revision.
    let duplicate: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM document_versions WHERE document_id=?1 AND sha256=?2)",
        params![target, sha],
        |r| r.get(0),
    )?;
    if duplicate {
        let _ = fs::remove_file(dest);
        tx.execute("UPDATE editor_drafts SET revision=?2,content_json=?3,updated_at=CURRENT_TIMESTAMP WHERE document_id=?1",params![target,current+1,input.content_json])?;
        tx.commit()?;
        return Ok(EditorDraft {
            document_id: target,
            kind: input.kind,
            revision: current + 1,
            content_json: input.content_json,
        });
    }
    tx.execute("INSERT INTO document_versions(id,document_id,version_number,managed_file_name,original_file_name,byte_size,sha256,extraction_status,indexing_status) VALUES (?1,?2,?3,?4,?5,?6,?7,'ready','indexed')",params![vid,target,version,relative.to_string_lossy(),file_title,input.bytes.len(),sha])?;
    store_chunks(&tx, &vid, owner_type, owner, &input.text)?;
    tx.execute("INSERT INTO editor_drafts(document_id,source_document_id,kind,revision,content_json) VALUES (?1,?2,?3,?4,?5) ON CONFLICT(document_id) DO UPDATE SET revision=excluded.revision,content_json=excluded.content_json,updated_at=CURRENT_TIMESTAMP",params![target,if existing.is_none(){Some(input.document_id.as_str())}else{None},input.kind,current+1,input.content_json])?;
    tx.execute(
        "UPDATE documents SET updated_at=CURRENT_TIMESTAMP WHERE id=?1",
        params![target],
    )?;
    tx.commit()?;
    Ok(EditorDraft {
        document_id: target,
        kind: input.kind,
        revision: current + 1,
        content_json: input.content_json,
    })
}

pub fn export(root: &Path, name: &str, bytes: &[u8]) -> Result<String, CommandError> {
    let ext = Path::new(name)
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("");
    if !["docx", "xlsx", "pdf"].contains(&ext) || bytes.is_empty() || bytes.len() > 60 * 1024 * 1024
    {
        return Err(CommandError::new(
            "invalid_export",
            "Choose a Word, Excel, or PDF export up to 60 MB.",
        ));
    }
    let safe: String = Path::new(name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(80)
        .collect();
    let folder = root.join("exports");
    fs::create_dir_all(&folder).map_err(|_| file_error())?;
    let path = folder.join(format!("{safe}-{}.{ext}", new_id("export")));
    fs::write(&path, bytes).map_err(|_| file_error())?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_original_versions_and_rejects_stale_edits() {
        use crate::workspaces::{self, DocumentUpload, ProjectInput};
        let root = std::env::temp_dir().join(new_id("grantorbit_editor_test"));
        fs::create_dir_all(&root).unwrap();
        let database = Database::open(&root.join("test.db")).unwrap();
        let project = workspaces::create_project(
            &database,
            &root,
            ProjectInput {
                applicant_name: "Test".into(),
                title: "Proposal".into(),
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
        let original = workspaces::import_document(
            &database,
            &root,
            DocumentUpload {
                owner_type: "project".into(),
                owner_id: project.id.clone(),
                category: "Proposal".into(),
                name: "Original.docx".into(),
                media_type: None,
                bytes: b"original source bytes".to_vec(),
                prepared_text: Some("Original evidence".into()),
            },
        )
        .unwrap();
        let make_input = |id: String, revision, bytes: &[u8]| DraftInput {
            document_id: id,
            kind: "word".into(),
            expected_revision: revision,
            content_json: "{\"document\":{\"type\":\"doc\"},\"page\":{}}".into(),
            text: "Edited evidence".into(),
            bytes: bytes.to_vec(),
        };
        let saved = save(
            &database,
            &root,
            make_input(original.id.clone(), 0, b"edited docx one"),
        )
        .unwrap();
        assert_ne!(saved.document_id, original.id);
        assert_eq!(
            read(&database, &root, &original.id).unwrap(),
            b"original source bytes"
        );
        let documents = workspaces::list_documents(&database, "project", &project.id).unwrap();
        assert!(
            !documents
                .iter()
                .find(|d| d.id == original.id)
                .unwrap()
                .is_active
        );
        assert!(save(
            &database,
            &root,
            make_input(saved.document_id.clone(), 0, b"stale bytes")
        )
        .is_err());
        let next = save(
            &database,
            &root,
            make_input(saved.document_id.clone(), 1, b"edited docx two"),
        )
        .unwrap();
        assert_eq!(next.revision, 2);
        assert_eq!(
            crate::advisor::versions(&database, &saved.document_id)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            crate::advisor::evidence(&database, "project", &project.id, "Edited").unwrap()[0]
                .content,
            "Edited evidence"
        );
        let unchanged = save(
            &database,
            &root,
            make_input(saved.document_id.clone(), 2, b"edited docx two"),
        )
        .unwrap();
        assert_eq!(unchanged.revision, 3);
        drop(database);
        let reopened = Database::open(&root.join("test.db")).unwrap();
        assert_eq!(get(&reopened, &original.id).unwrap().unwrap().revision, 3);
        assert!(export(&root, "../bad.exe", b"bad").is_err());
        let exported = export(&root, "../Review.pdf", b"%PDF-test").unwrap();
        assert!(Path::new(&exported).starts_with(root.join("exports")));
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
    }
}
