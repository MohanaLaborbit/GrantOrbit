import type { JSONContent } from "@tiptap/core";
import type { Content,ContentText,TDocumentDefinitions } from "pdfmake/interfaces";
export interface PageOptions {size:"A4"|"LETTER";landscape:boolean;margin:number;header:string;footer:string;pageNumbers:boolean}
export const defaultPage:PageOptions={size:"A4",landscape:false,margin:20,header:"",footer:"",pageNumbers:true};
export interface WordState {document:JSONContent;page:PageOptions}

export async function wordBytes(state:WordState):Promise<Uint8Array>{
  const d=await import("docx");
  const colour=(s:unknown)=>typeof s==="string"?s.replace("#",""):undefined;
  function inline(node:JSONContent):Array<InstanceType<typeof d.TextRun> | InstanceType<typeof d.ExternalHyperlink>> {
    if(node.type==="hardBreak")return [new d.TextRun({break:1})];
    if(node.type!=="text")return (node.content??[]).flatMap(n=>inline(n)) as InstanceType<typeof d.TextRun>[];
    const marks=node.marks??[];const has=(name:string)=>marks.some(m=>m.type===name);const style=marks.find(m=>m.type==="textStyle")?.attrs??{};
    const text=new d.TextRun({text:node.text??"",bold:has("bold"),italics:has("italic"),underline:has("underline")?{}:undefined,strike:has("strike"),subScript:has("subscript"),superScript:has("superscript"),font:style.fontFamily??"Arial",size:style.fontSize?Math.round(parseFloat(style.fontSize)*1.5):22,color:colour(style.color),shading:has("highlight")?{fill:colour(marks.find(m=>m.type==="highlight")?.attrs?.color)??"FFF59D"}:undefined});
    const link=marks.find(m=>m.type==="link")?.attrs?.href;
    return link && /^https?:\/\//i.test(link)?[new d.ExternalHyperlink({link,children:[text]})]:[text];
  }
  function blocks(nodes:JSONContent[],level=0,list?:"bullet"|"number"):Array<InstanceType<typeof d.Paragraph>|InstanceType<typeof d.Table>>{
    return nodes.flatMap(node=>{
      if(node.type==="pageBreak")return [new d.Paragraph({children:[new d.PageBreak()]})];
      if(node.type==="bulletList"||node.type==="orderedList"||node.type==="taskList")return (node.content??[]).flatMap(item=>blocks(item.content??[],Math.min(level+(list?1:0),8),node.type==="orderedList"?"number":"bullet"));
      if(node.type==="listItem"||node.type==="taskItem"||node.type==="blockquote")return blocks(node.content??[],level+1,list);
      if(node.type==="table")return [new d.Table({width:{size:100,type:d.WidthType.PERCENTAGE},rows:(node.content??[]).map(row=>new d.TableRow({children:(row.content??[]).map(cell=>new d.TableCell({columnSpan:cell.attrs?.colspan??1,rowSpan:cell.attrs?.rowspan??1,children:blocks(cell.content??[{type:"paragraph"}]),shading:cell.type==="tableHeader"?{fill:"EEEAF8"}:undefined}))}))})];
      if(node.type==="image"){
        const src=String(node.attrs?.src??"");if(!/^data:image\/(png|jpe?g);base64,/i.test(src))return [];
        const data=Uint8Array.from(atob(src.split(",")[1]),c=>c.charCodeAt(0));
        return [new d.Paragraph({children:[new d.ImageRun({type:src.includes("image/png")?"png":"jpg",data,transformation:{width:Math.min(Number(node.attrs?.width)||450,600),height:Number(node.attrs?.height)||260}})]})];
      }
      const align=({left:d.AlignmentType.LEFT,center:d.AlignmentType.CENTER,right:d.AlignmentType.RIGHT,justify:d.AlignmentType.JUSTIFIED} as const)[node.attrs?.textAlign as "left"];
      return [new d.Paragraph({children:(node.content??[]).flatMap(n=>inline(n)),heading:node.type==="heading"?([d.HeadingLevel.HEADING_1,d.HeadingLevel.HEADING_2,d.HeadingLevel.HEADING_3][Math.min((node.attrs?.level??1)-1,2)]):undefined,alignment:align,spacing:{after:120,line:Math.round(parseFloat(node.attrs?.lineHeight??"1.5")*240)},bullet:list==="bullet"?{level}:undefined,numbering:list==="number"?{reference:"numbered",level}:undefined})];
    });
  }
  const page=state.page;const margin=Math.round(page.margin/25.4*1440);const width=page.size==="A4"?11906:12240;const height=page.size==="A4"?16838:15840;
  const document=new d.Document({creator:"GrantOrbit",numbering:{config:[{reference:"numbered",levels:Array.from({length:9},(_,level)=>({level,format:d.LevelFormat.DECIMAL,text:`%${level+1}.`,alignment:d.AlignmentType.LEFT,style:{paragraph:{indent:{left:720*(level+1),hanging:360}}}}))}]},sections:[{properties:{page:{size:{width,height,orientation:page.landscape?d.PageOrientation.LANDSCAPE:d.PageOrientation.PORTRAIT},margin:{top:margin,bottom:margin,left:margin,right:margin}}},headers:{default:new d.Header({children:[new d.Paragraph(page.header)]})},footers:{default:new d.Footer({children:[new d.Paragraph({alignment:d.AlignmentType.CENTER,children:[new d.TextRun(page.footer),...(page.pageNumbers?[new d.TextRun({children:["  ",d.PageNumber.CURRENT," / ",d.PageNumber.TOTAL_PAGES]})]:[])]})]})},children:blocks(state.document.content??[{type:"paragraph"}])}]});
  return new Uint8Array(await d.Packer.toArrayBuffer(document));
}

