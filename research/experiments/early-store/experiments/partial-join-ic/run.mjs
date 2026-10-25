// Qualified PicJS lifecycle session and fresh canonical Candid bindings.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
const [outputArg,toolsArg]=process.argv.slice(2);assert.ok(outputArg&&toolsArg);
const output=resolve(outputArg),tools=resolve(toolsArg);
const {IDL}=await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js`));
const {Principal}=await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js`));
const {createSession}=await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`));
const hash=b=>createHash('sha256').update(b).digest('hex'),json=(_,v)=>typeof v==='bigint'?v.toString():v;
const build=JSON.parse(await readFile(`${output}/build-receipt.json`));assert.equal(build.source_unchanged,true);
const artifacts={};
for(const name of ['v1','replacement']){
 const dir=`${output}/${name}`,stem='partial-join-lifecycle';
 const meta=JSON.parse(await readFile(`${dir}/${stem}.build.json`));assert.equal(meta.cargo_fingerprint,'content');assert.equal(meta.candid_source,"root::candid() from the application's native rlib");
 const marker=(await readFile(`${dir}/${stem}.SHA256SUMS`,'utf8')).trimEnd().split('\n');assert.equal(marker.length,6);
 for(const line of marker){const [digest,file]=line.split('  ');assert.equal(hash(await readFile(`${dir}/${file}`)),digest);}
 const bytes=await readFile(`${dir}/${stem}.wasm`);assert.equal(hash(bytes),build.artifacts.find(x=>x.revision===name).wasm_sha256);
 artifacts[name]={bytes,sha256:hash(bytes),bindings:await import(pathToFileURL(`${dir}/bindings.mjs`))};
}
assert.notEqual(artifacts.v1.sha256,artifacts.replacement.sha256);
const owner=Principal.fromUint8Array(Uint8Array.of(10,1));const binary=`${tools}/ver1/tmp/pocketic16/pocket-ic`;
const session=await createSession({binary,subnets:1});const {pic}=session;const checks=[],snapshots=[];const started=performance.now();
const expectedBytes=Buffer.from(Array.from({length:60000},(_,i)=>i%251));
const checked=(name,details={})=>{checks.push({name,...details});console.log(JSON.stringify({passed:name,...details},json));};
async function snapshot(actor,label){const values=await actor.inspect();assert.equal(values.length,1);const s=values[0];assert.deepEqual(Buffer.from(s.input_bytes),expectedBytes);assert.equal(s.input_fixed.length,128);assert.equal(s.input_fixed[0],7n);assert.ok(s.input_fixed.slice(2).every(x=>x===7n));if(s.status){assert.deepEqual(Buffer.from(s.result_bytes),expectedBytes);assert.equal(s.result_fixed.length,128);assert.equal(s.result_fixed[1],s.input_fixed[1]);assert.ok(s.result_fixed.slice(2).every(x=>x===7n));}snapshots.push({label,status:s.status,nodes:s.nodes,remaining:s.remaining,deadline:s.deadline,input_fixed:s.input_fixed,result_fixed:s.result_fixed,input_bytes_sha256:hash(Buffer.from(s.input_bytes)),result_bytes_sha256:hash(Buffer.from(s.result_bytes))});return s;}
async function keep(id,artifact){await pic.stopCanister({sender:owner,canisterId:id});await pic.upgradeCanister({sender:owner,canisterId:id,wasm:gzipSync(artifact.bytes),arg:IDL.encode([],[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});await pic.startCanister({sender:owner,canisterId:id});}
async function drain(actor){const zero=await actor.reclaim(0);assert.equal(zero[0],0n);let pending=zero[1],turns=0,units=0n;while(pending){const p=await actor.reclaim(1);assert.ok(p[0]<=1n);units+=p[0];pending=p[1];assert.ok(++turns<8192);}assert.deepEqual(await actor.reclaim(0),[0n,false]);return{initialPending:zero[1],turns,units};}
let passed=false,failure;
try{
 for(const fail of [false,true]){
  const id=await pic.createCanister({sender:owner,cycles:100_000_000_000_000n});
  await pic.installCode({sender:owner,canisterId:id,wasm:gzipSync(artifacts.v1.bytes),arg:IDL.encode(artifacts.v1.bindings.init({IDL}),[fail])});
  const actor=pic.createActor(artifacts.v1.bindings.idlFactory,id);actor.setPrincipal(owner);assert.equal(await actor.binary_revision(),1);const slot=await actor.payload_slot_bytes();assert.ok(slot>384);
  assert.equal(await actor.start(),0n);const partial=await snapshot(actor,`partial-${fail}`);assert.equal(partial.status,0);assert.equal(partial.nodes,2);assert.deepEqual(partial.remaining,[1]);assert.deepEqual(partial.deadline,[partial.input_fixed[1]]);checked('two_siblings_stored_one_waiting_with_large_fallback_Data_Error',{fail,payload_slot_bytes:slot,until:partial.input_fixed[1]});
  const partialCleanup=await drain(actor);await keep(id,artifacts.replacement);assert.equal(await actor.binary_revision(),2);const restored=await snapshot(actor,`partial-KEEP-${fail}`);assert.deepEqual(restored,partial);await actor.run();assert.deepEqual(await snapshot(actor,`before-deadline-${fail}`),partial);checked('partial_join_changed_binary_KEEP_and_original_deadline',{fail,partialCleanup});
  await pic.advanceTime(31_000);await actor.run();const done=await snapshot(actor,`completed-${fail}`);assert.equal(done.status,fail?2:1);assert.equal(done.nodes,0);assert.deepEqual(done.remaining,[]);assert.equal(done.result_fixed[0],fail?22n:112233n);checked(fail?'first_error_in_declaration_order_after_later_error_completed_first':'success_join_sees_all_three_ordered_full_payloads',{fail});
  await keep(id,artifacts.v1);assert.equal(await actor.binary_revision(),1);assert.deepEqual(await snapshot(actor,`terminal-KEEP-${fail}`),done);checked('terminal_payload_second_KEEP_preserves_full_owning_bytes',{fail});
  await actor.forget();assert.deepEqual(await actor.inspect(),[]);const cleanup=await drain(actor);checked('forget_and_budget_one_cleanup_finishes_without_lost_owners',{fail,cleanup});
 }
 passed=true;
}catch(e){failure=String(e.stack??e);throw e;}finally{
 const receipt={scope:'Actual partial-join KEEP on frozen result-pool runtime, two ordinary canonical binaries; no legacy Cell-layout upgrade or throughput claim',passed,failure,checks,snapshots,build,wall_millis:performance.now()-started,harness:{path:import.meta.filename,sha256:hash(await readFile(import.meta.filename))},sessionHelper:{path:`${tools}/rrt/bench/chat-rsx/bench/session.mjs`,sha256:hash(await readFile(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`))},pocketIc:{binary,sha256:hash(await readFile(binary))},artifacts:Object.fromEntries(Object.entries(artifacts).map(([n,a])=>[n,{sha256:a.sha256,bytes:a.bytes.length}]))};
 await writeFile(`${output}/actual-ic-receipt.json`,JSON.stringify(receipt,json,2)+'\n');await session.shutdown();console.log(JSON.stringify({passed,checks:checks.length,wall_millis:receipt.wall_millis}));
}
