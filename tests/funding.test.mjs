import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
const source = fs.readFileSync(new URL('../src/lib/funding.ts', import.meta.url), 'utf8');
const compiled = ts.transpileModule(source, {compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,esModuleInterop:true}}).outputText;
const module = {exports:{}};
vm.runInNewContext(compiled, {module,exports:module.exports,window:{},require(name){if(name==='@tauri-apps/api/core')return {invoke(){throw new Error('Native calls must not run in browser tests');}};if(name.endsWith('countries.json'))return JSON.parse(fs.readFileSync(new URL('../funding-core/countries.json', import.meta.url)));if(name.endsWith('sources.json'))return JSON.parse(fs.readFileSync(new URL('../funding-core/sources.json', import.meta.url)));throw new Error(name);}});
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
