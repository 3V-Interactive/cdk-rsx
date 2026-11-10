// Expand the independent oracle for fast native conformance before IC runs.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {World,definitions,expandCase,json} from './oracle.mjs';
const output=process.argv.find(x=>x.startsWith('--output='))?.slice(9);
assert.ok(output,'--output=fresh.json required');
const spec=JSON.parse(await readFile(new URL('./cases.json',import.meta.url),'utf8'));
const snapshot=w=>({tables:[...w.tables.keys()].sort((a,b)=>a-b).map(t=>[t,w.primary(t)]),
 indexes:[...w.tables.keys()].sort((a,b)=>a-b).flatMap(t=>definitions(t,w.version)
 .flatMap((d,i)=>d.custom?[]:[[t,i,w.entries(t,i)]])),truncated:false});
const cases=[];
const nativeJson=(name,value)=>value instanceof Uint8Array?Array.from(value):json(name,value);
for(const engine of spec.engines)for(const c of spec.cases){
 if(c.category==='migration'||!(c.engines??spec.engines).includes(engine))continue;
 for(const population of spec.populations[c.populations??'small']){
  const expanded=expandCase(c,population,engine),model=expanded.world.clone();
  const expected=model.apply(expanded.request);
  // Native has no replica rollback. Real IC trap cases remain in the IC corpus.
  if(expected.trap)continue;
  cases.push({id:c.id,engine,roles:c.roles??spec.roles,population,actions:expanded.actions,
   request:expanded.request,expected,before:snapshot(expanded.world),after:snapshot(model)});
 }
}
await writeFile(output,[JSON.stringify({format:'ashroot-overhead-native-corpus-v1'}),
 ...cases.map(c=>JSON.stringify(c,nativeJson))].join('\n')+'\n',{flag:'wx'});
console.log(JSON.stringify({status:'PASS',cases:cases.length,scope:'Native ordinary outcomes/state; migrations and replica rollback qualified separately.'}));
