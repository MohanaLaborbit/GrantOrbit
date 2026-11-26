import {lazy,Suspense,useEffect,useState} from "react";
import {createPortal} from "react-dom";
import {getEditorDraft,readDocumentFile,errorMessage} from "../../lib/native";
import {importPdf,importWord,textHtml} from "../../lib/officeImport";
import type {DocumentSummary,EditorDraft} from "../../lib/types";
import type {IWorkbookData} from "@univerjs/core";
import "../../styles/office.css";
const WordEditor=lazy(()=>import("./WordEditor").then(m=>({default:m.WordEditor})));
const SheetEditor=lazy(()=>import("./SheetEditor").then(m=>({default:m.SheetEditor})));

export function OfficeEditor({item,onClose,onSaved}:{item:DocumentSummary;onClose:()=>void;onSaved:()=>void}){
  const [loaded,setLoaded]=useState<{kind:"word"|"sheet";draft:EditorDraft|null;html:string;workbook:Partial<IWorkbookData>;note:string}|null>(null);const [error,setError]=useState("");
  useEffect(()=>{let live=true;(async()=>{
    const draft=await getEditorDraft(item.id);if(draft){const saved=JSON.parse(draft.contentJson);if(live)setLoaded({kind:draft.kind,draft,html:"",workbook:saved.workbook??{},note:"Your saved working copy is ready. Original uploads are retained."});return;}
    const bytes=await readDocumentFile(item.id);const ext=item.documentType.toLowerCase();let html="",workbook:Partial<IWorkbookData>={},note="";const kind=ext==="xlsx"?"sheet":"word";
    if(ext==="xlsx")workbook=await (await import("../../lib/sheetFiles")).readWorkbook(bytes,item.title);
    else if(ext==="docx"){const imported=await importWord(bytes);html=imported.html;note=`Word import creates an editable working copy. Complex layouts, tracked changes, comments, floating objects, footnotes and fields may be simplified. Original upload is retained.${imported.warnings.length?` Import notes: ${imported.warnings.slice(0,3).join("; ")}`:""}`;}
    else if(ext==="pdf"){html=textHtml(await importPdf(bytes));note="PDF text was extracted into a Word working copy. Original PDF layout, images and scanned content are not converted. Review the text and formatting before export.";}
    else {html=textHtml(new TextDecoder().decode(bytes));note="Text is ready to format and export as Word or PDF.";}
    if(live)setLoaded({kind,draft,html,workbook,note});
  })().catch(e=>{if(live)setError(errorMessage(e));});return()=>{live=false;};},[item.id]);
  return createPortal(<div className="office-overlay"><Suspense fallback={<div className="office-loading">Opening editor…</div>}>{error?<section className="office-loading"><h2>Could not open this document</h2><p>{error}</p><button className="secondary-button" onClick={onClose}>Back to documents</button></section>:loaded?(loaded.kind==="word"?<WordEditor title={item.title} initial={loaded.html} draft={loaded.draft} documentId={item.id} onSaved={onSaved} onClose={onClose} importNote={loaded.note}/>:<SheetEditor title={item.title} initial={loaded.workbook} draft={loaded.draft} documentId={item.id} onSaved={onSaved} onClose={onClose}/>):<div className="office-loading">Preparing your local document…<button className="secondary-button" onClick={onClose}>Cancel</button></div>}</Suspense></div>,document.body);
}
