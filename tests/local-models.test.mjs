import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
function load(path,globals={}){const module={exports:{}};vm.runInNewContext(ts.transpileModule(fs.readFileSync(new URL(path,import.meta.url),'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{module,exports:module.exports,...globals});return module.exports;}
const {isLocalProvider,providerLabel,selectedModel,localServerPresets}=load('../src/lib/aiProvider.ts');
test('Ollama and other local servers share local UI rules while every cloud provider requires cloud approval',()=>{
 for(const provider of ['ollama','local-openai'])assert.equal(isLocalProvider(provider),true);
 for(const provider of ['openai','anthropic','google','openai-compatible'])assert.equal(isLocalProvider(provider),false);
 assert.equal(providerLabel('local-openai'),'Local model server');
 assert.equal(selectedModel({aiProvider:'local-openai',localModel:'local/gguf-chat',cloudModel:'wrong-cloud',chatModel:'wrong-ollama'}),'local/gguf-chat');
 assert.equal(selectedModel({aiProvider:'ollama',localModel:'wrong-local',cloudModel:'wrong-cloud',chatModel:'selected-ollama'}),'selected-ollama');
 for(const preset of localServerPresets.filter(p=>p.endpoint))assert.equal(new URL(preset.endpoint).hostname,'127.0.0.1');
});
test('browser preview cannot claim model discovery, generation, or token storage succeeded',async()=>{
 const calls=[];const api=load('../src/lib/native.ts',{window:{},require:()=>({invoke:async(...args)=>calls.push(args)})});
 await assert.rejects(api.listLocalServerModels('http://127.0.0.1:1234/v1'),/desktop app/);
 await assert.rejects(api.testLocalServerModel('http://127.0.0.1:1234/v1','local-model',true),/desktop app/);
 await assert.rejects(api.saveLocalServerKey('http://127.0.0.1:1234/v1','synthetic'),/Keychain/);
 assert.equal(calls.length,0);
});
test('native bridge keeps local endpoints and optional credentials separate from cloud commands',async()=>{
 const calls=[];const api=load('../src/lib/native.ts',{window:{__TAURI_INTERNALS__:{}},require:()=>({invoke:async(command,args)=>{calls.push(JSON.parse(JSON.stringify({command,args})));return null;}})});
 const endpoint='http://127.0.0.1:1234/v1';
 await api.listLocalServerModels(endpoint);await api.testLocalServerModel(endpoint,'chosen-model',true);await api.saveLocalServerKey(endpoint,'synthetic-token');
 assert.deepEqual(calls.map(c=>c.command),['local_server_models','local_server_test','store_local_server_key']);
 assert.deepEqual(calls[1].args,{endpoint,model:'chosen-model',confirmed:true});
 assert.deepEqual(calls[2].args,{endpoint,key:'synthetic-token'});
});
