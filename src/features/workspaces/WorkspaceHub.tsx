import {isLocalProvider,providerLabel,selectedModel} from "../../lib/aiProvider";
import { useEffect, useRef, useState } from "react";
import { ArrowUpRight, CalendarDays, Check, Clock3, FileText, FolderKanban, LibraryBig, Search, ShieldCheck, Sparkles, X } from "lucide-react";
import { errorMessage, getWorkspaceStats, listGrants, listProjects, searchWorkspace } from "../../lib/native";
import type { AppSettings, GrantSummary, ProjectSummary, SearchResult, View, WorkspaceStats } from "../../lib/types";

export function MissionDashboard({ settings, connected, onNavigate, onOpen }: { settings: AppSettings; connected: boolean; onNavigate: (view: View) => void; onOpen: (kind: "grant" | "project", id: string) => void }) {
  const [stats, setStats] = useState<WorkspaceStats | null>(null);
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [grants, setGrants] = useState<GrantSummary[]>([]);
  const [error, setError] = useState("");
  useEffect(() => { Promise.all([getWorkspaceStats(), listProjects(), listGrants()]).then(([s,p,g]) => { setStats(s); setProjects(p); setGrants(g); }).catch(e => setError(errorMessage(e))); }, []);
  return <main className="page mission-page">
    <div className="mission-title"><div><div className="eyebrow">YOUR FUNDING MISSION CONTROL</div><h1>Great proposals.<br /><span>Within reach.</span></h1><p>A clear view of your grants, people, and next milestones.</p></div><div className="today-chip"><CalendarDays size={16} />{new Intl.DateTimeFormat(undefined, { day: "numeric", month: "long", year: "numeric" }).format(new Date())}</div></div>
    {error && <div className="workspace-notice" role="alert">{error}</div>}
    <div className="mission-stats">
      {[{ icon: LibraryBig, label: "Grant libraries", value: stats?.grantCount, note: "Your funding knowledge", view: "grants" },
        { icon: FolderKanban, label: "Proposal projects", value: stats?.projectCount, note: "Every applicant, organised", view: "projects" },
        { icon: FileText, label: "Local documents", value: stats?.documentCount, note: "Stored on this Mac", view: "grants" },
        { icon: Clock3, label: "Funder deadlines ahead", value: stats?.upcomingDeadlineCount, note: "Plan your next move", view: "deadlines" }].map((stat, index) => <button className={`mission-stat tone-${index}`} onClick={() => onNavigate(stat.view as View)} key={stat.label}><span className="stat-icon"><stat.icon size={19} /></span><ArrowUpRight className="stat-arrow" size={15} /><strong>{stat.value ?? "—"}</strong><span>{stat.label}</span><small>{stat.note}</small></button>)}
    </div>
    <section className="intelligence-banner"><div className="orbit-art" aria-hidden="true"><i /><i /><i /><Sparkles size={32} /></div><div className="intelligence-copy"><span className="banner-tag"><span /> YOUR CHOICE OF AI</span><h2>{settings.aiProvider==="ollama"&&settings.modelSelection === "automatic" ? "The right model for the moment." : "Your models. Your expertise."}</h2><p>{isLocalProvider(settings.aiProvider)?"Move from a quick question to a deeper proposal review. Choose your preferred local model and keep the evidence close. Ollama also supports automatic model selection.":"Your selected API is ready for approved requests. Each analysis asks permission before sending proposal excerpts to your provider."}</p><div className="banner-actions"><button className="primary-button" onClick={() => onNavigate("projects")}>Open your workspace <ArrowUpRight size={15} /></button><button className="text-button" onClick={() => onNavigate("settings")}>Configure AI</button></div></div><div className="ai-indicator"><span className={`status-dot ${isLocalProvider(settings.aiProvider)&&connected ? "status-dot--online" : ""}`} /><strong>{isLocalProvider(settings.aiProvider)?`${providerLabel(settings.aiProvider)} ${connected?"connected":"not detected"}`:`${settings.aiProvider} API selected`}</strong><small>{settings.aiProvider === "ollama" ? `${settings.modelSelection === "automatic" ? "Automatic" : "Manual"} model selection` : selectedModel(settings)}</small><span className="mini-chip"><ShieldCheck size={12} /> {isLocalProvider(settings.aiProvider)?"Local document advisor":"External API · approval required"}</span></div></section>
    <div className="hub-columns"><section className="hub-panel"><div className="hub-panel-head"><div><span className="eyebrow">KEEP THE MOMENTUM</span><h2>Recent projects</h2></div><button className="text-button" onClick={() => onNavigate("projects")}>View all <ArrowUpRight size={14} /></button></div>
      {projects.length ? projects.slice(0,4).map(p => <button className="hub-row" key={p.id} onClick={() => onOpen("project",p.id)}><span className="row-avatar">{(p.acronym || p.applicantName).slice(0,2).toUpperCase()}</span><span><strong>{p.acronym || p.title}</strong><small>{p.applicantName} · {p.documentCount} documents</small></span><span className="inline-status">{p.status.replaceAll("_"," ")}</span></button>) : <div className="hub-empty"><FolderKanban size={27} /><h3>Your next proposal starts here</h3><p>Create a project, collect documents, and bring the right grant guidance together.</p><button className="secondary-button" onClick={() => onNavigate("projects")}>Create a project <ArrowUpRight size={14} /></button></div>}
    </section><section className="hub-panel"><div className="hub-panel-head"><div><span className="eyebrow">BUILD YOUR KNOWLEDGE</span><h2>Grant libraries</h2></div><button className="text-button" onClick={() => onNavigate("grants")}>View all <ArrowUpRight size={14} /></button></div>
      {grants.length ? grants.slice(0,4).map(g => <button className="hub-row" key={g.id} onClick={() => onOpen("grant",g.id)}><span className="row-avatar library-avatar"><LibraryBig size={19} /></span><span><strong>{g.name}</strong><small>{g.programme || g.funder || "Grant guidance"}</small></span><small>{g.documentCount} files</small></button>) : <div className="hub-empty"><LibraryBig size={27} /><h3>A home for every funding call</h3><p>Build a reusable library of rules, criteria, templates and working notes.</p><button className="secondary-button" onClick={() => onNavigate("grants")}>Create a library <ArrowUpRight size={14} /></button></div>}
    </section></div>
    <div className="mission-footer"><ShieldCheck size={14} /> Documents and saved analyses live on this Mac.<button onClick={() => onNavigate("help")}>Explore features & privacy <ArrowUpRight size={13} /></button></div>
  </main>;
}

