import assert from 'node:assert/strict';
import {readFile,mkdir,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {IDL} from '/srv/shared/code/icrustmem/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js';
import {Principal} from '/srv/shared/code/icrustmem/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js';
import {createSession} from '/srv/shared/code/icrustmem/rrt/bench/chat-rsx/bench/session.mjs';

const root='/srv/shared/code/icrustmem';
const output=`${root}/rrt/tmp/perf-round1/ranked-edge-safety`;
const candidate=`${output}/rrt-native-safety-canister.wasm`;
const old=`${root}/rrt/tmp/native-safety/v1/rrt-native-safety-canister.wasm`;
const binary=`${root}/ver1/tmp/pocketic16/pocket-ic`;
const owner=Principal.fromUint8Array(Uint8Array.of(10,1));
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const json=(_,v)=>typeof v==='bigint'?v.toString():ArrayBuffer.isView(v)?Array.from(v):v;
const definitions=await import(pathToFileURL(`${output}/safety.idl.mjs`));
const oldDefinitions=await import(pathToFileURL(`${output}/old.idl.mjs`));
const wasm=await readFile(candidate),oldWasm=await readFile(old);
const originalReceipt=JSON.parse(await readFile(`${root}/rrt/research/qualification/native-safety-ic.json`,'utf8'));
assert.equal(originalReceipt.artifacts[0].sha256,hash(oldWasm));
const request=IDL.Record({canister_id:IDL.Principal});
const statusType=IDL.Record({memory_size:IDL.Nat,module_hash:IDL.Opt(IDL.Vec(IDL.Nat8))});
const started=performance.now(),session=await createSession({binary,subnets:1});
const checks=[],failures=[];
const check=(name,details={})=>{checks.push({name,...details});console.log(JSON.stringify({phase:'passed',name,...details},json));};
const {pic}=session;
async function status(id){const r=await pic.client.updateCall({canisterId:Principal.managementCanister(),sender:owner,effectivePrincipal:{canisterId:id},method:'canister_status',payload:new Uint8Array(IDL.encode([request],[{canister_id:id}]))});return IDL.decode([statusType],r.body)[0];}
async function install(bytes,defs){const id=await pic.createCanister({sender:owner,cycles:100_000_000_000_000n});await pic.installCode({sender:owner,canisterId:id,wasm:gzipSync(bytes),arg:IDL.encode(defs.init({IDL}),[])});const actor=pic.createActor(defs.idlFactory,id);actor.setPrincipal(owner);return {id,actor};}
async function reject(body,pattern){let failure;try{await body()}catch(e){failure=String(e)}assert.ok(failure,'operation must reject');assert.match(failure,pattern);failures.push(failure);return failure;}
async function upgrade(id,bytes){await pic.upgradeCanister({sender:owner,canisterId:id,wasm:gzipSync(bytes),arg:IDL.encode([],[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});}
async function keep(id,bytes){await pic.stopCanister({sender:owner,canisterId:id});await upgrade(id,bytes);await pic.startCanister({sender:owner,canisterId:id});}
try{
 const {id,actor}=await install(wasm,definitions);
 assert.equal((await actor.snapshot()).payload.length,0);
 await actor.populate(4n,1_100_001,17,false);
 const populated=await actor.snapshot(),child=populated.shared_identity[0];
 assert.equal(populated.version,1);assert.equal(populated.enabled,true);assert.equal(populated.status,'ready');assert.deepEqual(populated.accepted,[true]);assert.equal(populated.amount,4n);
 assert.deepEqual(Buffer.from(populated.payload),Buffer.from(Uint8Array.from({length:1_100_001},(_,i)=>(i^4)&255)));
 assert.deepEqual(populated.labels,Array.from({length:17},(_,i)=>`label-4-${i}-stored-in-external-bytes`));
 assert.deepEqual(populated.aliases,[[1n,child],[2n,child]]);assert.deepEqual(Array.from(populated.queued),[child]);
 check('fresh_format11_segmented_bytes_labels_and_shared_aliases',{payloadBytes:populated.payload.length,labels:17,sharedIdentity:child});
 await actor.move_alias();await actor.detach_one();await actor.change_shared(900n);
 let committed=await actor.snapshot();assert.deepEqual(committed.aliases,[[3n,child]]);assert.deepEqual(committed.shared_amount,[900n]);check('move_partial_detach_and_shared_child_mutation');
 const inline=Uint8Array.from({length:32},()=>0xab),external=Uint8Array.from({length:40},()=>0xcd);
 await actor.set_number(inline,false);await reject(()=>actor.set_number(external,true),/intentional numeric publication rollback/);assert.deepEqual(Buffer.from((await actor.snapshot()).number),Buffer.from(inline));
 await actor.set_number(external,false);await reject(()=>actor.set_number(inline,true),/intentional numeric publication rollback/);assert.deepEqual(Buffer.from((await actor.snapshot()).number),Buffer.from(external));check('inline_external_numeric_replacement_traps_rollback');
 committed=await actor.snapshot();const before=await status(id);
 await reject(()=>actor.populate(11n,1_260_000,31,true),/intentional native publication rollback/);
 assert.deepEqual(await actor.snapshot(),committed);assert.equal((await status(id)).memory_size,before.memory_size);check('late_endpoint_trap_restores_values_identity_and_memory_size');
 await keep(id,wasm);assert.deepEqual(await actor.snapshot(),committed);await actor.change_shared(901n);const saved=await actor.snapshot();assert.deepEqual(saved.shared_amount,[901n]);check('format11_keep_and_post_keep_shared_write');
 const beforeOld=await status(id);await pic.stopCanister({sender:owner,canisterId:id});await reject(()=>upgrade(id,oldWasm),/memory operation rejected: UnsupportedFormat/);await pic.startCanister({sender:owner,canisterId:id});assert.deepEqual(await actor.snapshot(),saved);assert.deepEqual((await status(id)).module_hash,beforeOld.module_hash);check('format11_to10_rejected_atomically_state_and_module_hash_preserved');
 const oldFixture=await install(oldWasm,oldDefinitions);await oldFixture.actor.populate(7n,47,3,false);await oldFixture.actor.move_alias();const oldSaved=await oldFixture.actor.snapshot(),oldStatus=await status(oldFixture.id);await pic.stopCanister({sender:owner,canisterId:oldFixture.id});await reject(()=>upgrade(oldFixture.id,wasm),/memory operation rejected: UnsupportedFormat/);await pic.startCanister({sender:owner,canisterId:oldFixture.id});assert.deepEqual(await oldFixture.actor.snapshot(),oldSaved);assert.deepEqual((await status(oldFixture.id)).module_hash,oldStatus.module_hash);await oldFixture.actor.change_shared(777n);assert.deepEqual((await oldFixture.actor.snapshot()).shared_amount,[777n]);check('format10_to11_rejected_atomically_state_and_module_hash_preserved_with_post_rejection_write');
 await actor.populate(5n,13,0,false);const replaced=await actor.snapshot(),replacement=replaced.shared_identity[0];assert.notEqual(replacement,child);assert.equal(replaced.payload.length,13);assert.deepEqual(replaced.labels,[]);assert.deepEqual(replaced.aliases,[[1n,replacement],[2n,replacement]]);assert.deepEqual(Array.from(replaced.queued),[replacement]);await actor.change_shared(902n);const afterReplacement=await actor.snapshot();await keep(id,wasm);assert.deepEqual(await actor.snapshot(),afterReplacement);check('replace_previous_graph_and_second_keep_preserve_new_aliases');
 const final=await actor.snapshot();const receipt={scope:'Focused actualIC ranked-edge qualification of frozen4f255682; ordinary native-safety V1 endpoints, freshformat11, KEEP11to11, mixedalias/late-trap cases and botholdformatrejectiondirections. No fullRRT or performanceclaim.',passed:true,checks,expectedRejections:failures,sourceBuild:JSON.parse(await readFile(`${output}/source-build-receipt.json`,'utf8')),artifacts:[{path:candidate,bytes:wasm.length,sha256:hash(wasm)},{path:old,bytes:oldWasm.length,sha256:hash(oldWasm)}],pocketIc:{binary,sha256:hash(await readFile(binary))},harness:{path:import.meta.filename,sha256:hash(await readFile(import.meta.filename)),source:await readFile(import.meta.filename,'utf8')},wallMillis:performance.now()-started,final:{sharedIdentity:final.shared_identity,sharedAmount:final.shared_amount,payloadBytes:final.payload.length,labels:final.labels.length,aliases:final.aliases,queued:final.queued}};
 await writeFile(`${output}/actual-ic-receipt.json`,JSON.stringify(receipt,json,2)+'\n');console.log(JSON.stringify({passed:true,checks:checks.length,wallMillis:receipt.wallMillis}));
}finally{await session.shutdown()}
