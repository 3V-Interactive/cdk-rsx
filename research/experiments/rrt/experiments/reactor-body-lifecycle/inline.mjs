import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {execFileSync} from 'node:child_process';
import {resolve} from 'node:path';
const [outputArg,toolRootArg]=process.argv.slice(2);
assert.ok(outputArg&&toolRootArg,'usage: node inline.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT');
const base=resolve(toolRootArg),out=resolve(outputArg),stem='rrt-reactor-probe';
const {IDL}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js`));
const {Principal}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js`));
const {createSession}=await import(pathToFileURL(`${base}/rrt/bench/chat-rsx/bench/session.mjs`));
const hash=b=>createHash('sha256').update(b).digest('hex'),json=(_,v)=>typeof v==='bigint'?v.toString():ArrayBuffer.isView(v)?Array.from(v):v;
const artifacts={};
for(const name of ['v1','v2']){
 const dir=`${out}/${name}`,lines=(await readFile(`${dir}/${stem}.SHA256SUMS`,'utf8')).trimEnd().split('\n');assert.equal(lines.length,6);
 for(const line of lines){const [h,file]=line.split('  ');assert.equal(hash(await readFile(`${dir}/${file}`)),h);}
 const bytes=await readFile(`${dir}/${stem}.wasm`);artifacts[name]={bytes,path:`${dir}/${stem}.wasm`,sha256:hash(bytes)};
}
assert.notEqual(artifacts.v1.sha256,artifacts.v2.sha256);
const binding=`${out}/inline-bindings.mjs`;await writeFile(binding,execFileSync('didc',['bind',`${out}/v1/${stem}.did`,'--target','js']));const defs=await import(pathToFileURL(binding));
const owner=Principal.fromUint8Array(Uint8Array.of(10,1)),binary=`${base}/ver1/tmp/pocketic16/pocket-ic`;
const session=await createSession({binary,subnets:1}),{pic}=session;const checks=[];let passed=false,failure,trap;const t=performance.now();
async function install(){const id=await pic.createCanister({sender:owner,cycles:100_000_000_000_000n});await pic.installCode({sender:owner,canisterId:id,wasm:gzipSync(artifacts.v1.bytes),arg:IDL.encode(defs.init({IDL}),[])});const actor=pic.createActor(defs.idlFactory,id);actor.setPrincipal(owner);return {id,actor};}
async function keep(id){await pic.stopCanister({sender:owner,canisterId:id});await pic.upgradeCanister({sender:owner,canisterId:id,wasm:gzipSync(artifacts.v2.bytes),arg:IDL.encode([],[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});await pic.startCanister({sender:owner,canisterId:id});}
const bytes=Buffer.from(Array.from({length:198},(_,n)=>n%251));
function exact(values){assert.equal(values.length,2);for(const item of values){assert.equal(item.length,1);assert.deepEqual(Buffer.from(item[0].Reply),bytes);}}
try{
 const publisher=await install(),recipient=await install();await publisher.actor.add_peer(recipient.id);await recipient.actor.add_peer(publisher.id);
 const addresses=await recipient.actor.open_events(publisher.id,2);const before=await publisher.actor.publication_stats();
 try{await publisher.actor.hold_publication(addresses,198,1,true);}catch(e){trap=String(e);}
 assert.ok(trap);assert.match(trap,/intentional rollback after shared publication fanout/);assert.deepEqual(await publisher.actor.publication_stats(),before);assert.deepEqual(await recipient.actor.inspect_events(addresses),[[],[]]);checks.push({name:'newly_inline198_post_scope_abort_preserves_empty_publication_and_waiting_mailboxes'});
 await publisher.actor.hold_publication(addresses,198,1,false);const held=await publisher.actor.publication_stats();assert.equal(held[1],1n);assert.equal(held[3],1n);assert.deepEqual(await recipient.actor.inspect_events(addresses),[[],[]]);
 await keep(publisher.id);let turns=0;
 for(;turns<100;turns++){await pic.advanceTime(10);await pic.tick();const values=await recipient.actor.inspect_events(addresses),s=await publisher.actor.publication_stats();if(values.every(x=>x.length===1)&&s[1]===0n&&s[2]===0n&&s[3]===0n)break;}
 assert.ok(turns<100);exact(await recipient.actor.inspect_events(addresses));const pubSnapshot=await publisher.actor.snapshot();assert.equal(pubSnapshot[5],0);assert.equal(pubSnapshot[6],0);checks.push({name:'partial_inline_publication_and_first_outbox_survive_changed_binary_KEEP_with_exact198B_fanout',held,drain_ticks:turns+1,after:await publisher.actor.publication_stats()});
 await keep(recipient.id);exact(await recipient.actor.inspect_events(addresses));checks.push({name:'newly_inline_completed_mailboxes_survive_recipient_changed_binary_KEEP'});
 exact(await recipient.actor.consume_events(addresses));assert.deepEqual(await recipient.actor.consume_events(addresses),[[],[]]);assert.deepEqual(await recipient.actor.inspect_events(addresses),[[],[]]);assert.equal((await recipient.actor.publication_stats())[4],0n);checks.push({name:'both_inline_bodies_consume_once_and_last_mailboxes_detach'});passed=true;
}catch(e){failure=String(e.stack??e);throw e;}finally{
 const receipt={passed,failure,checks,trap,body_bytes:198,operation_bytes:257,scope:'Host-only newly-inline boundary lifecycle on existing final623 binaries; partial publication/outbox and completion mailboxes, post-root-finalization abort and two changed-binary KEEP upgrades. Exact returned bytes and consume-once checked; no performance claim.',artifacts:Object.fromEntries(Object.entries(artifacts).map(([k,{bytes,...v}])=>[k,{...v,bytes:bytes.length}])),runner:{path:import.meta.filename,sha256:hash(await readFile(import.meta.filename))},session_helper_sha256:hash(await readFile(`${base}/rrt/bench/chat-rsx/bench/session.mjs`)),server_sha256:hash(await readFile(binary)),wall_millis:performance.now()-t};await writeFile(`${out}/inline-positive.json`,JSON.stringify(receipt,json,2)+'\n');await session.shutdown();console.log(JSON.stringify({passed,checks:checks.length,wall_millis:receipt.wall_millis}));
}
