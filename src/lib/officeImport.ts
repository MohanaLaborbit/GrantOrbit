import DOMPurify from "dompurify";

export const escapeHtml = (text:string) => text.replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;");
export const textHtml = (text:string) => text.split(/\n\s*\n/).map(p=>`<p>${escapeHtml(p).replaceAll("\n","<br>")}</p>`).join("");
export function cleanHtml(html:string) {
  return DOMPurify.sanitize(html,{ALLOWED_TAGS:["p","h1","h2","h3","h4","h5","h6","strong","em","u","s","sub","sup","a","ul","ol","li","blockquote","pre","code","br","hr","table","thead","tbody","tr","th","td","img","span"],ALLOWED_ATTR:["href","src","alt","title","colspan","rowspan","style","width","height"],ALLOW_DATA_ATTR:false,FORBID_TAGS:["script","iframe","form","input","object","svg","math"]});
}
export function htmlText(html:string) {return new DOMParser().parseFromString(html,"text/html").body.innerText;}
export async function importWord(bytes:Uint8Array) {
  const mammoth = await import("mammoth");
  const result = await mammoth.convertToHtml({arrayBuffer:bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength) as ArrayBuffer});
  return {html:cleanHtml(result.value),warnings:result.messages.map(m=>m.message)};
}
export async function importPdf(bytes:Uint8Array) {
  const pdfjs = await import("pdfjs-dist");
  pdfjs.GlobalWorkerOptions.workerSrc = new URL("pdfjs-dist/build/pdf.worker.min.mjs",import.meta.url).toString();
  const task = pdfjs.getDocument({data:bytes.slice(),useSystemFonts:true});
  const document = await task.promise;
  try {
    if(document.numPages>300)throw new Error("Open PDFs with up to 300 pages. Split this PDF into smaller files first.");
    const pages:string[]=[];
    for(let n=1;n<=document.numPages;n++){
      const page=await document.getPage(n);const content=await page.getTextContent();
      pages.push(content.items.map(item=>"str" in item ? item.str+(item.hasEOL?"\n":" "):"").join(""));
    }
    const text=pages.join("\n\n");
    if(!text.trim())throw new Error("This PDF has no readable text. It may be scanned; run OCR before editing. Your original file is preserved.");
    return text;
  } finally {await task.destroy();}
}
export async function prepareOfficeText(file:File):Promise<string|null>{
  const ext=file.name.split(".").pop()?.toLowerCase();
  if(!["docx","pdf","xlsx"].includes(ext??""))return null;
  const bytes=new Uint8Array(await file.arrayBuffer());
  if(ext==="pdf")return importPdf(bytes);
  if(ext==="docx")return htmlText((await importWord(bytes)).html);
  const {readWorkbook,workbookText}=await import("./sheetFiles");
  return workbookText(await readWorkbook(bytes,file.name));
}
