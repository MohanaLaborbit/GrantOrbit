import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
function loadModule(relative){
 const filename=new URL(relative,import.meta.url);
 const source=fs.readFileSync(filename,'utf8');
 const compiled=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,esModuleInterop:true}}).outputText;
 const module={exports:{}};
 vm.runInNewContext(compiled,{module,exports:module.exports,window:{},require(name){
  if(name==='@tauri-apps/api/core')return {invoke(){throw new Error('Native calls must not run in browser tests');}};
  if(name.endsWith('.json'))return JSON.parse(fs.readFileSync(new URL(name,filename)));
  if(name==='./research')return loadModule('../src/lib/research.ts');
  throw new Error(name);
 }});
 return module.exports;
}
const module={exports:loadModule('../src/lib/funding.ts')};
const research=loadModule('../src/lib/research.ts');
const {filterFunding,fundingCatalogue,fundingAction,fundingYears,countryContinent,countryCoverage,fundingCountries}=module.exports;
const records=[{id:'one',title:'Klimawandel Fellowship',funder:'Fixture',country:'DE',status:'open',description:'Santé and climate',eligibility:'Institutions',externalId:'ABC-1',disciplines:['Environment']},{id:'two',title:'Health research',funder:'Other',country:'US',status:'expired',description:'Clinical',eligibility:'Unspecified',externalId:'ABC-2',disciplines:['Health']}];
test('local search combines case-insensitive terms and every selected filter',()=>{assert.equal(filterFunding(records,'CLIMATE santé','DE','open','Environment').length,1);assert.equal(filterFunding(records,'climate nonexistent','','','').length,0);assert.equal(filterFunding(records,'','US','open','').length,0);assert.equal(filterFunding(records,'ABC-2','','','')[0].id,'two');});
test('browser preview never fabricates funding records or sends native requests',async()=>{const c=await fundingCatalogue();assert.equal(c.opportunities.length,0);assert.equal(c.sources.filter(s=>s.enabled).length,2);await assert.rejects(fundingAction('funding_sync'),/desktop app/);});

test('current-year filter includes closed calls and excludes stale titles and fetch timestamps',()=>{
 const calls=[{...records[0],opens:'2026-02-01',deadline:'2026-05-01',status:'closed'},{...records[1],title:'2026 fellowship',opens:'2022-01-01',deadline:null,verifiedAt:'2026-12-07T00:00:00Z'},{...records[1],opens:'2025-11-01',deadline:'2026-01-30',status:'archived'}];
 assert.equal(filterFunding(calls,'','','','',2026).length,2);
 assert.equal(filterFunding(calls,'','','closed','',2026).length,1);
 assert.equal(filterFunding(calls,'','','','',null).length,3);
});
test('multi-stage deadlines establish every documented call year',()=>{const g={...records[0],opens:'2025-10-01',deadline:'2027-02-01',deadlines:['2026-02-01','2027-02-01']};assert.equal(fundingYears(g).join(','),'2025,2026,2027');assert.equal(filterFunding([g],'','','','',2026).length,1);assert.equal(filterFunding([g],'','','','',2028).length,0);});
test('geographic directory exposes all countries and seven continents without inventing calls',()=>{assert.equal(fundingCountries.length,250);assert.equal(new Set(fundingCountries.map(c=>c.code)).size,250);assert.equal(new Set(fundingCountries.map(c=>c.continent)).size,7);assert.equal(countryContinent('AU'),'OC');assert.equal(countryContinent('BR'),'SA');assert.equal(countryContinent('ZA'),'AF');assert.equal(countryContinent('JP'),'AS');assert.equal(countryContinent('EU'),'EU');assert.equal(filterFunding(records,'','','','',null,'EU').length,1);const coverage=countryCoverage(records,[],2026);assert.equal(coverage.find(c=>c.country.code==='NZ').records,0);assert.equal(coverage.find(c=>c.country.code==='NZ').activeSources,0);assert.equal(coverage.length,251);});

test('research catalogue covers broad areas and specialties including zero-result subjects',()=>{assert.equal(research.researchGroups.length,13);assert.equal(research.researchSubjects.length,184);const ids=research.researchGroups.flatMap(g=>[g.id,...g.children.map(s=>s.id)]);assert.equal(new Set(ids).size,197);for(const id of ['life-sciences','physics','artificial-intelligence','oncology','economics','history','veterinary'])assert.ok(ids.includes(id));assert.ok(research.findResearchGroups('AI').some(g=>g.id==='computing-ai'));assert.ok(research.findResearchGroups('oncology').some(g=>g.children.some(s=>s.id==='oncology')));});
test('research multi-select supports broad parents, AI subfields, any/all and legacy labels',()=>{
 const calls=[{...records[0],id:'combined',disciplines:['Machine learning','Cancer & oncology']},{...records[0],id:'physics',disciplines:['Quantum physics']},{...records[0],id:'unknown',disciplines:[]}];
 assert.equal(filterFunding(calls,'','','',['artificial-intelligence','oncology'],null,'','all').length,1);
 assert.equal(filterFunding(calls,'','','',['artificial-intelligence','physics'],null,'','any').length,2);
 assert.equal(filterFunding(calls,'','','',['artificial-intelligence','physics'],null,'','all').length,0);
 assert.equal(filterFunding(calls,'','','','computing-ai').length,1);
 assert.equal(filterFunding(calls,'','','',research.unclassifiedResearch).length,1);
 assert.equal(filterFunding(records,'','','','Health').length,1);
});
test('custom research terms match research text or keywords without treating AI as part of training',()=>{
 const calls=[{...records[0],title:'Training programme',description:'Cancer immunotherapy',researchKeywords:['precision oncology']},{...records[1],title:'AI research',description:'Medical imaging',researchKeywords:[]}];
 assert.equal(filterFunding(calls,'','','',[],null,'','any','cancer immunotherapy').length,1);
 assert.equal(filterFunding(calls,'','','',[],null,'','any','precision oncology').length,1);
 assert.equal(filterFunding(calls,'','','',[],null,'','any','AI').length,1);
 assert.equal(filterFunding(calls,'','','',[],null,'','any','cancer physics').length,0);
 const counts=research.researchCounts([{disciplines:['Machine learning','Artificial intelligence (AI)']},{disciplines:[]}]);assert.equal(counts.get('artificial-intelligence'),1);assert.equal(counts.get('computing-ai'),1);assert.equal(counts.get(research.unclassifiedResearch),1);
});
