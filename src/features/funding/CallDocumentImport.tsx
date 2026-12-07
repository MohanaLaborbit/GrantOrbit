import {useRef,useState} from "react";
import {fundingAction,fundingNative,countryName,isOpenFundingCall,localFundingDate,nextApplicationDeadline,type Opportunity} from "../../lib/funding";
import {suggestCallQuery} from "../../lib/callDocument";
import {errorMessage} from "../../lib/native";
import "../../styles/funding.css";

export interface CallDocumentSeed {name:string;text:string}
interface SearchResult {candidates:Opportunity[];total:number;message:string}
export function CallDocumentImport({seed,onSaved}:{seed?:CallDocumentSeed;onSaved?:()=>Promise<unknown>|void}){
  const [name,setName]=useState(seed?.name??"");
  const [query,setQuery]=useState(()=>suggestCallQuery(seed?.text??"",seed?.name??""));
  const [source,setSource]=useState(seed?.text.includes("grants.gov")?"grants-gov":"eu-sedia");
  const [result,setResult]=useState<SearchResult|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState(""),[notice,setNotice]=useState("");
  const [remembered,setRemembered]=useState<string[]>([]);
  const input=useRef<HTMLInputElement>(null);
  async function read(file:File){
    setBusy(true);setError("");setNotice("");setResult(null);
    try{
      if(file.size>30*1024*1024)throw new Error("Choose a call document up to 30 MB.");
      const extension=file.name.split(".").pop()?.toLowerCase();
      let text:string;
      if(extension==="pdf"||extension==="docx")text=(await (await import("../../lib/officeImport")).prepareOfficeText(file))??"";
      else if(extension==="txt"||extension==="md")text=await file.text();
      else throw new Error("Choose a PDF, Word (.docx), text or Markdown call document.");
      if(!text.trim())throw new Error("No readable text found. Run OCR on scanned PDFs, or enter the public call identifier below.");
      setName(file.name);setQuery(suggestCallQuery(text.slice(0,200000),file.name));
      setSource(/grants\.gov/i.test(text)?"grants-gov":"eu-sedia");
      setNotice("Read locally. Review the suggested public search query and choose the official source.");
    }catch(e){setError(errorMessage(e));}finally{setBusy(false);if(input.current)input.current.value="";}
  }
  async function search(){
    setBusy(true);setError("");setNotice("");setResult(null);
    try{setResult(await fundingAction<SearchResult>("funding_find_call",{sourceId:source,query}));}
    catch(e){setError(errorMessage(e));}finally{setBusy(false);}
  }
  async function remember(id:string){
    setBusy(true);setError("");
    try{await fundingAction<Opportunity>("funding_remember_call",{id});setRemembered(ids=>[...ids,id]);setNotice("Open call remembered in Discover Funding and included in future source syncs. Clear research, country or deadline filters if needed. If the official source supplies no deadline, enable Include source-listed open calls without a deadline to see it.");await onSaved?.();}
    catch(e){setError(errorMessage(e));}finally{setBusy(false);}
  }
  const candidates=result?.candidates.filter(g=>isOpenFundingCall(g,localFundingDate(),true))??[];
  return <section className="hub-panel funding-form call-import" aria-label="Find a grant call from a document">
    <h2>Find a call from a document</h2>
    <p>Upload an official call document, then review a title or identifier to search online. Confirm the matching official record to add it to Discover Funding and remember it for future syncs.</p>
    <div className="funding-actions"><button className="secondary-button" disabled={busy} onClick={()=>input.current?.click()}>Choose call document</button><input ref={input} hidden type="file" accept=".pdf,.docx,.txt,.md" onChange={e=>{const file=e.target.files?.[0];if(file)void read(file);}}/>{name&&<span>Local document: {name}</span>}</div>
    <label>Official source<select value={source} disabled={busy} onChange={e=>{setSource(e.target.value);setResult(null);}}><option value="eu-sedia">EU Funding & Tenders</option><option value="grants-gov">Grants.gov (United States)</option></select></label>
    <p className="funding-muted">{source==="eu-sedia"?"EU lookup requires the exact topic identifier or full official title. Partial titles are not supported.":"Grants.gov supports public call numbers, numeric detail IDs and title keywords."}</p>
    <label>Public call title or identifier to send<input maxLength={200} value={query} disabled={busy} onChange={e=>{setQuery(e.target.value);setResult(null);}} placeholder="Review a call identifier or short title…"/></label>
    <p className="funding-muted">Only this short query is sent to the selected official API when you click Find online. Document contents stay on this Mac. No paid AI or model training is used. Remembering a verified call expands your local catalogue; it does not authorize new web collectors.</p>
    <button className="primary-button" disabled={busy||!fundingNative()||query.trim().length<3} onClick={()=>void search()}>{busy?"Working…":"Find online"}</button>
    {error&&<p role="alert">{error}</p>}{notice&&<p role="status">{notice}</p>}
    {result&&<div><p>{candidates.length} currently open calls shown from {result.total} official matches (up to 20 results checked). {result.message}</p>{!candidates.length&&<p>No currently open application call found in these results. Closed, expired, project-result and future-opening records are excluded. Try the exact identifier or full official title. Calls outside these two integrations cannot yet be imported automatically. Your document has not been added as a grant or used to invent one.</p>}{candidates.map(g=><article className="funding-import-candidate" key={g.id}><h3>{g.title}</h3><p>{g.externalId} · {g.funder} · {countryName(g.country)} · {g.status}</p><p>Opening: {g.opens??"Not supplied"} · Next application deadline: {nextApplicationDeadline(g)??"Not supplied — verify with the funder"}</p>{(g.deadlines?.length??0)>1&&<p>All source cutoffs: {g.deadlines!.join(", ")}</p>}<p className="funding-muted">Fetched {new Date(g.verifiedAt).toLocaleString()}</p><div className="funding-actions"><button className="text-button" disabled={busy} onClick={()=>{void fundingAction("funding_open_link",{kind:"import_candidate",id:g.id}).catch(e=>setError(errorMessage(e)));}}>Review official online call</button><button className="secondary-button" disabled={busy||remembered.includes(g.id)} onClick={()=>void remember(g.id)}>{remembered.includes(g.id)?"Remembered":"Confirm match & remember call"}</button></div></article>)}</div>}
    <p className="funding-muted">PDFs need readable text; scanned PDFs require OCR. Word (.docx), text and Markdown are supported. Calls are deduplicated by official URL. Up to 200 calls can be remembered locally; source sync rotates checks across 20 remembered calls per run.</p>
  </section>;
}
