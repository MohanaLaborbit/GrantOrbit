import taxonomy from "../../funding-core/research-areas.json";
export interface ResearchSubject {id:string;label:string;aliases:string[];terms:string[];broader?:string[]}
export interface ResearchGroup extends ResearchSubject {children:ResearchSubject[]}
export const researchGroups:ResearchGroup[]=taxonomy.groups;
export const researchSubjects=researchGroups.flatMap(g=>g.children);
export const unclassifiedResearch="__unclassified";
export const normaliseResearchText=(text:string)=>text.normalize("NFKD").replace(/\p{M}/gu,"").toLocaleLowerCase().replace(/[^\p{L}\p{N}]+/gu," ").trim().replace(/\s+/g," ");
const entries=new Map<string,ResearchSubject>();
const parents=new Map<string,string>();
const aliases=new Map<string,string>();
for(const group of researchGroups){entries.set(group.id,group);for(const alias of [group.id,group.label,...group.aliases])aliases.set(normaliseResearchText(alias),group.id);}
for(const group of researchGroups){for(const subject of group.children){entries.set(subject.id,subject);parents.set(subject.id,group.id);for(const alias of [subject.id,subject.label,...subject.aliases])aliases.set(normaliseResearchText(alias),subject.id);}}
export const researchId=(value:string)=>aliases.get(normaliseResearchText(value))??value;
export const researchLabel=(id:string)=>id===unclassifiedResearch?"Other / unclassified":entries.get(researchId(id))?.label??id;
export function researchIds(tags:string[]):Set<string>{
  const result=new Set<string>();
  const add=(id:string)=>{if(result.has(id))return;result.add(id);const parent=parents.get(id);if(parent)add(parent);for(const broader of entries.get(id)?.broader??[])add(broader);};
  for(const tag of tags){const id=researchId(tag);if(entries.has(id))add(id);}
  return result;
}
export function matchesResearch(g:{title:string;description:string;disciplines:string[];researchKeywords?:string[]},selected:string|string[],mode:"any"|"all"="any",terms=""):boolean{
  const ids=researchIds(g.disciplines);
  const choices=(typeof selected==="string"?(selected?[selected]:[]):selected).map(researchId);
  const matches=(id:string)=>id===unclassifiedResearch?ids.size===0:ids.has(id);
  if(choices.length&&!(mode==="all"?choices.every(matches):choices.some(matches)))return false;
  const words=normaliseResearchText(terms).split(" ").filter(Boolean);
  if(!words.length)return true;
  const text=normaliseResearchText([g.title,g.description,...(g.researchKeywords??[])].join(" "));
  // User-entered specialties can be narrower than the catalogue; every word must occur.
  const tokens=text.split(" ");
  return words.every(w=>tokens.some(token=>w.length<=3?token===w:token.startsWith(w)));
}
export function researchCounts(items:{disciplines:string[]}[]):Map<string,number>{
  const counts=new Map<string,number>();
  for(const item of items){const ids=researchIds(item.disciplines);if(!ids.size)ids.add(unclassifiedResearch);for(const id of ids)counts.set(id,(counts.get(id)??0)+1);}
  return counts;
}
export function findResearchGroups(query:string):ResearchGroup[]{
  const words=normaliseResearchText(query).split(" ").filter(Boolean);
  const contains=(s:ResearchSubject)=>words.every(w=>normaliseResearchText([s.label,...s.aliases,...s.terms].join(" ")).includes(w));
  return researchGroups.flatMap(g=>{const children=contains(g)?g.children:g.children.filter(contains);return children.length||contains(g)?[{...g,children}]:[];});
}
