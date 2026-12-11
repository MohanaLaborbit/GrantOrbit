import {isLocalProvider,providerLabel} from "../../lib/aiProvider";
import { useEffect, useState } from "react";
import { ArrowUpRight, BookOpen, Download, History, LoaderCircle, Sparkles } from "lucide-react";
import { errorMessage, exportOfficeFile, exportSavedAnalysis, getSettings, listAnalyses, previewModelRoute, runAdvisor } from "../../lib/native";
import type { AdvisorTask, Analysis, ModelRoute,AppSettings } from "../../lib/types";

const tasks: { id: AdvisorTask; label: string; prompt: string }[] = [
  { id: "question", label: "Ask a question", prompt: "What should I know about the eligibility requirements?" },
  { id: "summary", label: "Summarise", prompt: "Summarise the key points, requirements and deadlines in these sources." },
  { id: "review", label: "Proposal review", prompt: "Review the proposal against the selected grant guidance. Identify strengths, weaknesses and priority revisions." },
  { id: "compliance", label: "Compliance check", prompt: "Check eligibility, mandatory sections, attachments and budget requirements against the proposal excerpts." },
  { id: "gap", label: "Gap analysis", prompt: "Compare the selected requirements with the proposal. Prioritise gaps and explain the evidence needed." },
];

