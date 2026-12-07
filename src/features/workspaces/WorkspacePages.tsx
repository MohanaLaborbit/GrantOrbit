import { useEffect, useRef, useState } from "react";
import { Archive, BookOpen, CalendarDays, Check, ChevronLeft, Database, File, FilePlus2, FolderKanban, HardDrive, LibraryBig, Plus, ShieldCheck, Trash2, Upload, X } from "lucide-react";
import { addPastedText, createGrant, createProject, deleteDocument, deleteGrant, deleteProject, errorMessage, getSelectedGrants, importLocalFile, listDocuments, listGrants, listProjects, openDocument, setSelectedGrants, toggleDocument } from "../../lib/native";
import type { DocumentSummary, GrantInput, GrantSummary, ProjectInput, ProjectSummary } from "../../lib/types";
import {ProjectCopilot} from "./ProjectCopilot";
import { AdvisorPanel } from "./AdvisorPanel";
import { documentVersions, setProjectStatus } from "../../lib/native";
import type { DocumentVersion } from "../../lib/types";
import {CallDocumentImport,type CallDocumentSeed} from "../funding/CallDocumentImport";
import {OfficeEditor} from "../office/OfficeEditor";

const grantCategories = ["Call Documents", "Work Programme", "Guide for Applicants", "Proposal Template", "Evaluation Criteria", "Eligibility Rules", "Budget Rules", "Ethics", "FAQs", "Internal Notes"];
const projectCategories = ["Proposal", "CVs", "Budget", "Letters", "Ethics", "Supporting Documents", "Institutional Documents", "Partner Documents", "Review Reports", "Final Submission"];

export function GrantLibraryPage({ onDataChange, openId }: { onDataChange: () => void; openId?: string }) {
  const [items, setItems] = useState<GrantSummary[]>([]);
  const [selected, setSelected] = useState<GrantSummary | null>(null);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const refresh = async () => { try { const result = await listGrants(); setItems(result); setSelected((current) => current ? result.find((item) => item.id === current.id) ?? null : null); } catch (reason) { setError(errorMessage(reason)); } };
  useEffect(() => { void refresh(); }, []);
  useEffect(() => { if (openId) listGrants().then(result => setSelected(result.find(item => item.id === openId) ?? null)).catch(reason => setError(errorMessage(reason))); }, [openId]);

  if (selected) return <WorkspaceDetail kind="grant" title={selected.name} subtitle={[selected.programme, selected.callIdentifier, selected.funder].filter(Boolean).join(" · ") || "Grant knowledge library"} ownerId={selected.id} categories={grantCategories} onBack={() => { setSelected(null); void refresh(); }} onDelete={async () => { if (!window.confirm(`Delete “${selected.name}” and its locally stored documents? This cannot be undone.`)) return; await deleteGrant(selected.id); setSelected(null); await refresh(); onDataChange(); }} />;

  return <main className="page workspace-page">
    <PageHeader eyebrow="Knowledge" title="Grant Library" lead="Create a separate, reusable local knowledge space for every funding programme or call." action="New grant library" onAction={() => setCreating(true)} />
    {error && <Notice text={error} />}
    {items.length === 0 ? <FriendlyEmpty icon={LibraryBig} title="Create your first grant library" text="Add the official call documents, guidance, templates, and your own notes. Every library stays independent." action="Create grant library" onAction={() => setCreating(true)} /> :
      <div className="workspace-grid">{items.map((item) => <button className="workspace-card" key={item.id} onClick={() => setSelected(item)}>
        <div className="workspace-card-icon"><LibraryBig size={20} /></div><span className={`status-badge ${item.processedCount === item.documentCount && item.documentCount ? "ready" : "draft"}`}>{item.documentCount ? `${item.processedCount}/${item.documentCount} prepared` : "Empty"}</span>
        <h2>{item.name}</h2><p>{item.description || [item.programme, item.funder].filter(Boolean).join(" · ") || "No description yet"}</p>
        <div className="workspace-meta"><span><File size={13} /> {item.documentCount} document{item.documentCount === 1 ? "" : "s"}</span>{item.deadline && <span><CalendarDays size={13} /> {formatDate(item.deadline)}</span>}</div>
      </button>)}</div>}
    {creating && <GrantDialog onClose={() => setCreating(false)} onCreate={async (input) => { const item = await createGrant(input); setItems((current) => [item, ...current]); setCreating(false); setSelected(item); onDataChange(); }} />}
  </main>;
}

