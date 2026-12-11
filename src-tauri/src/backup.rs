//! Portable, checksummed workspace snapshots. Never copies a live SQLite/WAL file.
use crate::{database::Database, error::CommandError};
use rusqlite::{backup::Backup, Connection, DatabaseName, OpenFlags, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    ops::Deref,
    path::{Component, Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        RwLock, RwLockReadGuard,
    },
    time::Duration,
};
use tauri::{AppHandle, Manager};

static FILES: RwLock<()> = RwLock::new(());
static BUSY: AtomicBool = AtomicBool::new(false);
pub static FUNDING: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());
const MAX_FILES: usize = 100_000;
const MAX_MANIFEST: u64 = 32 * 1024 * 1024;

fn err(message: impl std::fmt::Display) -> CommandError {
    CommandError::new("backup_error", message.to_string())
}
pub fn ensure_available() -> Result<(), CommandError> {
    if BUSY.load(Ordering::Acquire) {
        Err(err("Backup or restore is running. Please wait."))
    } else {
        Ok(())
    }
}
pub fn file_guard() -> Result<RwLockReadGuard<'static, ()>, CommandError> {
    FILES
        .try_read()
        .map_err(|_| err("Backup or restore is running. Please wait."))
}
pub struct WorkspaceRoot {
    pub path: PathBuf,
    pub guard: RwLockReadGuard<'static, ()>,
}
impl Deref for WorkspaceRoot {
    type Target = Path;
    fn deref(&self) -> &Path {
        let _ = &self.guard;
        &self.path
    }
}
struct Maintenance {
    _files: std::sync::RwLockWriteGuard<'static, ()>,
    _funding: tokio::sync::RwLockWriteGuard<'static, ()>,
}
impl Maintenance {
    fn acquire() -> Result<Self, CommandError> {
        let files = FILES
            .try_write()
            .map_err(|_| err("A document operation is running. Save your work and retry."))?;
        let funding = FUNDING
            .try_write()
            .map_err(|_| err("Funding activity is running. Wait for it to finish and retry."))?;
        if crate::GENERATING.swap(true, Ordering::AcqRel) {
            return Err(err(
                "An AI request is running. Wait for it to finish and retry.",
            ));
        }
        BUSY.store(true, Ordering::Release);
        Ok(Self {
            _files: files,
            _funding: funding,
        })
    }
}
impl Drop for Maintenance {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::Release);
        crate::GENERATING.store(false, Ordering::Release);
    }
}

