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
 vm.runInNewContext(compiled,{module,exports:module.exports,window:{},URL,require(name){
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

test('deadline windows cover all 12 months and clamp calendar-month ends',()=>{
 const {deadlineWindow}=module.exports;
 for(let n=1;n<=12;n++){const window=deadlineWindow(n,'2026-12-07');assert.equal(window.start,'2026-12-07');assert.ok(window.end>window.start);}
 assert.equal(deadlineWindow(1,'2027-01-31').end,'2027-02-28');
 assert.equal(deadlineWindow(1,'2028-01-31').end,'2028-02-29');
 assert.equal(deadlineWindow(12,'2028-02-29').end,'2029-02-28');
 assert.equal(deadlineWindow(0,'2026-12-07'),null);assert.equal(deadlineWindow(13,'2026-12-07'),null);
});
test('upcoming deadline filters use every cutoff, inclusive dates and other filters',()=>{
 const calls=[{...records[0],id:'today',deadline:'2026-12-07'},{...records[0],id:'boundary',deadline:'2027-01-07'},{...records[0],id:'after',deadline:'2027-01-08'},{...records[0],id:'past',deadline:'2026-12-06'},{...records[0],id:'missing',opens:'2027-01-01',deadline:null},{...records[0],id:'stages',deadline:'2027-10-01',deadlines:['2026-12-15','2027-10-01']},{...records[0],id:'invalid',deadline:'2027-02-30'}];
 const filtered=filterFunding(calls,'','DE','open',[],null,'EU','any','',1,'2026-12-07');
 assert.equal(filtered.map(g=>g.id).join(','),'today,boundary,stages');
 assert.equal(filterFunding(calls,'','US','open',[],null,'','any','',1,'2026-12-07').length,0);
 assert.equal(filterFunding(calls,'','','',[],null,'','any','',12,'2026-12-07').length,4);
 assert.equal(filterFunding(calls,'','','',[],2026,'','any','',1,'2026-12-07').length,2);
});
test('document suggestions use public identifiers and preserve a reviewable short query',()=>{
 const {suggestCallQuery}=loadModule('../src/lib/callDocument.ts');
 assert.equal(suggestCallQuery('Official call https://www.grants.gov/search-results-detail/355824?x=1'),'355824');
 assert.equal(suggestCallQuery('Topic HORIZON-CL4-2027-01-DATA-01'), 'HORIZON-CL4-2027-01-DATA-01');
 assert.equal(suggestCallQuery('https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/opportunities/topic-details/erc-2027-stg'),'ERC-2027-STG');
 assert.equal(suggestCallQuery('','Call_title.txt'),'Call title');
 assert.ok(suggestCallQuery('x'.repeat(1000),'fallback.txt').length<=200);
});

test('application browsing excludes closed, future, stale, undated and funded-project links',()=>{
 const {isOpenFundingCall}=module.exports;
 const base={...records[0],sourceId:'grants-gov',externalId:'123',url:'https://www.grants.gov/search-results-detail/123',status:'open',opens:'2026-01-01',deadline:'2026-12-20'};
 const calls=[base,...['closed','archived','expired','withdrawn','unknown','unlisted','upcoming','awarded','funded'].map(status=>({...base,status})),{...base,opens:'2026-12-08'},{...base,deadline:'2026-12-06'},{...base,deadline:null},{...base,url:'https://cordis.europa.eu/project/id/123'},{...base,url:'https://www.grants.gov/funded-projects/123'},{...base,url:'https://evil.example/search-results-detail/123'},{...base,deadline:'2026-02-30'}];
 assert.equal(calls.filter(g=>isOpenFundingCall(g,'2026-12-07')).length,1);
 assert.equal(isOpenFundingCall({...base,deadline:null},'2026-12-07',true),true);
 assert.equal(isOpenFundingCall({...base,deadline:'2026-12-06'},'2026-12-07',true),false);
 assert.equal(isOpenFundingCall({...base,deadline:'2026-12-07'},'2026-12-07'),true);
});
test('open multi-stage calls and older-year calls remain actionable, sorted by next cutoff',()=>{
 const {isOpenFundingCall,nextApplicationDeadline,compareOpenFundingCalls}=module.exports;
 const base={...records[0],sourceId:'eu-sedia',externalId:'TEST-2026',url:'https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/opportunities/topic-details/TEST-2026',status:'open',opens:'2025-01-01',deadline:'2027-03-01'};
 const multi={...base,id:'multi',deadlines:['2026-10-01','2026-12-12','2027-03-01']};
 const near={...base,id:'near',deadline:'2026-12-08'};
 assert.equal(isOpenFundingCall(base,'2026-12-07'),true);
 assert.equal(isOpenFundingCall(multi,'2026-12-07'),true);
 assert.equal(nextApplicationDeadline(multi,'2026-12-07'),'2026-12-12');
 assert.equal([base,multi,near].sort((a,b)=>compareOpenFundingCalls(a,b,'2026-12-07')).map(g=>g.id).join(','),'near,multi,one');
 const project={...base,url:'https://ec.europa.eu/info/funding-tenders/opportunities/portal/screen/opportunities/projects-results?projectId=123'};
 assert.equal(isOpenFundingCall(project,'2026-12-07'),false);
});
test('shipped catalogue shows only open application calls with remaining deadlines by default',()=>{
 const {isOpenFundingCall}=module.exports;
 const snapshot=JSON.parse(fs.readFileSync(new URL('../funding-core/seed-catalogue.json',import.meta.url)));
 const open=snapshot.opportunities.filter(g=>isOpenFundingCall(g,'2026-12-07'));
 assert.equal(open.length,937);
 assert.equal(snapshot.opportunities.filter(g=>isOpenFundingCall(g,'2026-12-07',true)).length,984);
 assert.ok(open.every(g=>g.status==='open'));
 assert.ok(open.some(g=>g.sourceId==='eu-sedia'));assert.ok(open.some(g=>g.sourceId==='grants-gov'));
 assert.ok(open.some(g=>g.opens&&g.opens<'2026-01-01'));
});
