import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
const source=ts.transpileModule(fs.readFileSync(new URL('../src/lib/native.ts',import.meta.url),'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
function bridge(desktop){
 const calls=[];const module={exports:{}};
 vm.runInNewContext(source,{module,exports:module.exports,window:desktop?{__TAURI_INTERNALS__:{}}:{},require:()=>({invoke:async(command,args)=>{calls.push(JSON.parse(JSON.stringify({command,args})));return {verified:true};}})});
 return {api:module.exports,calls};
}
test('backup preview cannot fabricate a completed backup in the browser',async()=>{
 const {api,calls}=bridge(false);
 await assert.rejects(api.createBackup('/tmp','local'),/desktop app/);
 await assert.rejects(api.inspectBackup('/tmp/example.grantorbitbackup'),/desktop app/);
 await assert.rejects(api.restoreBackup('/tmp/example.grantorbitbackup','token'),/desktop app/);
 await assert.rejects(api.chooseBackupFolder(),/desktop app/);
 assert.equal(calls.length,0);
});
test('desktop backup bridge carries destination type and explicit validated restore token',async()=>{
 const {api,calls}=bridge(true);
 for(const kind of ['local','cloud','network'])await api.createBackup('/chosen/'+kind,kind);
 await api.inspectBackup('/chosen/snapshot.grantorbitbackup');
 await api.restoreBackup('/chosen/snapshot.grantorbitbackup','verified-manifest-hash');
 assert.deepEqual(calls.map(c=>c.command),['create_backup','create_backup','create_backup','inspect_backup','restore_backup']);
 assert.deepEqual(calls[2].args,{destination:'/chosen/network',kind:'network'});
 assert.deepEqual(calls[4].args,{path:'/chosen/snapshot.grantorbitbackup',token:'verified-manifest-hash',confirmed:true});
});