export function ProjectsPage({ onDataChange, openId }: { onDataChange: () => void; openId?: string }) {
  const [items, setItems] = useState<ProjectSummary[]>([]);
  useEffect(() => { if (openId) listProjects().then(result => setSelected(result.find(item => item.id === openId) ?? null)).catch(reason => setError(errorMessage(reason))); }, [openId]);
  const [selected, setSelected] = useState<ProjectSummary | null>(null);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const refresh = async () => { try { const result = await listProjects(); setItems(result); setSelected((current) => current ? result.find((item) => item.id === current.id) ?? null : null); } catch (reason) { setError(errorMessage(reason)); } };
  useEffect(() => { void refresh(); }, []);

  if (selected) return <ProjectDetail project={selected} onBack={() => { setSelected(null); void refresh(); }} onDataChange={onDataChange} onDelete={async () => { if (!window.confirm(`Delete “${selected.title}” and its locally stored documents? This cannot be undone.`)) return; await deleteProject(selected.id); setSelected(null); await refresh(); onDataChange(); }} />;

  return <main className="page workspace-page">
    <PageHeader eyebrow="Workspaces" title="Proposal Projects" lead="Keep each applicant’s documents, deadlines, and selected grant sources in a strictly separate workspace." action="New proposal project" onAction={() => setCreating(true)} />
    {error && <Notice text={error} />}
    {items.length === 0 ? <FriendlyEmpty icon={FolderKanban} title="Create your first proposal project" text="Start with the applicant and proposal details, then add documents and choose only the relevant grant libraries." action="Create proposal project" onAction={() => setCreating(true)} /> :
      <div className="workspace-grid">{items.map((item) => <button className="workspace-card project-card" key={item.id} onClick={() => setSelected(item)}>
        <div className="workspace-card-icon"><FolderKanban size={20} /></div><span className="status-badge ready">{friendlyStatus(item.status)}</span>
        <h2>{item.acronym || item.title}</h2><p>{item.title}</p><strong className="applicant-name">{item.applicantName}</strong>
        <div className="workspace-meta"><span><File size={13} /> {item.documentCount} document{item.documentCount === 1 ? "" : "s"}</span><span><BookOpen size={13} /> {item.selectedGrantCount} source{item.selectedGrantCount === 1 ? "" : "s"}</span>{item.deadline && <span><CalendarDays size={13} /> {formatDate(item.deadline)}</span>}</div>
      </button>)}</div>}
    {creating && <ProjectDialog onClose={() => setCreating(false)} onCreate={async (input) => { const item = await createProject(input); setItems((current) => [item, ...current]); setCreating(false); setSelected(item); onDataChange(); }} />}
  </main>;
}

export function ReviewCentrePage({ onOpenProjects }: { onOpenProjects: () => void }) {
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  useEffect(() => { listProjects().then(setProjects).catch(() => setProjects([])); }, []);
  return <main className="page workspace-page">
    <PageHeader eyebrow="Evidence-led workflow" title="Review Centre" lead="Prepare proposal documents and explicitly chosen grant sources before starting an AI-assisted review." />
    <section className="review-readiness"><div><ShieldCheck size={25} /><h2>Review readiness</h2><p>GrantOrbit keeps proposal material and grant rules separated. Open a project’s AI advisor to review its active sources against explicitly selected grant libraries.</p></div><button className="primary-button" onClick={onOpenProjects}><FolderKanban size={17} /> Open proposal projects</button></section>
    <div className="section-heading"><div><h2>Your projects</h2><p>Local document and knowledge-source status</p></div></div>
    {projects.length === 0 ? <div className="inline-empty">Create a proposal project and add its documents to begin.</div> : <div className="readiness-list">{projects.map((project) => <div key={project.id}><div><strong>{project.acronym || project.title}</strong><span>{project.applicantName}</span></div><span className={project.documentCount ? "check-ok" : "check-wait"}>{project.documentCount ? <Check size={14} /> : <FilePlus2 size={14} />}{project.documentCount ? `${project.documentCount} document${project.documentCount === 1 ? "" : "s"}` : "Documents needed"}</span><span className={project.selectedGrantCount ? "check-ok" : "check-wait"}>{project.selectedGrantCount ? <Check size={14} /> : <LibraryBig size={14} />}{project.selectedGrantCount ? `${project.selectedGrantCount} grant source${project.selectedGrantCount === 1 ? "" : "s"}` : "Choose grant sources"}</span></div>)}</div>}
    <p className="feature-note">Open a project and use its AI advisor for a proposal review, compliance check or gap analysis. Analyses use selected text excerpts and are saved with the model and source evidence.</p>
  </main>;
}