export function DeadlinesPage({ onOpen }: { onOpen: (kind: "grant" | "project", id: string) => void }) {
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [grants, setGrants] = useState<GrantSummary[]>([]);
  const [error, setError] = useState("");
  const [showPast, setShowPast] = useState(false);
  useEffect(() => { Promise.all([listProjects(),listGrants()]).then(([p,g]) => { setProjects(p); setGrants(g); }).catch(e => setError(errorMessage(e))); }, []);
  const today = new Date(); today.setHours(0,0,0,0);
  const entries = [
    ...projects.filter(p => !["archived","submitted","awarded","declined"].includes(p.status)).flatMap(p =>
      [{ date:p.deadline, type:"Funder deadline" },{ date:p.internalDeadline, type:"Internal review" }].filter(d => d.date).map(d => ({...d, title:p.acronym || p.title, subtitle:p.applicantName, id:p.id, kind:"project" as const}))),
    ...grants.filter(g => g.deadline).map(g => ({date:g.deadline,type:"Grant call deadline",title:g.name,subtitle:g.programme || g.funder || "Grant library",id:g.id,kind:"grant" as const})),
  ].filter(d => !Number.isNaN(new Date(`${d.date}T00:00:00`).getTime())).sort((a,b) => a.date!.localeCompare(b.date!));
  const visible = entries.filter(d => showPast || new Date(`${d.date}T00:00:00`) >= today);
  return <main className="page"><div className="eyebrow">MAKE ROOM FOR GREAT WORK</div><div className="page-title-row"><div><h1>Deadlines & milestones</h1><p className="page-lead">Your funder and internal review dates, together in one place.</p></div><label className="past-toggle"><input type="checkbox" checked={showPast} onChange={e => setShowPast(e.target.checked)} /> Include past dates</label></div>
    {error && <div className="workspace-notice">{error}</div>}
    <div className="deadline-list">{visible.length ? visible.map((d,i) => {
      const date = new Date(`${d.date}T00:00:00`); const days = Math.ceil((date.getTime()-today.getTime())/86400000);
      return <button key={`${d.id}-${i}`} className="deadline-card" onClick={() => onOpen(d.kind,d.id)}><div className="calendar-tile"><strong>{date.getDate()}</strong><span>{date.toLocaleDateString(undefined,{month:"short"})}</span></div><div><span className="eyebrow">{d.type} · {date.getFullYear()}</span><h3>{d.title}</h3><p>{d.subtitle}</p></div><span className={`deadline-distance ${days <= 7 ? "urgent" : ""}`}>{days < 0 ? `${-days} days ago` : days === 0 ? "Today" : `In ${days} days`}</span><ArrowUpRight size={18} /></button>;
    }) : <div className="hub-empty"><CalendarDays size={32} /><h3>No upcoming deadlines</h3><p>Add funder and internal dates when creating a project or library.</p></div>}</div>
  </main>;
}

