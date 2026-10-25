import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const args=Object.fromEntries(process.argv.slice(2).map(x=>{const n=x.indexOf('=');assert.ok(n>2);return[x.slice(2,n),x.slice(n+1)];}));
const root=resolve(args.repository), output=resolve(args.output), binary=resolve(args['pocket-ic']);
assert.ok(output.startsWith(join(root,'research/experiments/2026-10-19-page-locality/calibration/')));
await mkdir(output,{recursive:false});
const {createSession}=await import(pathToFileURL(join(root,'rrt/bench/chat-rsx/bench/session.mjs')));
const {owner}=await import(pathToFileURL(join(root,'rrt/bench/chat-rsx/bench/support.mjs')));
const pin=async path=>{const b=await readFile(path);return{path,bytes:b.length,sha256:createHash('sha256').update(b).digest('hex')};};
const json=x=>JSON.stringify(x,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const entry=resolve(args.entry), charge=resolve(args.charge);
const launch={command:process.argv,started:new Date().toISOString(),binary:await pin(binary),entry:await pin(entry),charge:await pin(charge),sources:await Promise.all([new URL(import.meta.url).pathname,join(root,'rrt/bench/chat-rsx/bench/session.mjs'),join(root,'rrt/bench/chat-rsx/bench/strict-tick.mjs')].map(pin))};
await writeFile(join(output,'launch.json'),json(launch));
const session=await createSession({binary,subnets:1});
const checks=[],results={launch,checks};
const eq=(a,b,label)=>{assert.deepEqual(a,b,label);checks.push(label);};
const ranges=n=>Array.from({length:n.length},(_,i)=>n[i][1]-n[i][0]).reduce((a,b)=>a+b,0);
try{
 const pic=session.pic,topology=await pic.getTopology(),subnet=topology.find(x=>x.type==='Application');
 const create=async wasm=>{const canisterId=await pic.createCanister({sender:owner,controllers:[owner],cycles:1_000_000_000_000_000_000n,targetSubnetId:subnet.id});await pic.installCode({sender:owner,canisterId,wasm:new Uint8Array(await readFile(wasm)),arg:new Uint8Array(),targetSubnetId:subnet.id});return canisterId;};
 const update=(canisterId,method,payload=new Uint8Array())=>pic.client.updateCall({canisterId,sender:owner,method,payload});
 const trace=(canisterId,op)=>pic.client.post(op,{canister_id:Buffer.from(canisterId.toUint8Array()).toString('base64')});
 const validate=t=>{eq(t.wasm_page_size,65536,'64KiB range unit');let previous=-1;for(const row of t.executions){assert.ok(row.sequence_number>previous);previous=row.sequence_number;for(const list of [row.accessed_pages,row.dirty_pages]){let end=-1;for(const [a,b]of list){assert.ok(a>=0&&a<b&&a>end);end=b;}}for(const[d,e]of row.dirty_pages)assert.ok(row.accessed_pages.some(([a,b])=>a<=d&&e<=b));eq(row.page_access_instructions,80000*(ranges(row.accessed_pages)+ranges(row.dirty_pages)),`native heap fee seq${row.sequence_number}`);if(!row.dirty_pages_tracked)eq(row.dirty_pages,[],`ignored dirty seq${row.sequence_number}`);}};
 const pairs=(a,b,c)=>[a,a,b,b,c,c],read=(a,n=1)=>[0n,BigInt(a),BigInt(n),0n],fill=a=>[1n,BigInt(a),1n,0n],copy=(a,b)=>[2n,BigInt(a),4096n,BigInt(b)];
 const cases=[{name:'read-first-repeat-4K-64K',ops:pairs(read(65536),read(69632),read(131072)),diff:[80000n,0n,80000n]},
 {name:'write-first-repeat-4K-64K',ops:pairs(fill(65536),fill(69632),fill(131072)),diff:[160000n,0n,160000n]},
 {name:'read-then-write',ops:[read(65536),read(65536),fill(65536),fill(65536),read(65536),read(65536)],diff:[80000n,80000n,0n]},
 {name:'copy-identical',ops:pairs(copy(65536,65536),copy(69632,69632),copy(131072,131072)),diff:[80000n,0n,80000n]},
 {name:'copy-overlap',ops:pairs(copy(65536,65537),copy(73728,73729),copy(131072,131073)),diff:[160000n,0n,160000n]}];
 const arms={};
 for(const arm of ['off','on']){
  const canister=await create(charge);await update(canister,'noop');
  if(arm==='on')await trace(canister,'/update/start_memory_access_tracing');
  const rows=[];
  for(const c of cases)for(let repetition=0;repetition<2;repetition++){
   const data=new Uint8Array(200),v=new DataView(data.buffer);[0n,...c.ops.flat()].forEach((x,i)=>v.setBigUint64(i*8,x,true));
   const response=await update(canister,'measure',data);assert.ok(response.body);const reply=response.body,d=new DataView(reply.buffer,reply.byteOffset,reply.byteLength),spans=Array.from({length:6},(_,i)=>d.getBigUint64(16+i*8,true));
   eq([spans[0]-spans[1],spans[2]-spans[3],spans[4]-spans[5]],c.diff,`${arm}/${c.name}/${repetition} first-minus-repeat`);
   rows.push({case:c.name,repetition,spans});
  }
  const recorded=await trace(canister,'/read/get_memory_access_trace');validate(recorded);eq(recorded.executions.length,arm==='on'?10:0,`${arm} selection`);
  if(arm==='on'){
   await trace(canister,'/update/stop_memory_access_tracing');await update(canister,'noop');eq(await trace(canister,'/read/get_memory_access_trace'),recorded,'stop keeps records and excludes later update');
   eq(recorded.executions[6].dirty_pages,[[0,1]],'same-address copy does not dirty its source region');
   eq(recorded.executions[0].accessed_pages,recorded.executions[1].accessed_pages,'new entry repeats first accesses');
  }
  arms[arm]={canister:canister.toText(),rows,trace:recorded};
 }
 eq(arms.off.rows,arms.on.rows,'tracing off/on exact body instructions');results.body_arms=arms;
 const canister=await create(entry);await trace(canister,'/update/start_memory_access_tracing');
 const data=new Uint8Array(16),view=new DataView(data.buffer);view.setBigUint64(0,5n,true);view.setBigUint64(8,9n,true);
 await update(canister,'touch',data);
 await pic.client.queryCall({canisterId:canister,sender:owner,method:'peek',payload:data});
 await update(canister,'call_self');await update(canister,'set_timer');await pic.tick();await pic.tick();
 let trapped=false;try{await pic.updateCall({canisterId:canister,sender:owner,method:'trap'});}catch{trapped=true;}assert.ok(trapped);
 const t=await trace(canister,'/read/get_memory_access_trace');validate(t);results.entry_fixture={canister:canister.toText(),trace:t};
 eq(t.executions.map(x=>x.api_type),['update','non replicated query','update','update','reply callback','update','global timer','update'],'physical update/query/selfcall/callback/timer/trap entries');
 eq(t.executions[0].accessed_pages,[[0,1],[5,6],[9,10]],'known update accesses');eq(t.executions[0].dirty_pages,[[0,1],[9,10]],'known update dirty');
 eq(t.executions[1].dirty_pages_tracked,false,'ordinary query dirty ignored');eq(t.executions[1].dirty_pages,[],'query dirty empty');
 eq(t.executions[4].call_context_id,t.executions[2].call_context_id,'reply shares origin call context');
 eq(t.executions[4].dirty_pages,[[20,21]],'callback owns distinct dirty region');eq(t.executions[6].dirty_pages,[[30,31]],'timer owns distinct dirty region');eq(t.executions[7].outcome,'error','trap remains recorded');eq(t.executions[7].dirty_pages,[[40,41]],'trapped dirty attempt visible');
 results.passed=true;results.scope='Experimental custom server. Existing original wasm64 body calibration off/on; native heap traces. Composite-query, DTS and install/upgrade boundaries source-reviewed only.';
}catch(error){results.passed=false;results.error=String(error.stack??error);throw error;}
finally{results.finished=new Date().toISOString();results.afterPins=await Promise.all([binary,entry,charge,...launch.sources.map(x=>x.path)].map(pin));await writeFile(join(output,'results.json'),json(results));await session.shutdown();}
console.log(json({passed:results.passed,checks:checks.length,output}));
