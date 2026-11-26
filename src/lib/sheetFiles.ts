import type { IWorkbookData,ICellData,IStyleData,IWorksheetData } from "@univerjs/core";

export function newWorkbook(name="Budget"):Partial<IWorkbookData>{return {id:crypto.randomUUID(),name,sheetOrder:["budget"],styles:{},sheets:{budget:{id:"budget",name:"Budget",rowCount:200,columnCount:26,cellData:{0:{0:{v:"Cost category"},1:{v:"Quantity"},2:{v:"Unit cost (€)"},3:{v:"Total (€)"}},1:{0:{v:"Personnel"},1:{v:12,t:2},2:{v:5000,t:2},3:{f:"=B2*C2",v:60000,t:2}},2:{0:{v:"Travel"},1:{v:4,t:2},2:{v:500,t:2},3:{f:"=B3*C3",v:2000,t:2}},3:{0:{v:"Total"},3:{f:"=SUM(D2:D3)",v:62000,t:2}}}}}};}

export async function readWorkbook(bytes:Uint8Array,name:string):Promise<Partial<IWorkbookData>>{
  const ExcelJS=(await import("exceljs")).default;const wb=new ExcelJS.Workbook();
  await wb.xlsx.load(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength) as never);
  const snapshot:Partial<IWorkbookData>={id:crypto.randomUUID(),name,styles:{},sheetOrder:[],sheets:{}};
  let count=0;
  for(const sheet of wb.worksheets){
    if(sheet.rowCount>10000 || sheet.columnCount>256)throw new Error("Use workbooks up to 10,000 rows and 256 columns per sheet.");
    const id=`sheet-${sheet.id}`;const cellData:NonNullable<IWorksheetData["cellData"]>={};
    sheet.eachRow((row,r)=>{row.eachCell((cell,c)=>{
      if(++count>100000)throw new Error("This workbook exceeds the 100,000 populated-cell import limit.");
      const value=cell.value;const data:ICellData={};
      if(value instanceof Date){data.v=value.getTime()/86400000+25569;data.t=2;}
      else if(value && typeof value==="object"){
        if("formula" in value || "sharedFormula" in value){data.f=`=${cell.formula}`;data.v=(value.result??null) as ICellData["v"];}
        else if("richText" in value)data.v=value.richText.map(r=>r.text).join("");
        else if("text" in value)data.v=value.text;
        else if("error" in value)data.v=value.error;
      } else {data.v=value;data.t=typeof value==="number"?2:typeof value==="boolean"?3:1;}
      const font=cell.font;const style:IStyleData={};
      if(font){style.ff=font.name;style.fs=font.size;style.bl=font.bold?1:0;style.it=font.italic?1:0;if(font.color?.argb)style.cl={rgb:`#${font.color.argb.slice(-6)}`};if(font.underline)style.ul={s:1};}
      if(cell.fill?.type==="pattern" && cell.fill.fgColor?.argb)style.bg={rgb:`#${cell.fill.fgColor.argb.slice(-6)}`};
      if(cell.numFmt)style.n={pattern:cell.numFmt};
      const align=cell.alignment;if(align?.horizontal)style.ht=({left:1,center:2,right:3,justify:4} as Record<string,number>)[align.horizontal];
      if(align?.wrapText)style.tb=3;
      data.s=style;(cellData[r-1]??={})[c-1]=data;
    });});
    const mergeData=(sheet.model.merges??[]).map(range=>{const [a,b]=range.split(":");const ca=sheet.getCell(a);const cb=sheet.getCell(b??a);return {startRow:Number(ca.row)-1,endRow:Number(cb.row)-1,startColumn:Number(ca.col)-1,endColumn:Number(cb.col)-1};});
    const columnData:IWorksheetData["columnData"]={};sheet.columns.forEach((c,i)=>{if(c.width)columnData[i]={w:Math.round(c.width*7)};});
    const rowData:IWorksheetData["rowData"]={};sheet.eachRow((r,n)=>{if(r.height)rowData[n-1]={h:r.height*96/72};});
    snapshot.sheetOrder!.push(id);snapshot.sheets![id]={id,name:sheet.name,cellData,mergeData,rowData,columnData,rowCount:Math.max(200,sheet.rowCount+20),columnCount:Math.max(26,sheet.columnCount+5)};
  }
  if(!snapshot.sheetOrder!.length)throw new Error("No worksheets were found.");return snapshot;
}

export function cellText(cell:ICellData){return cell.v==null ? cell.p?.body?.dataStream?.trim()??cell.f??"" : String(cell.v);}
export function workbookText(data:Partial<IWorkbookData>){
  return (data.sheetOrder??[]).map(id=>{const sheet=data.sheets?.[id];return `${sheet?.name??"Sheet"}\n`+Object.keys(sheet?.cellData??{}).sort((a,b)=>+a-+b).map(row=>Object.keys(sheet?.cellData?.[+row]??{}).sort((a,b)=>+a-+b).map(col=>cellText(sheet!.cellData![+row][+col])).join("\t")).join("\n");}).join("\n\n");
}
export async function writeWorkbook(data:Partial<IWorkbookData>):Promise<Uint8Array>{
  const ExcelJS=(await import("exceljs")).default;const wb=new ExcelJS.Workbook();wb.creator="GrantOrbit";wb.calcProperties.fullCalcOnLoad=true;
  for(const id of data.sheetOrder??[]){
    const s=data.sheets?.[id];if(!s)continue;const sheet=wb.addWorksheet((s.name??"Sheet").slice(0,31));
    for(const [r,cols] of Object.entries(s.cellData??{}))for(const [c,raw] of Object.entries(cols)){
      const value=raw as ICellData;
      if(!value)continue;const cell=sheet.getCell(+r+1,+c+1);
      if(value.f)cell.value={formula:value.f.replace(/^=/,""),result:value.v as never};else cell.value=(value.v??value.p?.body?.dataStream?.trim()??null) as never;
      const style=(typeof value.s==="string"?data.styles?.[value.s]:value.s)??{};
      cell.font={name:style.ff??"Arial",size:style.fs??11,bold:style.bl===1,italic:style.it===1,underline:style.ul?.s===1,color:style.cl?.rgb?{argb:`FF${style.cl.rgb.replace("#","")}`} : undefined};
      if(style.bg?.rgb)cell.fill={type:"pattern",pattern:"solid",fgColor:{argb:`FF${style.bg.rgb.replace("#","")}`}};
      if(style.n?.pattern)cell.numFmt=style.n.pattern;
      cell.alignment={horizontal:style.ht===2?"center":style.ht===3?"right":"left",wrapText:style.tb===3};
    }
    for(const merge of s.mergeData??[])sheet.mergeCells(merge.startRow+1,merge.startColumn+1,merge.endRow+1,merge.endColumn+1);
    for(const [c,d] of Object.entries(s.columnData??{}))if(d?.w)sheet.getColumn(+c+1).width=d.w/7;
    for(const [r,d] of Object.entries(s.rowData??{}))if(d?.h)sheet.getRow(+r+1).height=d.h*72/96;
    sheet.pageSetup={paperSize:9,orientation:"landscape",fitToPage:true,fitToWidth:1,fitToHeight:0};
  }
  return new Uint8Array(await wb.xlsx.writeBuffer() as ArrayBuffer);
}
