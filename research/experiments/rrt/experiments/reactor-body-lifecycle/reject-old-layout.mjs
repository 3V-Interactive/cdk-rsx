import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {resolve} from 'node:path';
const [outputArg,toolRootArg,oldArtifactArg]=process.argv.slice(2);
assert.ok(outputArg&&toolRootArg&&oldArtifactArg,'usage: node reject-old-layout.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT OLD_CANONICAL_DIR');
const base=resolve(toolRootArg),output=resolve(outputArg),oldDir=resolve(oldArtifactArg);
const freshDir=`${output}/v1`;
const {IDL}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js`));
const {Principal}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js`));
const {createSession}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/bench/session.mjs`));
const sha=b=>createHash('sha256').update(b).digest('hex');
const json=(_,v)=>typeof v==='bigint'?v.toString():ArrayBuffer.isView(v)?Array.from(v):v;
const stem='rrt-reactor-probe';
const artifacts={};
for(const [name,dir] of [['old32',oldDir],['final256',freshDir]]){
 const lines=(await readFile(`${dir}/${stem}.SHA256SUMS`,'utf8')).trimEnd().split('\n');assert.equal(lines.length,6);
 for(const line of lines){const [h,file]=line.split('  ');assert.equal(sha(await readFile(`${dir}/${file}`)),h);}
 const bytes=await readFile(`${dir}/${stem}.wasm`);artifacts[name]={path:`${dir}/${stem}.wasm`,sha256:sha(bytes),bytes};
}
const {execFileSync}=await import('node:child_process');
const bindingsPath=`${output}/rejection-bindings.mjs`;
await writeFile(bindingsPath,execFileSync('didc',['bind',`${freshDir}/${stem}.did`,'--target','js']));
const defs=await import(pathToFileURL(bindingsPath));
const owner=Principal.fromUint8Array(Uint8Array.of(10,1));
const binary=`${base}/ver1/tmp/pocketic16/pocket-ic`;
const session=await createSession({binary,subnets:1});const {pic}=session;
const started=performance.now();let passed=false,rejection,failure;const checks=[];
const request=IDL.Record({canister_id:IDL.Principal});
const statusType=IDL.Record({memory_size:IDL.Nat,module_hash:IDL.Opt(IDL.Vec(IDL.Nat8))});
async function status(id){const r=await pic.client.updateCall({canisterId:Principal.managementCanister(),sender:owner,effectivePrincipal:{canisterId:id},method:'canister_status',payload:new Uint8Array(IDL.encode([request],[{canister_id:id}]))});return IDL.decode([statusType],r.body)[0];}
async function install(arm){const id=await pic.createCanister({sender:owner,cycles:100_000_000_000_000n});await pic.installCode({sender:owner,canisterId:id,wasm:gzipSync(artifacts[arm].bytes),arg:IDL.encode(defs.init({IDL}),[])});const actor=pic.createActor(defs.idlFactory,id);actor.setPrincipal(owner);return {id,actor};}
try{
 const old=await install('old32'),peer=await install('old32'),fresh=await install('final256');
 assert.deepEqual(await old.actor.snapshot(),await fresh.actor.snapshot());
 await old.actor.add_peer(peer.id);await fresh.actor.add_peer(peer.id);
 await old.actor.hold_next_send(peer.id,198);await fresh.actor.hold_next_send(peer.id,198);
 const before=await old.actor.snapshot();assert.deepEqual(before,await fresh.actor.snapshot());assert.equal(before[4],1n);assert.equal(before[5],0);
 const beforeStatus=await status(old.id);
 await pic.stopCanister({sender:owner,canisterId:old.id});
 try{await pic.upgradeCanister({sender:owner,canisterId:old.id,wasm:gzipSync(artifacts.final256.bytes),arg:IDL.encode([],[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});}catch(e){rejection=String(e);}
 assert.ok(rejection);assert.match(rejection,/SchemaMismatch/);
 await pic.startCanister({sender:owner,canisterId:old.id});assert.deepEqual(await old.actor.snapshot(),before);
 const afterStatus=await status(old.id);assert.deepEqual(afterStatus.module_hash,beforeStatus.module_hash);assert.equal(afterStatus.memory_size,beforeStatus.memory_size);
 checks.push({name:'old32_body_root_rejects_final256_before_typed_access_and_rolls_back',before,after:await old.actor.snapshot(),memory_before:beforeStatus.memory_size,memory_after:afterStatus.memory_size,module_hash_unchanged:true});
 await old.actor.hold_next_send(peer.id,304);const afterWrite=await old.actor.snapshot();assert.equal(afterWrite[4],2n);assert.equal(afterWrite[5],0);checks.push({name:'old_binary_remains_writable_with_its_original_checked_layout',afterWrite});passed=true;
}catch(e){failure=String(e.stack??e);throw e;}finally{
 const receipt={passed,failure,scope:'Attributable old32 body/map layout rejection using Reactor-only root without ValueSlot fields; separate from compact ABI-negative tests. Old canonical control is exact selected8b runtime plus the neutral screen fixture. Queued198-byte body is retained through rejected KEEP, then old binary queues304 bytes successfully. No migration or compatibility reader.',checks,rejection,artifacts:Object.fromEntries(Object.entries(artifacts).map(([k,{bytes,...v}])=>[k,{...v,bytes:bytes.length}])),runner:{path:import.meta.filename,sha256:sha(await readFile(import.meta.filename))},bindings_sha256:sha(await readFile(bindingsPath)),session_helper_sha256:sha(await readFile(`${base}/rrt/bench/chat-rsx/bench/session.mjs`)),server_sha256:sha(await readFile(binary)),wall_millis:performance.now()-started};
 await writeFile(`${output}/old-body-rejection.json`,JSON.stringify(receipt,json,2)+'\n');await session.shutdown();console.log(JSON.stringify({passed,checks:checks.length,wall_millis:receipt.wall_millis}));
}