function ProjectDetail({ project, onBack, onDelete, onDataChange }: { project: ProjectSummary; onBack: () => void; onDelete: () => Promise<void>; onDataChange: () => void }) {
  const [projectStatus, setStatus] = useState(project.status);
  const [linkBusy, setLinkBusy] = useState(false);
  const [grants, setGrants] = useState<GrantSummary[]>([]);
  const [selected, setSelected] = useState<string[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  useEffect(() => { Promise.all([listGrants(), getSelectedGrants(project.id)]).then(([all, links]) => { setGrants(all); setSelected(links); }).catch((reason) => setNotice(errorMessage(reason))); }, [project.id]);
  const toggleGrant = async (id: string) => { const next = selected.includes(id) ? selected.filter((item) => item !== id) : [...selected, id]; setLinkBusy(true); try { await setSelectedGrants(project.id, next); setSelected(next); setNotice("Knowledge sources saved."); onDataChange(); } catch (reason) { setNotice(errorMessage(reason)); } finally { setLinkBusy(false); } };
  return <div className="project-detail-layout">
    <WorkspaceDetail kind="project" title={project.acronym || project.title} subtitle={`${project.applicantName} · ${project.fundingScheme || project.grantCall || "Proposal workspace"}`} ownerId={project.id} linkedGrantIds={selected} categories={projectCategories} onBack={onBack} onDelete={onDelete} onDataChange={onDataChange} />
    <aside className="knowledge-drawer"><div className="drawer-title"><div><span>Knowledge sources</span><strong>Explicitly selected for this project</strong></div></div>
      <label className="field-label project-status-field">Project status<select value={projectStatus} onChange={async e => { const next = e.target.value; try { await setProjectStatus(project.id, next); setStatus(next); onDataChange(); } catch (reason) { setNotice(errorMessage(reason)); } }}>{["active","on_hold","submitted","awarded","declined","archived"].map(status => <option key={status} value={status}>{friendlyStatus(status)}</option>)}</select></label>
      <dl className="project-facts"><dt>Funder deadline</dt><dd>{project.deadline ? formatDate(project.deadline) : "Not set"}</dd><dt>Internal deadline</dt><dd>{project.internalDeadline ? formatDate(project.internalDeadline) : "Not set"}</dd><dt>Reviewer</dt><dd>{project.reviewer || "Not assigned"}</dd></dl>
      {project.notes && <p className="project-notes">{project.notes}</p>}
      {notice && <small className="drawer-notice">{notice}</small>}
      {grants.length === 0 ? <p>Create a Grant Library first, then return here to connect its official guidance.</p> : grants.map((grant) => <label className="source-choice" key={grant.id}><input type="checkbox" disabled={linkBusy} checked={selected.includes(grant.id)} onChange={() => void toggleGrant(grant.id)} /><span><strong>{grant.name}</strong><small>{grant.programme || grant.funder || `${grant.documentCount} documents`}</small></span></label>)}
      <div className="scope-note"><ShieldCheck size={16} /><span>Unselected grant libraries will never be used for this project.</span></div>
    </aside>
  </div>;
}

function WorkspaceDetail({ kind, title, subtitle, ownerId, categories, onBack, onDelete, onDataChange, linkedGrantIds=[] }: { kind: "grant" | "project"; title: string; subtitle: string; ownerId: string; categories: string[]; onBack: () => void; onDelete: () => Promise<void>; onDataChange?: () => void;linkedGrantIds?:string[] }) {
  const [tab, setTab] = useState("documents");
  const [error, setError] = useState("");
  return <main className={`page workspace-detail ${kind === "project" ? "with-drawer" : ""}`}>
    <button className="back-button" onClick={onBack}><ChevronLeft size={16} /> Back to {kind === "grant" ? "libraries" : "projects"}</button>
    <div className="detail-heading"><div><div className="eyebrow">{kind === "grant" ? "Grant knowledge" : "Proposal project"}</div><h1>{title}</h1><p>{subtitle}</p></div><button className="danger-button" onClick={() => onDelete().catch(e => setError(errorMessage(e)))}><Trash2 size={15} /> Delete workspace</button></div>
    {error && <Notice text={error} />}
    <div className="workspace-tabs"><button className={tab === "documents" ? "selected" : ""} onClick={() => setTab("documents")}>Documents</button>{kind==="project"&&<button className={tab==="copilot"?"selected":""} onClick={()=>setTab("copilot")}>Copilot</button>}<button className={tab === "advisor" ? "selected" : ""} onClick={() => setTab("advisor")}>AI advisor & saved analyses</button></div>
    <div hidden={tab !== "documents"}><DocumentManager ownerType={kind} ownerId={ownerId} categories={categories} onDataChange={onDataChange} /></div>
    {tab==="copilot"&&kind==="project"&&<ProjectCopilot projectId={ownerId} grantRevision={linkedGrantIds.join(",")} onDocuments={()=>setTab("documents")}/>}
    {tab === "advisor" && <AdvisorPanel ownerType={kind} ownerId={ownerId} />}
  </main>;
}

function DocumentManager({ ownerType, ownerId, categories, onDataChange }: { ownerType: "grant" | "project"; ownerId: string; categories: string[]; onDataChange?: () => void }) {
  const [callDocument,setCallDocument]=useState<CallDocumentSeed|null>(null);
  const [editing,setEditing]=useState<DocumentSummary|null>(null);
  const [newTitle,setNewTitle]=useState("");
  const [reader, setReader] = useState<DocumentSummary | null>(null);
  const [versions, setVersions] = useState<DocumentVersion[]>([]);
  const [versionIndex, setVersionIndex] = useState(0);
  const [items, setItems] = useState<DocumentSummary[]>([]);
  const [category, setCategory] = useState(categories[0]);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [pasting, setPasting] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const refresh = async () => { try { setItems(await listDocuments(ownerType, ownerId)); } catch (reason) { setNotice(errorMessage(reason)); } };
  useEffect(() => { void refresh(); }, [ownerId, ownerType]);
  const importFiles = async (files: FileList | File[]) => {
    if (busy) return;
    setBusy(true); setNotice(null);
    let imported = 0;
    try { for (const file of Array.from(files)) { const saved=await importLocalFile(ownerType, ownerId, category, file); imported += 1; if(ownerType==="grant"&&category==="Call Documents"&&imported===1){const versions=await documentVersions(saved.id);setCallDocument({name:file.name,text:versions[0]?.text??""});} } setNotice(`${imported} document${imported === 1 ? "" : "s"} saved locally.`); await refresh(); onDataChange?.(); }
    catch (reason) { setNotice(imported ? `${imported} saved. ${errorMessage(reason)}` : errorMessage(reason)); await refresh(); }
    finally { setBusy(false); if (input.current) input.current.value = ""; }
  };
  async function createOffice(kind:"word"|"sheet"){
    if(busy)return;setBusy(true);setNotice(null);
    try{
      const title=newTitle.trim()||(kind==="word"?"New proposal":"New budget");const ext=kind==="word"?"docx":"xlsx";
      const name=`${title.replace(/\.[^.]+$/,"")}.${ext}`;
      if(items.some(item=>item.title===name))throw new Error("A document with this title already exists. Enter a different title or edit the existing file.");
      const bytes=kind==="word"?await (await import("../../lib/wordFiles")).wordBytes({document:{type:"doc",content:[{type:"heading",attrs:{level:1},content:[{type:"text",text:title}]},{type:"paragraph",content:[{type:"text",text:"Start writing your proposal here."}]}]},page:(await import("../../lib/wordFiles")).defaultPage}):await (await import("../../lib/sheetFiles")).writeWorkbook((await import("../../lib/sheetFiles")).newWorkbook(title));
      const item=await importLocalFile(ownerType,ownerId,category,new window.File([bytes.slice().buffer as ArrayBuffer],name));await refresh();onDataChange?.();setEditing(item);setNewTitle("");
    }catch(e){setNotice(errorMessage(e));}finally{setBusy(false);}
  }
  return <section className="documents-section">
    <div className="documents-toolbar"><div><h2>Documents</h2><p>Files are copied into this workspace and remain on this Mac.</p></div><div className="document-actions"><select aria-label="Document folder" value={category} onChange={(event) => setCategory(event.target.value)}>{categories.map((item) => <option key={item}>{item}</option>)}</select><button className="secondary-button" onClick={() => setPasting(true)}><FilePlus2 size={16} /> Paste text</button><button className="primary-button" disabled={busy} onClick={() => input.current?.click()}><Upload size={16} /> {busy ? "Importing…" : "Add files"}</button><input ref={input} hidden type="file" multiple onChange={(event) => event.target.files && void importFiles(event.target.files)} /></div></div>
    <div className="editor-new-menu"><input aria-label="New document title" placeholder="New document title (optional)" value={newTitle} onChange={e=>setNewTitle(e.target.value)}/><button className="secondary-button" disabled={busy} onClick={()=>void createOffice("word")}>New Word document</button><button className="secondary-button" disabled={busy} onClick={()=>void createOffice("sheet")}>New spreadsheet</button></div>
    <div className="drop-zone" onDragOver={(event) => { event.preventDefault(); event.currentTarget.classList.add("dragging"); }} onDragLeave={(event) => event.currentTarget.classList.remove("dragging")} onDrop={(event) => { event.preventDefault(); event.currentTarget.classList.remove("dragging"); void importFiles(event.dataTransfer.files); }}><Upload size={20} /><span>{busy?"Importing and preparing your document…":"Drop Word, PDF, or Excel files here, or use Add files"}</span><small>Up to 30 MB per file · Originals and saved versions retained</small></div>
    {notice && <Notice text={notice} neutral />}
    {callDocument&&<><button className="text-button" onClick={()=>setCallDocument(null)}>Close call lookup</button><CallDocumentImport key={callDocument.name+callDocument.text.slice(0,100)} seed={callDocument}/></>}
    {items.length === 0 ? <div className="inline-empty"><HardDrive size={22} /> No documents yet. Choose a folder above, then add files or paste text.</div> : <div className="document-table"><div className="document-table-head"><span>Document</span><span>Folder</span><span>Local preparation</span><span>Size</span><span /></div>{items.map((item) => <div className={!item.isActive ? "inactive" : ""} key={item.id}>
      <div className="document-main-cell"><button className="document-name" onClick={async () => { try { setVersions(await documentVersions(item.id)); setVersionIndex(0); setReader(item); } catch (e) { setNotice(errorMessage(e)); } }} title="Inspect text and version history"><span className="file-type">{item.documentType.slice(0, 4).toUpperCase()}</span><span><strong>{item.title}</strong><small>Version {item.versionNumber} · {formatDate(item.createdAt)}</small></span></button>{['docx','pdf','xlsx','txt','md'].includes(item.documentType)&&<button className="document-edit-button" onClick={()=>setEditing(item)}>Open editor</button>}</div>
      <span>{item.category || "Unsorted"}</span><span className={item.extractionStatus === "ready" ? "prepared" : "stored"}>{item.extractionStatus === "ready" ? <><Check size={13} /> Text ready · {item.chunkCount} chunks</> : <><Archive size={13} /> Stored safely</>}</span><span>{formatBytes(item.byteSize)}</span><span className="row-actions">{ownerType==="grant"&&<button disabled={busy} onClick={async()=>{try{const versions=await documentVersions(item.id);setCallDocument({name:item.title,text:versions[0]?.text??""});}catch(e){setNotice(errorMessage(e));}}}>Find call online</button>}<button title={item.isActive ? "Make inactive" : "Make active"} onClick={async () => { try { await toggleDocument(item.id, !item.isActive); await refresh(); } catch (e) { setNotice(errorMessage(e)); } }}>{item.isActive ? "Active" : "Inactive"}</button><button title="Delete document" onClick={async () => { if (!window.confirm(`Permanently delete “${item.title}” and all its versions from this workspace? This cannot be undone.`)) return; try { await deleteDocument(item.id); await refresh(); onDataChange?.(); } catch (e) { setNotice(errorMessage(e)); } }}><Trash2 size={14} /></button></span>
    </div>)}</div>}
    <p className="supported-note"><Database size={14} /> Word (.docx), text-based PDF, Excel (.xlsx), and text files are prepared locally. Open editor to edit a working copy and export Word/Excel/PDF. Scanned PDFs require OCR; legacy .doc/.xls and PowerPoint can be stored but need conversion before editing.</p>
    {editing&&<OfficeEditor item={editing} onClose={()=>{setEditing(null);void refresh();}} onSaved={()=>{void refresh();onDataChange?.();}}/>}
    {reader && <Modal title={reader.title} subtitle="Document text & version history" onClose={() => setReader(null)}>
      <div className="reader-actions"><label className="field-label">Saved version<select value={versionIndex} onChange={e => setVersionIndex(Number(e.target.value))}>{versions.map((v,i) => <option key={v.id} value={i}>Version {v.version} · {formatDate(v.createdAt)}</option>)}</select></label>
      <button className="secondary-button" onClick={() => openDocument(reader.id).catch(e => setNotice(errorMessage(e)))}>Open latest original</button></div>
      <pre className="document-preview">{versions[versionIndex]?.text || "The original file is stored locally. Text extraction is not available for this format yet."}</pre>
    </Modal>}
    {pasting && <PasteDialog category={category} onClose={() => setPasting(false)} onSave={async (title, content) => { await addPastedText(ownerType, ownerId, category, title, content); setPasting(false); await refresh(); setNotice("Pasted text saved and prepared locally."); onDataChange?.(); }} />}
  </section>;
}

function PageHeader({ eyebrow, title, lead, action, onAction }: { eyebrow: string; title: string; lead: string; action?: string; onAction?: () => void }) { return <div className="page-title-row"><div><div className="eyebrow">{eyebrow}</div><h1>{title}</h1><p className="page-lead">{lead}</p></div>{action && <button className="primary-button" onClick={onAction}><Plus size={17} /> {action}</button>}</div>; }
function FriendlyEmpty({ icon: Icon, title, text, action, onAction }: { icon: typeof LibraryBig; title: string; text: string; action: string; onAction: () => void }) { return <section className="empty-card"><div className="empty-icon"><Icon size={28} /></div><h2>{title}</h2><p>{text}</p><button className="primary-button" onClick={onAction}><Plus size={17} /> {action}</button></section>; }
function Notice({ text, neutral = false }: { text: string; neutral?: boolean }) { return <div className={`workspace-notice ${neutral ? "neutral" : ""}`}>{text}</div>; }

function GrantDialog({ onClose, onCreate }: { onClose: () => void; onCreate: (input: GrantInput) => Promise<void> }) {
  const [form, setForm] = useState<GrantInput>({ name: "", description: "", funder: "", programme: "", callIdentifier: "", deadline: "" }); const [busy, setBusy] = useState(false); const [error, setError] = useState<string | null>(null);
  const field = (key: keyof GrantInput) => ({ value: form[key] ?? "", onChange: (event: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => setForm({ ...form, [key]: event.target.value }) });
  return <Modal title="New grant library" subtitle="Create an independent local knowledge space." onClose={onClose}><form onSubmit={async (event) => { event.preventDefault(); setBusy(true); setError(null); try { await onCreate(form); } catch (reason) { setError(errorMessage(reason)); setBusy(false); } }}><label className="field-label">Library name<input autoFocus required placeholder="e.g. MSCA PF 2027" {...field("name")} /></label><div className="form-grid"><label className="field-label">Funder<input placeholder="e.g. European Commission" {...field("funder")} /></label><label className="field-label">Programme<input placeholder="e.g. Horizon Europe" {...field("programme")} /></label><label className="field-label">Call identifier<input placeholder="e.g. HORIZON-MSCA-2027-PF" {...field("callIdentifier")} /></label><label className="field-label">Deadline<input type="date" {...field("deadline")} /></label></div><label className="field-label">Description<textarea rows={3} placeholder="What belongs in this library?" {...field("description")} /></label>{error && <Notice text={error} />}<DialogActions busy={busy} onClose={onClose} label="Create library" /></form></Modal>;
}

function ProjectDialog({ onClose, onCreate }: { onClose: () => void; onCreate: (input: ProjectInput) => Promise<void> }) {
  const [form, setForm] = useState<ProjectInput>({ applicantName: "", title: "", acronym: "", fundingScheme: "", grantCall: "", deadline: "", internalDeadline: "", reviewer: "", notes: "" }); const [busy, setBusy] = useState(false); const [error, setError] = useState<string | null>(null);
  const field = (key: keyof ProjectInput) => ({ value: form[key] ?? "", onChange: (event: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => setForm({ ...form, [key]: event.target.value }) });
  return <Modal title="New proposal project" subtitle="Applicant data will remain in this separate local workspace." onClose={onClose}><form onSubmit={async (event) => { event.preventDefault(); setBusy(true); setError(null); try { await onCreate(form); } catch (reason) { setError(errorMessage(reason)); setBusy(false); } }}><div className="form-grid"><label className="field-label">Applicant or project name<input autoFocus required placeholder="e.g. Dr Müller" {...field("applicantName")} /></label><label className="field-label">Project acronym<input placeholder="e.g. CIRCULAR-AI" {...field("acronym")} /></label></div><label className="field-label">Proposal title<input required placeholder="Full working title" {...field("title")} /></label><div className="form-grid"><label className="field-label">Funding scheme<input placeholder="e.g. ERC Starting Grant" {...field("fundingScheme")} /></label><label className="field-label">Grant call<input placeholder="Call name or identifier" {...field("grantCall")} /></label><label className="field-label">Funder deadline<input type="date" {...field("deadline")} /></label><label className="field-label">Internal deadline<input type="date" {...field("internalDeadline")} /></label></div><label className="field-label">Reviewer or manager<input placeholder="Name" {...field("reviewer")} /></label><label className="field-label">Notes<textarea rows={3} placeholder="Optional working notes" {...field("notes")} /></label>{error && <Notice text={error} />}<DialogActions busy={busy} onClose={onClose} label="Create project" /></form></Modal>;
}

function PasteDialog({ category, onClose, onSave }: { category: string; onClose: () => void; onSave: (title: string, content: string) => Promise<void> }) { const [title, setTitle] = useState(""); const [content, setContent] = useState(""); const [busy, setBusy] = useState(false); const [error, setError] = useState<string | null>(null); return <Modal title="Add pasted text" subtitle={`Save a local text source in ${category}.`} onClose={onClose}><form onSubmit={async (event) => { event.preventDefault(); setBusy(true); try { await onSave(title, content); } catch (reason) { setError(errorMessage(reason)); setBusy(false); } }}><label className="field-label">Title<input autoFocus required value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Internal eligibility notes" /></label><label className="field-label">Text<textarea required rows={10} value={content} onChange={(event) => setContent(event.target.value)} placeholder="Paste the source text here…" /></label>{error && <Notice text={error} />}<DialogActions busy={busy} onClose={onClose} label="Save text" /></form></Modal>; }
function Modal({ title, subtitle, onClose, children }: { title: string; subtitle: string; onClose: () => void; children: React.ReactNode }) { return <div className="modal-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) onClose(); }}><section className="modal" role="dialog" aria-modal="true" aria-label={title}><button className="modal-close" onClick={onClose} aria-label="Close"><X size={18} /></button><h2>{title}</h2><p>{subtitle}</p>{children}</section></div>; }
function DialogActions({ busy, onClose, label }: { busy: boolean; onClose: () => void; label: string }) { return <div className="dialog-actions"><button type="button" className="secondary-button" onClick={onClose}>Cancel</button><button type="submit" className="primary-button" disabled={busy}>{busy ? "Saving…" : label}</button></div>; }
function formatDate(value: string) { const date = new Date(value); return Number.isNaN(date.getTime()) ? value : new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short", year: "numeric" }).format(date); }
function formatBytes(bytes: number) { if (bytes < 1024) return `${bytes} B`; if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`; return `${(bytes / 1024 / 1024).toFixed(1)} MB`; }
function friendlyStatus(status: string) { return status.replaceAll("_", " ").replace(/\b\w/g, (value) => value.toUpperCase()); }
