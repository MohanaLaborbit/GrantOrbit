import {useEffect,useRef,useState} from "react";
import {createUniver,LocaleType,mergeLocales,type IWorkbookData} from "@univerjs/presets";
import {UniverSheetsCorePreset} from "@univerjs/preset-sheets-core";
import CoreEn from "@univerjs/preset-sheets-core/locales/en-US";
import {UniverSheetsFilterPreset} from "@univerjs/preset-sheets-filter";
import FilterEn from "@univerjs/preset-sheets-filter/locales/en-US";
import {UniverSheetsSortPreset} from "@univerjs/preset-sheets-sort";
import SortEn from "@univerjs/preset-sheets-sort/locales/en-US";
import {UniverSheetsDataValidationPreset} from "@univerjs/preset-sheets-data-validation";
import ValidationEn from "@univerjs/preset-sheets-data-validation/locales/en-US";
import {UniverSheetsConditionalFormattingPreset} from "@univerjs/preset-sheets-conditional-formatting";
import ConditionalEn from "@univerjs/preset-sheets-conditional-formatting/locales/en-US";
import {UniverSheetsFindReplacePreset} from "@univerjs/preset-sheets-find-replace";
import FindEn from "@univerjs/preset-sheets-find-replace/locales/en-US";
import "@univerjs/preset-sheets-core/lib/index.css";
import "@univerjs/preset-sheets-filter/lib/index.css";
import "@univerjs/preset-sheets-sort/lib/index.css";
import "@univerjs/preset-sheets-data-validation/lib/index.css";
import "@univerjs/preset-sheets-conditional-formatting/lib/index.css";
import "@univerjs/preset-sheets-find-replace/lib/index.css";
import {Download,Save,X} from "lucide-react";
import {cellText,workbookText,writeWorkbook} from "../../lib/sheetFiles";
import {pdfBytes} from "../../lib/wordFiles";
import {errorMessage,exportOfficeFile,saveEditorDraft} from "../../lib/native";
import type {EditorDraft} from "../../lib/types";
import type {Content} from "pdfmake/interfaces";

