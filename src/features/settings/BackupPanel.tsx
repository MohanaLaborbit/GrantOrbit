import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { ArchiveRestore, FolderOpen, LoaderCircle, Save } from "lucide-react";
import { chooseBackupFolder, createBackup, errorMessage, inspectBackup, restoreBackup, type BackupPreview, type BackupRestoreResult } from "../../lib/native";

type Destination = "local" | "cloud" | "network";
const notes: Record<Destination, string> = {
  local: "Choose a folder on this Mac, an external disk or a USB drive, outside the active workspace.",
  cloud: "Choose a locally available folder synced by iCloud Drive, Dropbox, Google Drive, OneDrive or another installed provider. GrantOrbit writes the backup there; your provider handles upload. Wait for sync to finish before using it elsewhere.",
  network: "Mount your SMB, NFS or NAS share in Finder first, then choose its folder. Keep the connection available until the backup finishes.",
};
function CountSummary({ backup }: { backup: BackupPreview }) {
  const c = backup.counts;
  return <p>{c.projects} projects · {c.grants} grant libraries · {c.documents} documents ({c.versions} versions) · {c.analyses} analyses · {c.fundingCalls} funding calls<br />{backup.fileCount} files · {(backup.totalBytes / 1024 / 1024).toFixed(1)} MB · app {backup.appVersion}</p>;
}
export function BackupPanel() {
  const [kind, setKind] = useState<Destination>("local");
  const [destination, setDestination] = useState("");
  const [source, setSource] = useState("");
  const [accepted, setAccepted] = useState(false);
  const [confirmed, setConfirmed] = useState(false);
  const [preview, setPreview] = useState<BackupPreview | null>(null);
  const [created, setCreated] = useState<BackupPreview | null>(null);
  const [restored, setRestored] = useState<BackupRestoreResult | null>(null);
  const [busy, setBusy] = useState("");
  const [notice, setNotice] = useState("");
  const dialog = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!busy && !restored) return;
    const root = document.getElementById("root");
    if (root) root.inert = true;
    dialog.current?.focus();
    return () => { if (root) root.inert = false; };
  }, [busy, restored]);

  function changeSource(value: string) { setSource(value); setPreview(null); setConfirmed(false); }
  async function browse(target: "destination" | "source") {
    setNotice("");
    try { const path = await chooseBackupFolder(); if (path) { if (target === "destination") setDestination(path); else changeSource(path); } }
    catch (e) { setNotice(errorMessage(e)); }
  }
  async function perform(action: "backup" | "validate" | "restore") {
    setNotice("");
    setBusy(action === "backup" ? "Creating and verifying your backup…" : action === "validate" ? "Checking every backup file and database…" : "Creating a recovery copy and restoring your data…");
    try {
      if (action === "backup") {
        setCreated(null);
        const result = await createBackup(destination, kind);
        setCreated(result);
        setNotice(kind === "cloud" ? "Backup written and verified locally. Check your cloud provider for upload completion." : "Backup completed and verified.");
      } else if (action === "validate") {
        setPreview(null); setConfirmed(false);
        setPreview(await inspectBackup(source));
        setNotice("Backup validated. Review the contents before restoring.");
      } else if (preview && confirmed) {
        setRestored(await restoreBackup(source, preview.token));
      }
    } catch (e) { setNotice(errorMessage(e)); if (action !== "backup") { setPreview(null); setConfirmed(false); } }
    finally { setBusy(""); }
  }
  return <section className="backup-panel user-profile-panel" aria-labelledby="backup-title">
    <h2 id="backup-title"><ArchiveRestore size={20} /> Backup &amp; restore</h2>
    <p>Save your work in document editors first. Backups include saved projects, document versions, editor drafts, analyses, profile, settings, funding calls and alerts. API keys in Keychain and Ollama model downloads are excluded.</p>
    <div className="backup-columns">
      <div>
        <h3>Create a backup</h3>
        <label className="field-label">Storage type<select value={kind} onChange={e => { setKind(e.target.value as Destination); setAccepted(false); setDestination(""); }} disabled={!!busy}>
          <option value="local">Local storage / external drive</option><option value="cloud">Cloud-synced storage</option><option value="network">Network storage / NAS</option>
        </select></label>
        <p>{notes[kind]}</p>
        <label className="field-label">Backup destination folder<div className="backup-path"><input value={destination} onChange={e => setDestination(e.target.value)} placeholder="Choose a folder or enter its full path" /><button className="secondary-button" onClick={() => void browse("destination")}><FolderOpen size={15} /> Browse</button></div></label>
        <p>Backups contain private proposal documents and personal data. They are not encrypted by GrantOrbit. Use a protected destination and only a cloud or network provider you trust.</p>
        <label className="api-consent"><input type="checkbox" checked={accepted} onChange={e => setAccepted(e.target.checked)} /> I am authorised to save this data to the selected destination.</label>
        <button className="primary-button" onClick={() => void perform("backup")} disabled={!!busy || !destination.trim() || !accepted}><Save size={16} /> Create backup</button>
        {created && <div className="backup-result"><strong>Completed backup</strong><code>{created.path}</code><CountSummary backup={created} /><button className="secondary-button" onClick={() => changeSource(created.path)}>Use for restore preview</button></div>}
      </div>
      <div>
        <h3>Restore from a backup</h3>
        <p>Choose the complete <code>.grantorbitbackup</code> folder from any supported destination. For cloud storage, download the whole folder first. Close other copies of GrantOrbit before restoring.</p>
        <label className="field-label">Existing backup folder<div className="backup-path"><input value={source} onChange={e => changeSource(e.target.value)} placeholder="Path to a .grantorbitbackup folder" /><button className="secondary-button" onClick={() => void browse("source")}><FolderOpen size={15} /> Browse</button></div></label>
        <button className="secondary-button" disabled={!!busy || !source.trim()} onClick={() => void perform("validate")}>Validate backup</button>
        {preview && <div className="backup-result"><strong>Validated backup · {new Date(preview.createdAt).toLocaleString()}</strong><CountSummary backup={preview} />
          <p>Restore replaces the active app data with this snapshot. GrantOrbit first saves a local recovery backup and restores documents into a new local folder. Your original document folder stays available. Cloud AI consent and daily funding sync are reset for review.</p>
          <label className="api-consent"><input type="checkbox" checked={confirmed} onChange={e => setConfirmed(e.target.checked)} /> I have saved my work and want to replace the current app data with this backup.</label>
          <button className="primary-button" disabled={!!busy || !confirmed} onClick={() => void perform("restore")}><ArchiveRestore size={16} /> Restore backup</button>
        </div>}
      </div>
    </div>
    {notice && <p className="save-notice" role="status">{notice}</p>}
    {(busy || restored) && createPortal(<div className="backup-overlay" role="dialog" aria-modal="true" aria-label={restored ? "Restore completed" : "Backup operation in progress"}><div className="backup-dialog" ref={dialog} tabIndex={-1}>
      {restored ? <><h2>Restore completed</h2><p>Your restored workspace is ready. Reload GrantOrbit to refresh every view.</p><strong>Recovery backup of previous data</strong><code>{restored.recoveryBackupPath}</code><strong>Restored document folder</strong><code>{restored.workspacePath}</code><p>API keys and downloaded AI models were not imported. Review your AI and daily sync settings.</p><button className="primary-button" onClick={() => window.location.reload()}>Reload GrantOrbit</button></> : <><LoaderCircle className="spin" size={28} /><h2>{busy}</h2><p>Keep GrantOrbit open and the selected drive or network connection available. Large workspaces can take several minutes.</p></>}
    </div></div>, document.body)}
  </section>;
}