export function SearchDialog({ onClose, onOpen }: { onClose: () => void; onOpen: (kind: "grant" | "project", id: string) => void }) {
  const [query,setQuery] = useState(""); const [results,setResults] = useState<SearchResult[]>([]); const [error,setError] = useState(""); const [busy,setBusy] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => { input.current?.focus(); }, []);
  useEffect(() => {
    let live = true; setResults([]);
    if (query.trim().length < 2) { setBusy(false); return; }
    setBusy(true);
    const timer = window.setTimeout(() => { searchWorkspace(query).then(r => { if(live) { setResults(r); setError(""); } }).catch(e => { if(live) setError(errorMessage(e)); }).finally(() => { if(live) setBusy(false); }); }, 220);
    return () => { live = false; window.clearTimeout(timer); };
  },[query]);
  return <div className="modal-backdrop" onMouseDown={e => { if(e.target===e.currentTarget) onClose(); }}><section className="modal search-modal" role="dialog" aria-modal="true" aria-label="Search GrantOrbit" onKeyDown={e => { if(e.key==="Escape") onClose(); }}>
    <div className="search-input-row"><Search size={20}/><input aria-label="Search your workspace" ref={input} value={query} onChange={e=>setQuery(e.target.value)} placeholder="Find grants, applicants, documents, analyses…"/><button className="icon-button" aria-label="Close search" onClick={onClose}><X size={18}/></button></div>
    <p className="search-hint">{busy ? "Searching your Mac…" : query.length < 2 ? "Type at least two characters. All searches stay local." : `${results.length} results${results.length === 60 ? " · refine your query for more" : ""}`}</p>
    {error && <div role="alert">{error}</div>}
    <div className="search-results">{results.map((r,i)=><button key={`${r.id}-${i}`} onClick={()=>{onOpen(r.ownerType,r.ownerId);onClose();}}><span className="inline-status">{r.kind}</span><strong>{r.title}</strong><small>{r.excerpt}</small><ArrowUpRight size={15}/></button>)}</div>
  </section></div>;
}