/// Also excludes a scheduler in another GrantOrbit process using the shared SQLite lease.
struct FundingLease {
    connection: Connection,
    value: String,
}
impl FundingLease {
    fn acquire(path: &Path) -> Result<Self, CommandError> {
        let mut connection = grantorbit_funding::open(path).map_err(err)?;
        let tx = connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let current: Option<String> = tx
            .query_row(
                "SELECT value FROM preferences WHERE key='sync_lease'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let now = chrono::Utc::now().timestamp();
        if current.and_then(|v| v.parse::<i64>().ok()).unwrap_or(0) > now {
            return Err(err(
                "A funding sync is running in GrantOrbit. Wait for it to finish and retry.",
            ));
        }
        let value = (now + 7200).to_string();
        tx.execute(
            "INSERT OR REPLACE INTO preferences(key,value) VALUES('sync_lease',?1)",
            [&value],
        )?;
        tx.commit()?;
        Ok(Self { connection, value })
    }
}
impl Drop for FundingLease {
    fn drop(&mut self) {
        let _ = self.connection.execute(
            "DELETE FROM preferences WHERE key='sync_lease' AND value=?1",
            [&self.value],
        );
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry {
    path: String,
    bytes: u64,
    sha256: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Counts {
    pub projects: u64,
    pub grants: u64,
    pub documents: u64,
    pub versions: u64,
    pub analyses: u64,
    pub funding_calls: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    format_version: u32,
    app_version: String,
    schema_version: u32,
    created_at: String,
    destination_kind: String,
    counts: Counts,
    files: Vec<Entry>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub path: String,
    pub created_at: String,
    pub app_version: String,
    pub counts: Counts,
    pub file_count: usize,
    pub total_bytes: u64,
    pub token: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub recovery_backup_path: String,
    pub workspace_path: String,
}

fn safe_relative(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('\\')
        && value
            .split('/')
            .all(|c| !c.is_empty() && c != "." && c != "..")
        && Path::new(value)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}
fn allowed(value: &str) -> bool {
    safe_relative(value)
        && (matches!(value, "grantorbit.db" | "funding.db")
            || value.starts_with("vectors/")
            || [
                "workspace/grants/",
                "workspace/projects/",
                "workspace/exports/",
            ]
            .iter()
            .any(|p| value.starts_with(p)))
}
fn digest(path: &Path) -> Result<(u64, String), CommandError> {
    let mut file = fs::File::open(path).map_err(err)?;
    let mut hash = Sha256::new();
    let mut size = 0;
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer).map_err(err)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        size += n as u64;
    }
    Ok((size, format!("{:x}", hash.finalize())))
}
fn tree(root: &Path, relative: &Path, paths: &mut Vec<String>) -> Result<(), CommandError> {
    if relative.components().count() > 64 {
        return Err(err("Backup folder nesting exceeds 64 levels."));
    }
    let path = root.join(relative);
    let metadata = fs::symlink_metadata(&path).map_err(err)?;
    if metadata.file_type().is_symlink() {
        return Err(err(
            "Symbolic links are not supported in a backup. Use ordinary local files.",
        ));
    }
    if metadata.is_file() {
        let value = relative
            .to_str()
            .ok_or_else(|| err("A backup filename is not valid Unicode."))?
            .to_owned();
        if !allowed(&value) {
            return Err(err(format!("Unexpected backup file: {value}")));
        }
        paths.push(value);
        if paths.len() > MAX_FILES {
            return Err(err("The backup exceeds the 100,000-file limit."));
        }
    } else if metadata.is_dir() {
        for child in fs::read_dir(path).map_err(err)? {
            tree(root, &relative.join(child.map_err(err)?.file_name()), paths)?;
        }
    } else {
        return Err(err(
            "The backup contains a special file that cannot be copied safely.",
        ));
    }
    Ok(())
}
fn copy_file(from: &Path, to: &Path) -> Result<(), CommandError> {
    fs::create_dir_all(to.parent().ok_or_else(|| err("Invalid backup location"))?).map_err(err)?;
    // create_new avoids overwriting a file or following a pre-existing link.
    let mut target = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(err)?;
    std::io::copy(&mut fs::File::open(from).map_err(err)?, &mut target).map_err(err)?;
    target.sync_all().map_err(err)
}
fn readonly(path: &Path) -> Result<Connection, CommandError> {
    let path = path.canonicalize().map_err(err)?;
    let mut uri = url::Url::from_file_path(path).map_err(|_| err("Invalid database path"))?;
    uri.set_query(Some("mode=ro&immutable=1"));
    let c = Connection::open_with_flags(
        uri.as_str(),
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI,
    )?;
    c.pragma_update(None, "trusted_schema", "OFF")?;
    Ok(c)
}
fn integrity(c: &Connection) -> Result<(), CommandError> {
    let value: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if value != "ok" || c.prepare("PRAGMA foreign_key_check")?.exists([])? {
        return Err(err("A backup database failed its integrity check."));
    }
    Ok(())
}
fn schema(c: &Connection) -> Result<Vec<(String, String, String)>, CommandError> {
    let mut q=c.prepare("SELECT type,name,sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY type,name")?;
    let rows = q
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
fn counts(private: &Connection, funding: &Connection) -> Result<Counts, CommandError> {
    let count = |c: &Connection, table: &str| {
        c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| {
            r.get::<_, u64>(0)
        })
        .map_err(CommandError::from)
    };
    Ok(Counts {
        projects: count(private, "proposal_projects")?,
        grants: count(private, "grant_knowledge_bases")?,
        documents: count(private, "documents")?,
        versions: count(private, "document_versions")?,
        analyses: count(private, "advisor_analyses")?,
        funding_calls: count(funding, "opportunities")?,
    })
}
fn inspect(path: &Path) -> Result<(Preview, Manifest), CommandError> {
    if fs::symlink_metadata(path)
        .map_err(err)?
        .file_type()
        .is_symlink()
    {
        return Err(err("Choose the actual backup folder, not a symbolic link."));
    }
    let manifest_path = path.join("manifest.json");
    let metadata = fs::symlink_metadata(&manifest_path).map_err(|_| err("No completed GrantOrbit backup was found. Choose the .grantorbitbackup folder and wait for cloud downloads to finish."))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_MANIFEST {
        return Err(err("Invalid or oversized backup manifest."));
    }
    let bytes = fs::read(manifest_path).map_err(err)?;
    let manifest: Manifest =
        serde_json::from_slice(&bytes).map_err(|_| err("The backup manifest is invalid."))?;
    if manifest.format_version != 1
        || manifest.schema_version != 5
        || manifest.files.len() > MAX_FILES
    {
        return Err(err(
            "This backup format or database version is not supported by this app.",
        ));
    }
    let mut actual = Vec::new();
    for item in fs::read_dir(path).map_err(err)? {
        let item = item.map_err(err)?;
        if item.file_name() != "manifest.json" {
            tree(path, Path::new(&item.file_name()), &mut actual)?;
        }
    }
    let mut entries = BTreeMap::new();
    let mut total_bytes = 0u64;
    for entry in &manifest.files {
        if !allowed(&entry.path) || entries.insert(entry.path.clone(), entry).is_some() {
            return Err(err("Unsafe or duplicate path in backup."));
        }
        let (size, sha) = digest(&path.join(&entry.path))?;
        if size != entry.bytes || sha != entry.sha256 {
            return Err(err(format!(
                "Backup file is missing, incomplete or changed: {}",
                entry.path
            )));
        }
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or_else(|| err("Backup size overflow"))?;
    }
    actual.sort();
    if actual != entries.keys().cloned().collect::<Vec<_>>() {
        return Err(err("The backup contains missing or unexpected files."));
    }
    let private = readonly(&path.join("grantorbit.db"))?;
    let funding = readonly(&path.join("funding.db"))?;
    let reference = Database::open(Path::new(":memory:"))?;
    let reference_private = reference
        .0
        .lock()
        .map_err(|_| err("Schema validation is busy"))?;
    let reference_funding = grantorbit_funding::open(Path::new(":memory:")).map_err(err)?;
    if schema(&private)? != schema(&reference_private)?
        || schema(&funding)? != schema(&reference_funding)?
    {
        return Err(err(
            "The backup contains an unsupported or modified database schema.",
        ));
    }
    integrity(&private)?;
    integrity(&funding)?;
    let version: u32 = private.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version != manifest.schema_version {
        return Err(err("The database schema does not match the manifest."));
    }
    for row in private
        .prepare("SELECT managed_file_name,byte_size,sha256 FROM document_versions")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
    {
        let (name, size, hash) = row?;
        if !safe_relative(&name) || !(name.starts_with("grants/") || name.starts_with("projects/"))
        {
            return Err(err("A document in this backup has an unsafe path."));
        }
        let file = entries.get(&format!("workspace/{name}")).ok_or_else(|| {
            err("A document referenced by the database is missing from the backup.")
        })?;
        if file.bytes != size || file.sha256 != hash {
            return Err(err("A saved document does not match the database record."));
        }
    }
    // Require all current app tables/columns before replacing a live database.
    private.prepare("SELECT d.content_json,a.evidence_json,p.opportunity_id FROM editor_drafts d,advisor_analyses a,project_funding_links p LIMIT 0")?;
    grantorbit_funding::catalogue(&funding).map_err(err)?;
    let actual_counts = counts(&private, &funding)?;
    if manifest.counts != actual_counts {
        return Err(err("Backup record counts do not match its databases."));
    }
    Ok((
        Preview {
            path: path.to_string_lossy().into(),
            created_at: manifest.created_at.clone(),
            app_version: manifest.app_version.clone(),
            counts: actual_counts,
            file_count: entries.len(),
            total_bytes,
            token: format!("{:x}", Sha256::digest(&bytes)),
        },
        manifest,
    ))
}
fn snapshot(
    private: &Connection,
    funding: &Connection,
    workspace: &Path,
    app_data: &Path,
    destination: &Path,
    kind: &str,
) -> Result<Preview, CommandError> {
    fs::create_dir_all(destination).map_err(err)?;
    let name = format!(
        "GrantOrbit-{}-{}.grantorbitbackup",
        chrono::Utc::now().format("%Y%m%dT%H%M%SZ"),
        crate::workspaces::new_id("backup")
    );
    let stage = destination.join(format!(".{name}.partial"));
    let final_path = destination.join(name);
    fs::create_dir(&stage).map_err(err)?;
    let result = (|| {
        private.backup(DatabaseName::Main, stage.join("grantorbit.db"), None)?;
        funding.backup(DatabaseName::Main, stage.join("funding.db"), None)?;
        // Standalone snapshots must not depend on sidecar WAL files or write into cloud folders on read.
        for name in ["grantorbit.db", "funding.db"] {
            let c = Connection::open(stage.join(name))?;
            c.pragma_update(None, "journal_mode", "DELETE")?;
            if name == "funding.db" {
                c.execute("DELETE FROM preferences WHERE key='sync_lease'", [])?;
            }
        }
        for folder in ["grants", "projects", "exports"] {
            // Validate using the destination prefix, while reading only app-managed folders.
            copy_managed(
                &workspace.join(folder),
                &stage,
                &format!("workspace/{folder}"),
            )?;
        }
        copy_managed(&app_data.join("vectors"), &stage, "vectors")?;
        let mut paths = Vec::new();
        for item in fs::read_dir(&stage).map_err(err)? {
            tree(
                &stage,
                Path::new(&item.map_err(err)?.file_name()),
                &mut paths,
            )?;
        }
        paths.sort();
        let mut files = Vec::new();
        for path in paths {
            let (bytes, sha256) = digest(&stage.join(&path))?;
            files.push(Entry {
                path,
                bytes,
                sha256,
            });
        }
        let manifest = Manifest {
            format_version: 1,
            app_version: env!("CARGO_PKG_VERSION").into(),
            schema_version: 5,
            created_at: chrono::Utc::now().to_rfc3339(),
            destination_kind: kind.into(),
            counts: counts(private, funding)?,
            files,
        };
        let bytes = serde_json::to_vec_pretty(&manifest).map_err(err)?;
        if bytes.len() as u64 > MAX_MANIFEST {
            return Err(err("The backup manifest exceeds 32 MB."));
        }
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(stage.join("manifest.json"))
            .map_err(err)?;
        file.write_all(&bytes).map_err(err)?;
        file.sync_all().map_err(err)?;
        inspect(&stage)?;
        fs::rename(&stage, &final_path).map_err(err)?;
        inspect(&final_path).map(|p| p.0)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}
fn copy_managed(from: &Path, to: &Path, prefix: &str) -> Result<(), CommandError> {
    fn walk(from: &Path, to: &Path, depth: usize, count: &mut usize) -> Result<(), CommandError> {
        if depth > 64 {
            return Err(err("Workspace folder nesting exceeds 64 levels."));
        }
        let m = fs::symlink_metadata(from).map_err(err)?;
        if m.file_type().is_symlink() {
            return Err(err(
                "Symbolic links in managed workspace folders cannot be backed up.",
            ));
        }
        if m.is_dir() {
            fs::create_dir_all(to).map_err(err)?;
            for e in fs::read_dir(from).map_err(err)? {
                let e = e.map_err(err)?;
                walk(&e.path(), &to.join(e.file_name()), depth + 1, count)?;
            }
        } else if m.is_file() {
            *count += 1;
            if *count > MAX_FILES {
                return Err(err("Too many workspace files."));
            }
            copy_file(from, to)?;
        } else {
            return Err(err("Unsupported special file in workspace."));
        }
        Ok(())
    }
    match fs::symlink_metadata(from) {
        Ok(_) => walk(from, &to.join(prefix), 0, &mut 0)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(err(e)),
    }
    Ok(())
}
fn replace(source: &Path, target: &mut Connection) -> Result<(), CommandError> {
    let source = readonly(source)?;
    Backup::new(&source, target)?.run_to_completion(128, Duration::from_millis(5), None)?;
    Ok(())
}
#[cfg(test)]
thread_local! { static FAIL_SECOND_DATABASE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn setting(c: &Connection, key: &str, value: &str) -> Result<(), CommandError> {
    c.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_at=CURRENT_TIMESTAMP",[key,value])?;
    Ok(())
}
fn restore(
    private: &mut Connection,
    funding: &mut FundingLease,
    workspace: &Path,
    app_data: &Path,
    source: &Path,
    token: &str,
) -> Result<RestoreResult, CommandError> {
    let (preview, manifest) = inspect(source)?;
    if preview.token != token {
        return Err(err(
            "The backup changed since validation. Validate it again.",
        ));
    }
    let restored = app_data
        .join("restored-workspaces")
        .join(crate::workspaces::new_id("restore"));
    fs::create_dir_all(&restored).map_err(err)?;
    let prepared = (|| {
        for entry in &manifest.files {
            copy_file(&source.join(&entry.path), &restored.join(&entry.path))?;
        }
        copy_file(
            &source.join("manifest.json"),
            &restored.join("manifest.json"),
        )?;
        let (staged, _) = inspect(&restored)?;
        if staged.token != token {
            return Err(err(
                "The backup changed while being copied. Nothing has been restored.",
            ));
        }
        Ok(())
    })();
    if let Err(e) = prepared {
        let _ = fs::remove_dir_all(&restored);
        return Err(e);
    }
    let new_workspace = restored.join("workspace");
    crate::create_workspace_folders(&new_workspace)?;
    let recovery = snapshot(
        private,
        &funding.connection,
        workspace,
        app_data,
        &app_data.join("recovery-backups"),
        "recovery",
    )?;
    let incoming = Connection::open(restored.join("grantorbit.db"))?;
    for (key, value) in [
        ("storage_path", new_workspace.to_string_lossy().as_ref()),
        ("ai_provider", "ollama"),
        ("privacy_mode", "true"),
        ("cloud_risk_accepted", "false"),
        ("local_model_confirmed", "false"),
        ("ollama_endpoint", "http://localhost:11434"),
    ] {
        setting(&incoming, key, value)?;
    }
    drop(incoming);
    let incoming = Connection::open(restored.join("funding.db"))?;
    incoming.execute(
        "INSERT OR REPLACE INTO preferences(key,value) VALUES('daily_sync','false')",
        [],
    )?;
    incoming.execute(
        "INSERT OR REPLACE INTO preferences(key,value) VALUES('sync_lease',?1)",
        [&funding.value],
    )?;
    drop(incoming);
    let old_vectors = restored.join("previous-vectors");
    let live_vectors = app_data.join("vectors");
    let had_vectors = live_vectors.exists();
    if had_vectors {
        fs::rename(&live_vectors, &old_vectors).map_err(err)?;
    }
    let applied: Result<(), CommandError> = (|| {
        if restored.join("vectors").exists() {
            fs::rename(restored.join("vectors"), &live_vectors).map_err(err)?;
        } else {
            fs::create_dir_all(&live_vectors).map_err(err)?;
        }
        replace(&restored.join("grantorbit.db"), private)?;
        #[cfg(test)]
        if FAIL_SECOND_DATABASE.replace(false) {
            return Err(err("Injected second-database failure"));
        }
        replace(&restored.join("funding.db"), &mut funding.connection)?;
        Ok(())
    })();
    if let Err(e) = applied {
        let rollback_private = replace(&Path::new(&recovery.path).join("grantorbit.db"), private);
        let rollback_funding = replace(
            &Path::new(&recovery.path).join("funding.db"),
            &mut funding.connection,
        );
        let remove = if live_vectors.exists() {
            fs::remove_dir_all(&live_vectors)
        } else {
            Ok(())
        };
        let vectors = if had_vectors {
            fs::rename(&old_vectors, &live_vectors)
        } else {
            Ok(())
        };
        return Err(err(format!(
            "Restore failed: {e}. Recovery backup: {}. Rollback: {}",
            recovery.path,
            if rollback_private.is_ok()
                && rollback_funding.is_ok()
                && remove.is_ok()
                && vectors.is_ok()
            {
                "completed; current data retained"
            } else {
                "needs attention; use the recovery backup"
            }
        )));
    }
    // These are temporary snapshots, not the live databases; all documents remain in workspace.
    for name in ["grantorbit.db", "funding.db", "manifest.json"] {
        let _ = fs::remove_file(restored.join(name));
    }
    Ok(RestoreResult {
        recovery_backup_path: recovery.path,
        workspace_path: new_workspace.to_string_lossy().into(),
    })
}

#[tauri::command]
pub async fn choose_backup_folder() -> Result<Option<String>, CommandError> {
    tauri::async_runtime::spawn_blocking(||{
        #[cfg(target_os="macos")]
        {
            let result=std::process::Command::new("/usr/bin/osascript").args(["-e","try\nPOSIX path of (choose folder with prompt \"Choose a backup destination or an existing GrantOrbit backup folder\")\non error number -128\nreturn \"\"\nend try"]).output().map_err(err)?;
            if !result.status.success(){return Err(err("The folder picker could not open. Enter an absolute folder path instead."));}
            let path=String::from_utf8(result.stdout).map_err(err)?.trim().to_owned();
            Ok(if path.is_empty(){None}else{Some(path)})
        }
        #[cfg(not(target_os="macos"))]
        {Err(err("Enter the absolute path to your folder."))}
    }).await.map_err(err)?
}
#[tauri::command]
pub async fn inspect_backup(path: String) -> Result<Preview, CommandError> {
    tauri::async_runtime::spawn_blocking(move || inspect(Path::new(path.trim())).map(|p| p.0))
        .await
        .map_err(err)?
}
#[tauri::command]
pub async fn create_backup(
    app: AppHandle,
    destination: String,
    kind: String,
) -> Result<Preview, CommandError> {
    tauri::async_runtime::spawn_blocking(move||{
        if !matches!(kind.as_str(),"local"|"cloud"|"network"){return Err(err("Choose a supported backup destination."));}
        let _maintenance=Maintenance::acquire()?;
        let database=app.state::<Database>();let app_data=crate::app_data_dir(&app)?;
        let settings=database.settings(crate::default_settings(&app)?)?;
        let workspace=PathBuf::from(settings.storage_path);
        let raw=Path::new(destination.trim());
        if !raw.is_absolute(){return Err(err("Choose an existing folder using its absolute path."));}
        let destination=raw.canonicalize().map_err(|_|err("The destination is unavailable. Connect the drive, mount the share or download the cloud folder first."))?;
        if !destination.is_dir() || destination.starts_with(app_data.canonicalize().map_err(err)?) || destination.starts_with(workspace.canonicalize().map_err(err)?){return Err(err("Choose a destination outside the active app-data and document folders."));}
        let funding=FundingLease::acquire(&app_data.join("funding.db"))?;
        let connection=database.0.lock().map_err(|_|err("Database is busy"))?;
        snapshot(&connection,&funding.connection,&workspace,&app_data,&destination,&kind)
    }).await.map_err(err)?
}
#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    path: String,
    token: String,
    confirmed: bool,
) -> Result<RestoreResult, CommandError> {
    if !confirmed {
        return Err(err(
            "Confirm that this restore will replace the active app data.",
        ));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let _maintenance = Maintenance::acquire()?;
        let database = app.state::<Database>();
        let app_data = crate::app_data_dir(&app)?;
        let settings = database.settings(crate::default_settings(&app)?)?;
        let mut funding = FundingLease::acquire(&app_data.join("funding.db"))?;
        let mut connection = database.0.lock().map_err(|_| err("Database is busy"))?;
        restore(
            &mut connection,
            &mut funding,
            Path::new(&settings.storage_path),
            &app_data,
            Path::new(path.trim()),
            &token,
        )
    })
    .await
    .map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture {
        root: PathBuf,
        app: PathBuf,
        workspace: PathBuf,
        db: Database,
        project: String,
        document: String,
    }
    impl Fixture {
        fn new() -> Self {
            let root =
                std::env::temp_dir().join(crate::workspaces::new_id("grantorbit_backup_test"));
            let app = root.join("app");
            let workspace = root.join("workspace");
            fs::create_dir_all(&app).unwrap();
            crate::create_workspace_folders(&workspace).unwrap();
            fs::create_dir(app.join("vectors")).unwrap();
            fs::write(app.join("vectors/cache.bin"), b"synthetic vector cache").unwrap();
            fs::write(app.join("not-part-of-backup.secret"), b"must stay out").unwrap();
            fs::write(workspace.join("unmanaged.txt"), b"not an app document").unwrap();
            let db = Database::open(&app.join("grantorbit.db")).unwrap();
            let project = crate::workspaces::create_project(
                &db,
                &workspace,
                crate::workspaces::ProjectInput {
                    applicant_name: "Backup QA".into(),
                    title: "Synthetic proposal".into(),
                    acronym: None,
                    funding_scheme: None,
                    grant_call: None,
                    deadline: None,
                    internal_deadline: None,
                    reviewer: None,
                    notes: Some("Retain notes".into()),
                },
            )
            .unwrap()
            .id;
            let document = crate::workspaces::import_document(
                &db,
                &workspace,
                crate::workspaces::DocumentUpload {
                    owner_type: "project".into(),
                    owner_id: project.clone(),
                    category: "Proposal".into(),
                    name: "proposal.txt".into(),
                    media_type: Some("text/plain".into()),
                    bytes: b"Synthetic proposal evidence".to_vec(),
                    prepared_text: None,
                },
            )
            .unwrap()
            .id;
            let c = db.0.lock().unwrap();
            setting(&c, "storage_path", workspace.to_str().unwrap()).unwrap();
            setting(&c, "user_name", "Backup QA").unwrap();
            setting(&c, "ai_provider", "openai").unwrap();
            setting(&c, "cloud_risk_accepted", "true").unwrap();
            setting(&c, "local_model_confirmed", "true").unwrap();
            c.execute("INSERT INTO grant_knowledge_bases(id,name) VALUES('qa-grant','Synthetic grant library')",[]).unwrap();
            c.execute("INSERT INTO project_grant_links(project_id,grant_knowledge_base_id) VALUES(?1,'qa-grant')",[&project]).unwrap();
            c.execute("INSERT INTO advisor_analyses(id,project_id,task,question,answer,model,routing_reason,evidence_json) VALUES('qa-analysis',?1,'ask','Question','Saved answer','QA','QA','[]')",[&project]).unwrap();
            c.execute("INSERT INTO editor_drafts(document_id,kind,revision,content_json) VALUES(?1,'word',3,'{}')",[&document]).unwrap();
            drop(c);
            let mut f = grantorbit_funding::open(&app.join("funding.db")).unwrap();
            grantorbit_funding::seed::ensure_bundled(&mut f).unwrap();
            grantorbit_funding::set_pref(&f, "daily_sync", "true").unwrap();
            Self {
                root,
                app,
                workspace,
                db,
                project,
                document,
            }
        }
        fn backup(&self, kind: &str) -> Preview {
            let lease = FundingLease::acquire(&self.app.join("funding.db")).unwrap();
            snapshot(
                &self.db.0.lock().unwrap(),
                &lease.connection,
                &self.workspace,
                &self.app,
                &self.root.join(kind),
                kind,
            )
            .unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    fn edit_manifest(path: &Path, change: impl FnOnce(&mut Manifest)) {
        let mut m: Manifest =
            serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap();
        change(&mut m);
        fs::write(
            path.join("manifest.json"),
            serde_json::to_vec_pretty(&m).unwrap(),
        )
        .unwrap();
    }
    fn refresh_db_hash(path: &Path, name: &str) {
        let (bytes, sha256) = digest(&path.join(name)).unwrap();
        edit_manifest(path, |m| {
            let e = m.files.iter_mut().find(|e| e.path == name).unwrap();
            e.bytes = bytes;
            e.sha256 = sha256;
        });
    }
    #[test]
    fn portable_roundtrip_retains_saved_work_and_makes_recovery_copy() {
        let original = Fixture::new();
        let backup = original.backup("local");
        let path = Path::new(&backup.path);
        assert_eq!(backup.counts.projects, 1);
        assert_eq!(backup.counts.versions, 1);
        assert!(backup.counts.funding_calls > 0);
        assert!(!path.join("not-part-of-backup.secret").exists());
        assert!(!path.join("workspace/unmanaged.txt").exists());
        assert!(!path.join("grantorbit.db-wal").exists());
        let target = Fixture::new();
        let mut lease = FundingLease::acquire(&target.app.join("funding.db")).unwrap();
        let result = restore(
            &mut target.db.0.lock().unwrap(),
            &mut lease,
            &target.workspace,
            &target.app,
            path,
            &backup.token,
        )
        .unwrap();
        assert!(
            Path::new(&result.workspace_path).starts_with(target.app.join("restored-workspaces"))
        );
        let recovery = inspect(Path::new(&result.recovery_backup_path)).unwrap().0;
        assert_eq!(recovery.counts.projects, 1);
        assert_eq!(
            crate::office::read(
                &target.db,
                Path::new(&result.workspace_path),
                &original.document
            )
            .unwrap(),
            b"Synthetic proposal evidence"
        );
        assert!(crate::office::read(&target.db, &target.workspace, &target.document).is_err());
        assert!(target
            .workspace
            .join("projects")
            .join(&target.project)
            .exists());
        let c = target.db.0.lock().unwrap();
        assert_eq!(
            c.query_row(
                "SELECT title FROM proposal_projects WHERE id=?1",
                [&original.project],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "Synthetic proposal"
        );
        assert_eq!(
            c.query_row(
                "SELECT revision FROM editor_drafts WHERE document_id=?1",
                [&original.document],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            3
        );
        assert_eq!(
            c.query_row(
                "SELECT value FROM settings WHERE key='user_name'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "Backup QA"
        );
        assert_eq!(
            c.query_row(
                "SELECT value FROM settings WHERE key='cloud_risk_accepted'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "false"
        );
        assert_eq!(c.query_row("SELECT value FROM settings WHERE key='local_model_confirmed'",[],|r|r.get::<_,String>(0)).unwrap(),"false");
        assert_eq!(
            c.query_row(
                "SELECT value FROM settings WHERE key='ai_provider'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "ollama"
        );
        assert_eq!(
            lease
                .connection
                .query_row(
                    "SELECT value FROM preferences WHERE key='daily_sync'",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            "false"
        );
        assert_eq!(
            fs::read(target.app.join("vectors/cache.bin")).unwrap(),
            b"synthetic vector cache"
        );
        drop(c);
        drop(lease);
        // A recovery backup can itself be restored, returning to the previous workspace data.
        let mut lease = FundingLease::acquire(&target.app.join("funding.db")).unwrap();
        let second = restore(
            &mut target.db.0.lock().unwrap(),
            &mut lease,
            Path::new(&result.workspace_path),
            &target.app,
            Path::new(&recovery.path),
            &recovery.token,
        )
        .unwrap();
        assert_eq!(
            crate::office::read(
                &target.db,
                Path::new(&second.workspace_path),
                &target.document
            )
            .unwrap(),
            b"Synthetic proposal evidence"
        );
    }
    #[test]
    fn all_destination_kinds_use_the_same_verified_portable_format() {
        let f = Fixture::new();
        for kind in ["local", "cloud", "network"] {
            let p = f.backup(kind);
            assert_eq!(inspect(Path::new(&p.path)).unwrap().0.counts, p.counts);
        }
        // These are temporary folders: no external provider or live NAS connection is claimed.
    }
    #[test]
    fn corruption_and_missing_files_are_rejected_without_changing_live_data() {
        let f = Fixture::new();
        let p = f.backup("local");
        let path = Path::new(&p.path);
        let (_, m) = inspect(path).unwrap();
        let e = m
            .files
            .iter()
            .find(|e| e.path.starts_with("workspace/"))
            .unwrap();
        fs::write(path.join(&e.path), b"corrupted").unwrap();
        assert!(inspect(path).is_err());
        let mut lease = FundingLease::acquire(&f.app.join("funding.db")).unwrap();
        assert!(restore(
            &mut f.db.0.lock().unwrap(),
            &mut lease,
            &f.workspace,
            &f.app,
            path,
            &p.token
        )
        .is_err());
        assert_eq!(
            crate::office::read(&f.db, &f.workspace, &f.document).unwrap(),
            b"Synthetic proposal evidence"
        );
        fs::remove_file(path.join(&e.path)).unwrap();
        assert!(inspect(path).is_err());
        assert!(!f.app.join("recovery-backups").exists());
    }
    #[test]
    fn unsafe_duplicate_unknown_and_future_manifests_are_rejected() {
        let f = Fixture::new();
        for bad in [
            "../escape",
            "/absolute",
            "workspace/../../escape",
            "workspace/projects/../escape",
            "workspace\\projects\\file",
            "unexpected.txt",
        ] {
            let p = f.backup("local");
            edit_manifest(Path::new(&p.path), |m| m.files[0].path = bad.into());
            assert!(inspect(Path::new(&p.path)).is_err(), "{bad}");
        }
        let p = f.backup("local");
        edit_manifest(Path::new(&p.path), |m| m.files.push(m.files[0].clone()));
        assert!(inspect(Path::new(&p.path)).is_err());
        let p = f.backup("local");
        edit_manifest(Path::new(&p.path), |m| m.schema_version = 99);
        assert!(inspect(Path::new(&p.path)).is_err());
        let p = f.backup("local");
        fs::write(Path::new(&p.path).join("extra.txt"), b"extra").unwrap();
        assert!(inspect(Path::new(&p.path)).is_err());
    }
    #[test]
    fn rehashed_malicious_schema_and_document_paths_are_rejected() {
        let f = Fixture::new();
        let p = f.backup("local");
        let path = Path::new(&p.path);
        Connection::open(path.join("grantorbit.db"))
            .unwrap()
            .execute("CREATE VIEW injected AS SELECT 1", [])
            .unwrap();
        refresh_db_hash(path, "grantorbit.db");
        assert!(inspect(path).is_err());
        let p = f.backup("local");
        let path = Path::new(&p.path);
        Connection::open(path.join("grantorbit.db"))
            .unwrap()
            .execute(
                "UPDATE document_versions SET managed_file_name='../outside'",
                [],
            )
            .unwrap();
        refresh_db_hash(path, "grantorbit.db");
        assert!(inspect(path).is_err());
    }
    #[test]
    fn changed_preview_token_and_active_sync_prevent_restore() {
        let f = Fixture::new();
        let p = f.backup("local");
        let mut lease = FundingLease::acquire(&f.app.join("funding.db")).unwrap();
        assert!(FundingLease::acquire(&f.app.join("funding.db")).is_err());
        assert!(restore(
            &mut f.db.0.lock().unwrap(),
            &mut lease,
            &f.workspace,
            &f.app,
            Path::new(&p.path),
            "stale-preview"
        )
        .is_err());
        assert!(!f.app.join("recovery-backups").exists());
        drop(lease);
        assert!(FundingLease::acquire(&f.app.join("funding.db")).is_ok());
    }
    #[test]
    fn unavailable_destination_does_not_replace_an_existing_file() {
        let f = Fixture::new();
        let dest = f.root.join("not-a-folder");
        fs::write(&dest, b"existing").unwrap();
        let lease = FundingLease::acquire(&f.app.join("funding.db")).unwrap();
        assert!(snapshot(
            &f.db.0.lock().unwrap(),
            &lease.connection,
            &f.workspace,
            &f.app,
            &dest,
            "network"
        )
        .is_err());
        assert_eq!(fs::read(dest).unwrap(), b"existing");
    }
    #[test]
    fn failure_after_private_database_apply_rolls_back_both_databases_and_vectors() {
        let source = Fixture::new();
        let backup = source.backup("local");
        let target = Fixture::new();
        fs::write(target.app.join("vectors/cache.bin"), b"previous cache").unwrap();
        let mut lease = FundingLease::acquire(&target.app.join("funding.db")).unwrap();
        FAIL_SECOND_DATABASE.set(true);
        let error = restore(
            &mut target.db.0.lock().unwrap(),
            &mut lease,
            &target.workspace,
            &target.app,
            Path::new(&backup.path),
            &backup.token,
        )
        .unwrap_err();
        assert!(
            error.message.contains("current data retained"),
            "{}",
            error.message
        );
        assert_eq!(
            crate::office::read(&target.db, &target.workspace, &target.document).unwrap(),
            b"Synthetic proposal evidence"
        );
        assert_eq!(
            fs::read(target.app.join("vectors/cache.bin")).unwrap(),
            b"previous cache"
        );
        assert_eq!(
            lease
                .connection
                .query_row(
                    "SELECT value FROM preferences WHERE key='daily_sync'",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            "true"
        );
        assert_eq!(
            fs::read_dir(target.app.join("recovery-backups"))
                .unwrap()
                .count(),
            1
        );
    }
    #[cfg(unix)]
    #[test]
    fn symlinks_in_sources_or_backups_are_rejected() {
        use std::os::unix::fs::symlink;
        let f = Fixture::new();
        let p = f.backup("local");
        let path = Path::new(&p.path);
        symlink(f.root.join("outside"), path.join("vectors/link")).unwrap();
        assert!(inspect(path).is_err());
        symlink(f.root.join("outside"), f.workspace.join("projects/link")).unwrap();
        let lease = FundingLease::acquire(&f.app.join("funding.db")).unwrap();
        assert!(snapshot(
            &f.db.0.lock().unwrap(),
            &lease.connection,
            &f.workspace,
            &f.app,
            &f.root.join("failed"),
            "local"
        )
        .is_err());
        assert_eq!(fs::read_dir(f.root.join("failed")).unwrap().count(), 0);
    }
}
