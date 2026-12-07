import {useEffect,useState,useRef} from "react";
import {AdvisorPanel} from "./AdvisorPanel";
import {fundingCatalogue,type Catalogue} from "../../lib/funding";
import {errorMessage,getProjectFundingCalls,setProjectFundingCalls,getSelectedGrants,listDocuments,listGrants} from "../../lib/native";
import type {DocumentSummary} from "../../lib/types";
const readable=(d:DocumentSummary)=>d.isActive&&d.extractionStatus==="ready"&&d.chunkCount>0;

export function ProjectCopilot({projectId,grantRevision,onDocuments}:{projectId:string;grantRevision:string;onDocuments:()=>void}){
  const [catalogue,setCatalogue]=useState<Catalogue|null>(null),[linked,setLinked]=useState<string[]>([]);
  const [proposal,setProposal]=useState<DocumentSummary[]>([]),[guidance,setGuidance]=useState<DocumentSummary[]>([]);
  const [libraryNames,setLibraryNames]=useState<string[]>([]);
  const [loading,setLoading]=useState(true),[saving,setSaving]=useState(false),[reviewBusy,setReviewBusy]=useState(false),[error,setError]=useState("");
  const generation=useRef(0);
  async function load(){
    const request=++generation.current;
    setLoading(true);setError("");
    try{
      const [data,ids,documents,grantIds,grants]=await Promise.all([fundingCatalogue(),getProjectFundingCalls(projectId),listDocuments("project",projectId),getSelectedGrants(projectId),listGrants()]);
      const grantDocuments=(await Promise.all(grantIds.map(id=>listDocuments("grant",id)))).flat();
      if(request!==generation.current)return;
      setCatalogue(data);setLinked(ids);setProposal(documents.filter(readable));setGuidance(grantDocuments.filter(readable));
      setLibraryNames(grants.filter(g=>grantIds.includes(g.id)).map(g=>g.name));
    }catch(e){if(request===generation.current)setError(errorMessage(e));}finally{if(request===generation.current)setLoading(false);}
  }
  useEffect(()=>{void load();return ()=>{generation.current++;};},[projectId,grantRevision]);
  async function toggle(id:string,checked:boolean){
    if(loading||saving||reviewBusy)return;
    const ids=checked?[...new Set([...linked,id])]:linked.filter(value=>value!==id);
    setSaving(true);setError("");
    try{await setProjectFundingCalls(projectId,ids);setLinked(ids);}catch(e){setError(errorMessage(e));}finally{setSaving(false);}
  }
  const suggested=catalogue?.copilotSelection??[];
  const candidates=catalogue?.opportunities.filter(g=>linked.includes(g.id)||suggested.includes(g.id))??[];
  const missing=linked.some(id=>!catalogue?.opportunities.some(g=>g.id===id));
  const ready=!loading&&!saving&&!missing&&proposal.length>0&&(guidance.length>0||linked.length>0);
  const revision=[projectId,grantRevision,...linked,...guidance.map(d=>`${d.id}:${d.versionNumber}`),...proposal.map(d=>`${d.id}:${d.versionNumber}`)].join("|");
  return <section className="project-copilot" aria-label="Project Copilot">
    <section className="hub-panel project-copilot-sources">
      <h2>Proposal and grant-call sources</h2>
      <p>Use this project’s proposal documents with its explicitly linked calls and grant libraries. Calls selected in Discover Funding are suggestions below; tick a call to link it to this project.</p>
      <div className="funding-actions"><button className="secondary-button" disabled={loading||saving||reviewBusy} onClick={()=>void load()}>Refresh sources</button><button className="text-button" disabled={reviewBusy} onClick={onDocuments}>Add or inspect proposal documents</button></div>
      {loading&&<p role="status">Loading this project’s sources…</p>}
      {error&&<p className="workspace-notice" role="alert">{error}</p>}
      <p><strong>{proposal.length} prepared project document(s)</strong> · {guidance.length} prepared grant-guidance document(s)</p>
      {proposal.length>0&&<details><summary>Prepared proposal and supporting documents</summary><ul>{proposal.map(d=><li key={d.id}>{d.title} · version {d.versionNumber}</li>)}</ul></details>}
      {libraryNames.length>0&&<p>Selected grant libraries: {libraryNames.join(", ")}. Change these in Knowledge sources.</p>}
      <h3>Calls from Discover Funding</h3>
      {!candidates.length&&<p>Select “Use in Copilot” on a call in Discover Funding, then return and refresh sources. You can also use prepared guidance from the grant libraries selected for this project.</p>}
      {candidates.map(g=><label className="source-choice" key={g.id}><input type="checkbox" checked={linked.includes(g.id)} disabled={loading||saving||reviewBusy||(!linked.includes(g.id)&&linked.length>=5)} onChange={e=>void toggle(g.id,e.target.checked)}/><span><strong>Use this call for this project: {g.title}</strong><small>{g.externalId} · {g.status} · fetched {new Date(g.verifiedAt).toLocaleString()}</small></span></label>)}
      {missing&&<p role="alert">A linked call is missing from the catalogue. Refresh sources before reviewing.</p>}
      {!loading&&!ready&&<p className="workspace-notice">Add prepared proposal text and link a call above or select a grant library with prepared guidance. Scanned PDFs need OCR before they can be used.</p>}
      <p className="feature-note">Call metadata does not contain every guideline. For a useful compliance comparison, upload the complete official call and applicant guide to a Grant Library, and select that library in this project’s Knowledge sources. Other applicants’ projects and unselected grant libraries are excluded.</p>
    </section>
    <AdvisorPanel key={projectId} ownerType="project" ownerId={projectId} projectCopilot ready={ready} sourceRevision={revision} onBusyChange={setReviewBusy}/>
  </section>;
}
