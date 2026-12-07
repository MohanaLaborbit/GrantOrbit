import {useMemo,useState} from "react";
import {X} from "lucide-react";
import {findResearchGroups,researchLabel,researchGroups,researchSubjects,unclassifiedResearch} from "../../lib/research";

interface Props {
  selected:string[];mode:"any"|"all";terms:string;counts:Map<string,number>;
  onSelected:(ids:string[])=>void;onMode:(mode:"any"|"all")=>void;onTerms:(terms:string)=>void;onClose:()=>void;
}
export function ResearchFilter({selected,mode,terms,counts,onSelected,onMode,onTerms,onClose}:Props){
  const [query,setQuery]=useState("");
  const groups=useMemo(()=>findResearchGroups(query),[query]);
  const toggle=(id:string,checked:boolean)=>onSelected(checked?[...new Set([...selected,id])]:selected.filter(s=>s!==id));
  return <section className="research-panel hub-panel" aria-label="Research area filters">
    <div className="research-panel-header"><div><h2>Filter by research area</h2><p>{researchGroups.length} broad areas and {researchSubjects.length} specialties. Select broad areas, individual subjects, or use your own research terms.</p></div><button className="icon-button" aria-label="Close research filters" onClick={onClose}><X size={18}/></button></div>
    <div className="research-tools">
      <label>Find a subject to select<input value={query} onChange={e=>setQuery(e.target.value)} maxLength={150} placeholder="e.g. life sciences, physics, AI, oncology…"/></label>
      <label>Research keywords in calls<input value={terms} onChange={e=>onTerms(e.target.value)} maxLength={500} placeholder="Any specialty, e.g. cancer immunotherapy"/></label>
      <label>Combine selected areas<select value={mode} onChange={e=>onMode(e.target.value as "any"|"all")}><option value="any">Match any selected area</option><option value="all">Match all selected areas</option></select></label>
      <button className="text-button" onClick={()=>{onSelected([]);onTerms("");setQuery("");onMode("any");}}>Clear research filters</button>
    </div>
    <p className="funding-muted">Subject search narrows this list; selecting a checkbox filters calls. Custom research keywords must all appear in the call title, summary or source keywords. Counts use the other active filters. Tags are inferred and may miss relevant calls with limited metadata.</p>
    <div className="research-group-list">{groups.map(g=><details key={`${g.id}-${Boolean(query.trim())}`} open={query.trim()?true:undefined} className="research-group"><summary>{g.label}<span>{counts.get(g.id)??0} calls</span></summary><div className="research-subjects"><label className="research-option research-parent"><input type="checkbox" checked={selected.includes(g.id)} onChange={e=>toggle(g.id,e.target.checked)}/><span>Entire area: {g.label}</span><small>{counts.get(g.id)??0}</small></label>{g.children.map(s=><label className="research-option" key={s.id}><input type="checkbox" checked={selected.includes(s.id)} onChange={e=>toggle(s.id,e.target.checked)}/><span>{s.label}</span><small>{counts.get(s.id)??0}</small></label>)}</div></details>)}</div>
    {!groups.length&&<p>No listed subject matches “{query}”. Use Research keywords in calls for this specialty.</p>}
    <label className="research-option research-other"><input type="checkbox" checked={selected.includes(unclassifiedResearch)} onChange={e=>toggle(unclassifiedResearch,e.target.checked)}/><span>{researchLabel(unclassifiedResearch)}</span><small>{counts.get(unclassifiedResearch)??0}</small></label>
    {selected.length>0&&<div className="research-selected" aria-label="Selected research areas">{selected.map(id=><button key={id} onClick={()=>toggle(id,false)} aria-label={`Remove ${researchLabel(id)} filter`}>{researchLabel(id)} <X size={12}/></button>)}</div>}
  </section>;
}