export async function pdfBytes(definition:TDocumentDefinitions):Promise<Uint8Array>{
  const pdf=(await import("pdfmake/build/pdfmake")).default;const fonts=(await import("pdfmake/build/vfs_fonts")).default;
  pdf.addVirtualFileSystem(fonts);
  return new Uint8Array(await pdf.createPdf(definition).getBuffer());
}
export async function wordPdf(state:WordState):Promise<Uint8Array>{
  function inline(node:JSONContent):ContentText[]{
    if(node.type==="hardBreak")return [{text:"\n"}];
    if(node.type!=="text")return (node.content??[]).flatMap(inline);
    const marks=node.marks??[];const has=(type:string)=>marks.some(m=>m.type===type);const style=marks.find(m=>m.type==="textStyle")?.attrs;
    return [{text:node.text??"",bold:has("bold"),italics:has("italic"),decoration:[...(has("underline")?["underline" as const]:[]),...(has("strike")?["lineThrough" as const]:[])],color:style?.color,fontSize:style?.fontSize?parseFloat(style.fontSize)*.75:undefined,background:marks.find(m=>m.type==="highlight")?.attrs?.color,link:marks.find(m=>m.type==="link")?.attrs?.href}];
  }
  function blocks(nodes:JSONContent[]):Content[]{return nodes.flatMap<Content>(n=>{
    if(n.type==="pageBreak")return [{text:"",pageBreak:"before"}];
    if(n.type==="image")return /^data:image\/(png|jpe?g);base64,/i.test(n.attrs?.src??"")?[{image:n.attrs!.src,fit:[440,400],margin:[0,8,0,8]}]:[];
    if(n.type==="table"){
      const rows=n.content??[];const columns=Math.max(1,...rows.map(row=>(row.content??[]).reduce((count,cell)=>count+(cell.attrs?.colspan??1),0)));
      const occupied=rows.map(()=>Array(columns).fill(false));
      const body:import("pdfmake/interfaces").TableCell[][]=rows.map(()=>Array.from({length:columns},()=>({text:""})));
      rows.forEach((row,r)=>{let c=0;for(const cell of row.content??[]){while(c<columns&&occupied[r][c])c++;if(c>=columns)break;const cs=Math.min(cell.attrs?.colspan??1,columns-c);const rs=Math.min(cell.attrs?.rowspan??1,rows.length-r);body[r][c]={stack:blocks(cell.content??[]),fillColor:cell.type==="tableHeader"?"#eeeaf8":undefined,colSpan:cs,rowSpan:rs};for(let rr=r;rr<r+rs;rr++)for(let cc=c;cc<c+cs;cc++)occupied[rr][cc]=true;c+=cs;}});
      return [{table:{body,widths:Array(columns).fill("*"),headerRows:rows[0]?.content?.every(c=>c.type==="tableHeader")?1:0},layout:"lightHorizontalLines",margin:[0,6,0,10]}];
    }
    if(n.type==="bulletList"||n.type==="taskList")return [{ul:(n.content??[]).map(item=>({stack:blocks(item.content??[])}))}];
    if(n.type==="orderedList")return [{ol:(n.content??[]).map(item=>({stack:blocks(item.content??[])}))}];
    if(n.type==="blockquote"||n.type==="listItem"||n.type==="taskItem")return [{stack:blocks(n.content??[]),margin:[12,0,0,8]}];
    return [{text:inline(n),fontSize:n.type==="heading"?([22,17,14][Math.min((n.attrs?.level??1)-1,2)]):11,bold:n.type==="heading",alignment:n.attrs?.textAlign??"left",lineHeight:parseFloat(n.attrs?.lineHeight??"1.3"),margin:[0,0,0,8]}];
  });}
  const page=state.page;const m=page.margin*72/25.4;
  return pdfBytes({pageSize:page.size,pageOrientation:page.landscape?"landscape":"portrait",pageMargins:[m,m,m,m],header:{text:page.header,margin:[m,15,m,0],fontSize:9},footer:(current,total)=>({text:`${page.footer}${page.pageNumbers?`  ${current} / ${total}`:""}`,alignment:"center",fontSize:9,margin:[m,8,m,0]}),defaultStyle:{font:"Roboto",fontSize:11},content:blocks(state.document.content??[])});
}