export function SheetEditor({title,initial,draft,documentId,onSaved,onClose}:{title:string;initial:Partial<IWorkbookData>;draft:EditorDraft|null;documentId:string;onSaved:()=>void;onClose:()=>void}){
  const container=useRef<HTMLDivElement>(null);const workbook=useRef<ReturnType<ReturnType<typeof createUniver>["univerAPI"]["createWorkbook"]>|null>(null);
  const target=useRef({id:draft?.documentId??documentId,revision:draft?.revision??0});const saving=useRef(false);const dirtyRef=useRef(false);const generation=useRef(0);
  const [dirty,setDirty]=useState(false);const [busy,setBusy]=useState(false);const [notice,setNotice]=useState("Excel-compatible working copy. Core data, formulas, cell formatting, merges, and sheet sizes are supported. Macros, charts, pivot tables, and advanced Excel features are not imported or exported. Native editor features remain in the saved working copy.");
  const touched=useRef(false);
  useEffect(()=>{
    if(!container.current)return;
    const element=container.current;const markTouched=()=>{touched.current=true;};
    element.addEventListener("pointerdown",markTouched,true);element.addEventListener("keydown",markTouched,true);
    const {univer,univerAPI}=createUniver({locale:LocaleType.EN_US,locales:{[LocaleType.EN_US]:mergeLocales(CoreEn,FilterEn,SortEn,ValidationEn,ConditionalEn,FindEn)},presets:[UniverSheetsCorePreset({container:container.current,header:true,toolbar:true,footer:{sheetBar:true,statisticBar:true,zoomSlider:true,menus:true}}),UniverSheetsFilterPreset(),UniverSheetsSortPreset(),UniverSheetsDataValidationPreset(),UniverSheetsConditionalFormattingPreset(),UniverSheetsFindReplacePreset()]});
    workbook.current=univerAPI.createWorkbook(initial);
    const subscription=univerAPI.addEvent(univerAPI.Event.CommandExecuted,e=>{if(touched.current&&e.id.includes("mutation")&&!e.id.includes("formula-calculation")){generation.current++;dirtyRef.current=true;setDirty(true);}});
    return()=>{element.removeEventListener("pointerdown",markTouched,true);element.removeEventListener("keydown",markTouched,true);subscription.dispose();workbook.current=null;univer.dispose();};
  },[]);
  async function save(){if(!workbook.current||saving.current)return;saving.current=true;setBusy(true);const stamp=generation.current;try{const data=workbook.current.save();const bytes=await writeWorkbook(data);const result=await saveEditorDraft(target.current.id,"sheet",target.current.revision,{workbook:data},workbookText(data),bytes);target.current={id:result.documentId,revision:result.revision};if(stamp===generation.current){setDirty(false);dirtyRef.current=false;}setNotice(`Saved locally · version ${result.revision}. Excel export preserves supported cells, formulas and formatting; the full editor snapshot is retained in GrantOrbit.`);onSaved();}catch(e){setNotice(errorMessage(e));}finally{saving.current=false;setBusy(false);}}
  const saveAction=useRef(save);saveAction.current=save;
  useEffect(()=>{const timer=setInterval(()=>{if(dirtyRef.current)void saveAction.current();},10000);const keys=(e:KeyboardEvent)=>{if((e.metaKey||e.ctrlKey)&&e.key==="s"){e.preventDefault();void saveAction.current();}};window.addEventListener("keydown",keys);return()=>{clearInterval(timer);window.removeEventListener("keydown",keys);};},[]);
  async function exportFile(format:"xlsx"|"pdf"){
    if(!workbook.current)return;setBusy(true);try{const data=workbook.current.save();let bytes:Uint8Array;
      if(format==="xlsx")bytes=await writeWorkbook(data);else{
        const content:Content[]=[];
        for(const id of data.sheetOrder){const s=data.sheets[id];const rows=Object.keys(s.cellData??{}).map(Number).sort((a,b)=>a-b);if(!rows.length)continue;
          const maxCol=Math.max(...Object.values(s.cellData??{}).flatMap(r=>Object.keys(r).map(Number)))+1;
          if(maxCol>20||rows.length>2000)throw new Error("PDF export supports up to 20 populated columns and 2,000 populated rows per sheet. Export Excel for larger workbooks.");
          const body=rows.map(r=>Array.from({length:maxCol},(_,c)=>({text:s.cellData?.[r]?.[c]?cellText(s.cellData[r][c]):"",fontSize:8})));
          content.push({text:s.name??"Sheet",fontSize:16,margin:[0,0,0,12],pageBreak:content.length?"before":undefined},{table:{body,widths:Array(maxCol).fill("*")},layout:"lightHorizontalLines"});
        }
        bytes=await pdfBytes({pageSize:"A4",pageOrientation:"landscape",pageMargins:[24,30,24,30],content:content.length?content:[{text:"Empty workbook"}],footer:(n,total)=>({text:`${n} / ${total}`,alignment:"center",fontSize:8})});
      }
      setNotice(`Export saved to ${await exportOfficeFile(`${title.replace(/\.[^.]+$/,"")}.${format}`,bytes)}`);
    }catch(e){setNotice(errorMessage(e));}finally{setBusy(false);}
  }
  return <section className="office-window sheet-window" role="dialog" aria-modal="true" aria-label={`Edit ${title}`}><header className="office-header"><div><span className="eyebrow">GRANTORBIT SHEETS</span><h2>{title}</h2><small>{busy?"Saving / exporting…":dirty?"Unsaved changes · autosave every 10 seconds":"Saved working copy"}</small></div><div className="office-file-actions"><button className="primary-button" onClick={()=>void save()} disabled={busy}><Save size={15}/> Save</button><button className="secondary-button" onClick={()=>void exportFile("xlsx")} disabled={busy}><Download size={15}/> Excel</button><button className="secondary-button" onClick={()=>void exportFile("pdf")} disabled={busy}><Download size={15}/> PDF</button><button className="icon-button" aria-label="Close editor" disabled={busy} onClick={()=>{if(!dirty||window.confirm("Leave without saving recent spreadsheet edits? Choose Cancel to save first."))onClose();}}><X size={20}/></button></div></header><p className="office-notice" role="status">{notice}</p><div className="sheet-canvas" ref={container}/></section>;
}