export function AdvisorPanel({ ownerType, ownerId, projectCopilot=false,ready=true,sourceRevision="",onBusyChange }: { ownerType: "grant" | "project"; ownerId: string;projectCopilot?:boolean;ready?:boolean;sourceRevision?:string;onBusyChange?:(busy:boolean)=>void }) {
  const [task, setTask] = useState<AdvisorTask>(projectCopilot?"compliance":"question");
  const [question, setQuestion] = useState(projectCopilot?"Does my proposal meet the grant-call guidelines? Compare each evidenced requirement with the proposal. Cite both sources, identify gaps and next actions, and state which rules or proposal sections cannot be verified from the supplied excerpts.":"");
  const [busy, setBusy] = useState(false);
  const [route, setRoute] = useState<ModelRoute | null>(null);
  const [settings,setSettings]=useState<AppSettings|null>(null);
  const [approved,setApproved]=useState(false);
  const cloud=!!settings && !isLocalProvider(settings.aiProvider);
  useEffect(()=>{getSettings().then(setSettings).catch(e=>setError(errorMessage(e)));},[]);
  const [items, setItems] = useState<Analysis[]>([]);
  const [active, setActive] = useState<Analysis | null>(null);
  const [error, setError] = useState("");
  const [elapsed, setElapsed] = useState(0);
  const [exportNotice, setExportNotice] = useState("");
  useEffect(()=>{onBusyChange?.(busy);},[busy,onBusyChange]);
  useEffect(()=>{setApproved(false);},[question,task,sourceRevision,settings?.aiProvider,settings?.cloudApiBaseUrl,settings?.cloudModel]);
  const [reportFormat,setReportFormat]=useState("docx");
  async function exportAnalysis(item: Analysis) {
    try {
      if(reportFormat==="md"){setExportNotice(`Report saved to ${await exportSavedAnalysis(ownerType, ownerId, item.id)}`);return;}
      const {wordBytes,wordPdf,defaultPage}=await import("../../lib/wordFiles");
      const text=`${item.question}\n\nModel: ${item.model}\nCreated: ${item.createdAt}\n\n${item.answer}\n\nSource excerpts supplied to the model\n\n${item.evidence.map((s,i)=>`[${i+1}] ${s.title} — version ${s.version}, excerpt ${s.ordinal+1}\n${s.content}`).join("\n\n")}\n\nPreliminary AI assessment. Verify against the complete original sources.`;
      const state={document:{type:"doc",content:text.split(/\n/).map(line=>({type:"paragraph",content:line?[{type:"text",text:line}]:[]}))},page:defaultPage};
      const bytes=await (reportFormat==="pdf"?wordPdf(state):wordBytes(state));
      setExportNotice(`Report saved to ${await exportOfficeFile(`GrantOrbit-${item.task}.${reportFormat}`,bytes)}`);
    }
    catch (e) { setError(errorMessage(e)); }
  }
  useEffect(() => {
    let live = true;
    listAnalyses(ownerType, ownerId).then(result => { if (live) { setItems(result); setActive(result[0] ?? null); } }).catch(e => { if (live) setError(errorMessage(e)); });
    return () => { live = false; };
  }, [ownerType, ownerId]);
  useEffect(() => {
    let live = true; setRoute(null);
    previewModelRoute(task).then(result => { if (live) setRoute(result); }).catch(() => {});
    return () => { live = false; };
  }, [task]);
  useEffect(() => {
    if (!busy) return;
    const timer = window.setInterval(() => setElapsed(e => e + 1), 1000);
    return () => window.clearInterval(timer);
  }, [busy]);
  async function submit() {
    if (!question.trim() || busy || !ready) return;
    setBusy(true); setElapsed(0); setError("");
    try {
      const result = await runAdvisor(ownerType, ownerId, task, question, approved, settings?.aiProvider,settings?.cloudApiBaseUrl);
      setItems(current => [result, ...current]); setActive(result); setQuestion("");
    } catch (e) { setError(errorMessage(e)); }
    finally { setBusy(false); setApproved(false); }
  }
  return <section className="advisor-panel" aria-label={projectCopilot?"Project Copilot questions":"Local AI advisor"}>
    <div className="advisor-intro"><span className="glow-icon"><Sparkles size={22} /></span><div><span className="eyebrow">YOUR GRANT THINKING PARTNER</span><h2>{projectCopilot?"Project Copilot — proposal vs grant call":"Turn your sources into insight."}</h2><p>{projectCopilot?"Ask whether your proposal addresses the call requirements. Compare evidence, find gaps and save suggested revisions with the source excerpts.":"Ask, summarise, or review. Every answer and source excerpt is saved in this workspace."}</p></div><span className="local-badge">{cloud?`${settings?.aiProvider} · API`:`${settings?providerLabel(settings.aiProvider):"Local AI"} · local`}</span></div>
    <div className="task-tabs" role="group" aria-label="Advisor task">{tasks.filter(t => ownerType === "project" || ["question", "summary"].includes(t.id)).map(t => <button key={t.id} aria-pressed={task === t.id} className={task === t.id ? "selected" : ""} disabled={busy} onClick={() => { setTask(t.id); setQuestion(t.prompt); }}>{t.label}</button>)}</div>
    <div className="advisor-composer">
      <label className="sr-only" htmlFor={`question-${ownerId}`}>Your question or review instructions</label>
      <textarea id={`question-${ownerId}`} value={question} maxLength={1000} onChange={e => setQuestion(e.target.value)} rows={3} placeholder="Ask about your documents, or choose a task above…" disabled={busy} />
      <div className="composer-footer"><span>{route ? <><Sparkles size={13} /> {route.model}</> : "Model selected when you run the task"}</span><button className="primary-button" disabled={busy || !ready || !question.trim() || !settings || (cloud&&!approved)} onClick={() => void submit()}>{busy ? <><LoaderCircle size={16} className="spin" /> Analysing · {elapsed}s</> : <>{projectCopilot?"Ask project Copilot":cloud?"Send to my API":"Run locally"} <ArrowUpRight size={16} /></>}</button></div>
    </div>
    {route && <details className="routing-explanation"><summary>Why this model?</summary><p>{route.reason}</p></details>}
    {cloud&&<label className="cloud-send-consent"><input type="checkbox" checked={approved} disabled={busy} onChange={e=>setApproved(e.target.checked)}/><span>I approve sending this question and up to eight selected excerpts, including document titles and version details, from this workspace, its linked grant libraries and explicitly linked public call metadata to <strong>{settings?.aiProvider}{settings?.aiProvider==="openai-compatible"?` (${settings.cloudApiBaseUrl})`:""}</strong>. This may include confidential proposal information. I accept information-leakage risks under the API privacy notice and any provider charges.</span></label>}
    {busy && <p className="feature-note" role="status">{cloud?"Your selected API provider is processing the approved excerpts.":"Your selected local model server is processing excerpts on this computer."} Keep the app open until the answer is saved.</p>}
    {error && <div className="workspace-notice" role="alert">{error}</div>}
    {exportNotice && <p className="workspace-notice" role="status">{exportNotice}</p>}
    {items.length>0&&<label className="report-format">Report export format <select value={reportFormat} onChange={e=>setReportFormat(e.target.value)}><option value="docx">Word (.docx)</option><option value="pdf">PDF (.pdf)</option><option value="md">Markdown (.md)</option></select></label>}
    <p className="feature-note">Uses up to eight keyword-ranked excerpts from active, latest document versions, explicitly selected grant libraries and project-linked call metadata. This is a preliminary assessment; verify source coverage and AI citations before relying on findings.</p>
    {items.length > 0 && <div className="analysis-layout"><aside className="analysis-history"><h3><History size={15} /> Saved analyses</h3>{items.map(item => <button key={item.id} onClick={() => setActive(item)} className={active?.id === item.id ? "selected" : ""}><strong>{item.question}</strong><small>{item.createdAt.slice(0, 10)} · {tasks.find(t => t.id === item.task)?.label}</small></button>)}</aside>
      {active && <article className="analysis-result"><div className="analysis-result-head"><div><span className="eyebrow">{active.model}</span><h3>{active.question}</h3></div><button className="secondary-button" onClick={() => exportAnalysis(active)}><Download size={14} /> Export</button></div><div className="answer-text">{active.answer}</div><details className="evidence-list"><summary><BookOpen size={15} /> Inspect {active.evidence.length} source excerpts</summary>{active.evidence.map((source, i) => <section key={`${source.documentId}-${source.ordinal}`}><h4>[{i + 1}] {source.title}</h4><small>{source.kind}{source.kind==="Official call metadata"?" · partial public record":` · version ${source.version} · excerpt ${source.ordinal+1}`}</small><p>{source.content}</p></section>)}</details><small className="feature-note">{active.routingReason}</small></article>}
    </div>}
  </section>;
}