export function HelpPage() {
  const groups = [
    {title:"Choose your local model",text:"Keep Ollama or choose Other local server in setup or Settings. Connect LM Studio, llama.cpp, Jan or another OpenAI-compatible server on this computer, discover models or enter an identifier, test it and optionally save a server token in Keychain. All Copilots use the saved selection. Load models in the server and keep cloud forwarding and server-side tools disabled.",status:"Available"},
    {title:"Discover official funding",text:"Search the separate public funding catalogue, sync Grants.gov and EU topics, inspect source coverage, save a research profile and receive in-app alerts. Ask the database-grounded Copilot or request an unofficial translation. Discover Funding shows open application calls with remaining deadlines, sorted by the next cutoff. Closed and future-opening calls are excluded from browsing. Filter deadlines within the next 1–12 months. Import a call document, review a matching Grants.gov or exact EU record, then remember it for future source syncs. Choose from 13 research areas and 184 specialties, combine fields or enter custom research terms. Worldwide filters cover 250 countries and territories and all seven continents; actual collection remains limited to verified sources. Matches are preliminary and do not certify eligibility.",status:"Available"},
    {title:"Project Copilot",text:"Open Proposal Projects → your project → Copilot. Compare prepared proposal text with project-linked Discovery calls and selected grant-library guidelines. Discovery call selections are saved locally; link each call explicitly to the project. Ask about compliance, gaps or revisions and inspect saved evidence. Full guidelines must be uploaded; selected excerpts cannot establish complete compliance.",status:"Available"},
    {title:"Organise your work",text:"Grant libraries, separate applicant workspaces, categories, file import, pasted notes, document versions, active source controls, deadlines and project status.",status:"Available"},
    {title:"Ask & review locally",text:"Document Q&A, summaries, preliminary proposal reviews, compliance checklists and gap analyses through Ollama. Automatic task-based model selection, source excerpts, saved analysis history and Markdown export.",status:"Available"},
    {title:"Find what matters",text:"Local search across names, applicants, document text and saved analyses. Dashboard totals, recent work and upcoming deadlines.",status:"Available"},
    {title:"Control your workspace",text:"Light, dark and system themes; manual model override; configurable model size limit; local storage settings; API credential storage in macOS Keychain. Other local OpenAI-compatible servers are selectable in Settings, including LM Studio, llama.cpp and Jan, with model discovery, manual identifiers and endpoint-scoped optional tokens.",status:"Available"},
    {title:"Word, PDF & Excel workspace",text:"Import DOCX, text-based PDF and XLSX. Edit Word working copies with formatting, tables, images and page setup; use spreadsheet formulas, filters, sorting and validation. Save versions and export DOCX, XLSX or PDF. Advanced Office features and exact layout round trips are not supported.",status:"Available"},
    {title:"Your own API",text:"Use OpenAI, Anthropic, Gemini or an HTTPS OpenAI-compatible API with your own Keychain-stored key. Accept the privacy notice and approve sending excerpts for each analysis. Ollama automatic selection remains available.",status:"Available"},
    {title:"Advanced document understanding",text:"Scanned-PDF OCR, web importing, semantic embedding indexes and whole-document coverage are still pending. PDF editing uses extracted text; complex Word layout and advanced Excel features may be simplified.",status:"Planned"},
    {title:"Backup & restore",text:"Settings can create verified backups in local/external folders, installed cloud-sync folders and mounted network shares. Restore validates all files and saves a local recovery copy before replacing active data. Keys and downloaded AI models are excluded. Cloud upload is managed by your provider.",status:"Available"},
    {title:"Advanced grant operations",text:"Formal scoring, tracked document comparison, editable grant/project metadata, scheduled automatic backups and collaboration are still pending. Spreadsheets support general budget calculations; funder-specific budget validation is not yet implemented.",status:"Planned"},
  ];
  return <main className="page"><div className="eyebrow">BUILT AROUND YOUR PRACTICE</div><h1>Your GrantOrbit guide</h1><p className="page-lead">Start with a library. Create a project. Select its grant sources. Ask the advisor.</p><div className="feature-catalog">{groups.map(g=><article key={g.title}><span className={`inline-status ${g.status==="Available"?"available":""}`}>{g.status==="Available"&&<Check size={13}/>} {g.status}</span><h2>{g.title}</h2><p>{g.text}</p></article>)}</div><section className="privacy-guide"><ShieldCheck size={25}/><div><h2>Your information stays in your control</h2><p>Choose Ollama for processing on your Mac or explicitly select your own API. API use sends your question and approved excerpts to your chosen provider and requires acceptance of the information-leakage disclaimer. Keys are saved in macOS Keychain. There is no automatic provider fallback or background telemetry.</p><p>AI findings are preliminary. Inspect the saved excerpts and verify them against complete source documents. Automatic Ollama selection uses capability and size heuristics, not a guarantee of accuracy.</p></div></section></main>;
}
