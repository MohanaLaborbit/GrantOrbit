import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
const module={exports:{}};
vm.runInNewContext(ts.transpileModule(fs.readFileSync(new URL('../src/lib/userProfile.ts',import.meta.url),'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,{module,exports:module.exports});
const {profileInitials,profileSubtitle}=module.exports;
test('profile labels support Unicode names and sensible empty defaults',()=>{
 assert.equal(profileInitials('  Ada Müller  '),'AM');assert.equal(profileInitials('Émilie'),'É');assert.equal(profileInitials(''),'GO');
 assert.equal(profileSubtitle({name:'Ada',position:'Fellow',organization:'University'}),'Fellow · University');
 assert.equal(profileSubtitle({name:'',position:'',organization:''}),'Local on this Mac');
});
