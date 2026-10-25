// Real SDK call_on_cleanup gates. No manual ingress callback impersonation.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const [artifactArg, outputArg, sourceArg=fileURLToPath(new URL('../../',import.meta.url))] = process.argv.slice(2);
assert.ok(artifactArg && outputArg, 'usage: callback-safety.mjs ARTIFACT_DIR OUTPUT_DIR [TOOLS_ROOT]');
const artifact=resolve(artifactArg), output=resolve(outputArg), source=resolve(sourceArg);
assert.ok(output.startsWith(join(source,'rrt/tmp/')));
const load=relative=>import(pathToFileURL(join(source,relative)));
const {createSession}=await load('rrt/bench/chat-rsx/bench/session.mjs');
const {createWireActor,encodeWireInit}=await load('ver1/tools/wire-client.mjs');
const {verifyBuild}=await load('rrt/bench/chat-rsx/scripts/verify-build.mjs');
const {manifest,filesChecked}=await verifyBuild(join(artifact,'manifest.json'));
assert.equal(manifest.app,'callback-probe');
const iface=JSON.parse(await readFile(join(artifact,'reactor_cell.wire.json'),'utf8'));
const wasm=await readFile(join(artifact,'reactor_cell.wasm'));
const init=encodeWireInit(iface,[]);
const session=await createSession({binary:manifest.server.path,subnets:1});
const {pic}=session, checks=[], rejections=[], snapshots={};
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const record=name=>{checks.push(name); console.log(name);};
await mkdir(output,{recursive:false});
console.log(JSON.stringify({owned_instance:pic.client.instancePath,server:process.env.RRT_PIC_SERVER_URL}));
async function until(name,test) {
  for(let round=0;round<250;round++) {
    if(await test()) return;
    await pic.tick();
  }
  throw new Error(`callback gate did not settle: ${name}`);
}
async function install() {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(wasm),arg:init});
  return {id,actor:createWireActor({pic,canisterId:id,interface:iface})};
}
const control=(cell,flags={})=>cell.actor.controls(!!flags.reject,!!flags.hold,!!flags.exchange,!!flags.native);
const workflow=async(cell,id)=>(await cell.actor.workflow(id))?.some;
const calls=(state,input)=>state.native_calls.find(([key])=>key===input)?.[1]??0n;
const keep=cell=>pic.upgradeCanister({canisterId:cell.id,wasm:gzipSync(wasm),arg:init,
  upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
async function rejectedKeep(cell,expected) {
  await assert.rejects(()=>keep(cell),error=>{
    const message=String(error); rejections.push(message); return expected.test(message);
  });
}
async function physicallyIdle(cell) {
  await until('all physical permits return',async()=>{
    const s=await cell.actor.state(); return s.physical===0 && s.active===0 && s.callback_units===0 && s.permits===0;
  });
}
async function succeeded(cell,id,value) {
  await until(`workflow${id} succeeds`,async()=>(await workflow(cell,id))?.status===`Succeeded(${value})`);
}
async function blocked(cell,id) {
  await until(`workflow${id} blocked`,async()=>{
    const w=await workflow(cell,id), s=await cell.actor.state();
    return w?.phase.startsWith('Blocked(') && w.uncertain && s.logical===0 && s.physical===0;
  });
}
const identity=w=>({key:w.key,attempt:w.attempt,request:w.request,route:w.route,canister:w.canister,caller:w.caller,expires:w.expires});
let sender,peer;
try {
  sender=await install(); peer=await install();
  await sender.actor.add_peer(peer.id); await peer.actor.add_peer(sender.id);
  await control(peer,{reject:true});
  await sender.actor.send(Uint8Array.of(11,12,13));
  await until('rejected real exchange releases permit',async()=>{
    const s=await sender.actor.state(); return s.rejected_exchanges===1n && s.active===0 && s.callback_units===0;
  });
  const rejected=snapshots.rejectedExchange=await sender.actor.state();
  assert.equal(rejected.outgoing,1n); assert.equal(rejected.prepared,1n);
  assert.equal((await peer.actor.state()).deliveries,0n);
  await control(peer); await pic.advanceTime(1_100);
  await until('saved rejected exchange retried',async()=>
    (await sender.actor.state()).outgoing===0n && (await peer.actor.state()).deliveries===1n);
  const retried=await sender.actor.state();
  assert.equal(retried.prepared,2n); assert.deepEqual(retried.packet,rejected.packet);
  record('real rejected exchange retries the exact packet/sequence/origin and dispatches once');

  await control(sender,{exchange:true});
  await sender.actor.send(Uint8Array.of(21,22));
  await until('real acknowledgement trap cleanup',async()=>{
    const s=await sender.actor.state(); return s.exchange_cleanups===1n && s.active===0 && s.callback_units===0;
  });
  await until('receiver dispatched trapped-ack frame',async()=>(await peer.actor.state()).deliveries===2n);
  const cleanup=snapshots.exchangeCleanup=await sender.actor.state();
  assert.equal(cleanup.sentinel,0n); assert.equal(cleanup.outgoing,1n); assert.equal(cleanup.prepared,1n);
  assert.equal(cleanup.permits,0);
  await rejectedKeep(sender,/requires drained addressed transport/);
  assert.deepEqual(await sender.actor.state(),cleanup);
  record('real Reactor callback trap rolls back mutation; cleanup opens a fresh frame and returns permits once');
  await control(sender); await pic.advanceTime(1_100);
  await until('original trapped-ack packet drains',async()=>(await sender.actor.state()).outgoing===0n);
  const exchangeDone=await sender.actor.state();
  assert.equal(exchangeDone.exchange_cleanups,1n); assert.equal(exchangeDone.prepared,2n);
  assert.deepEqual(exchangeDone.packet,cleanup.packet);
  assert.equal((await peer.actor.state()).deliveries,2n);
  assert.deepEqual((await peer.actor.state()).delivered,Uint8Array.of(11,12,13,21,22));
  record('pending transport KEEP rejects atomically; original retry later drains without duplicate dispatch');

  await control(peer,{hold:true}); await control(sender,{native:true});
  const native=await sender.actor.launch(1n);
  await until('real native response held in peer',async()=>{
    const s=await sender.actor.state(), p=await peer.actor.state(); return s.physical===1 && calls(p,1n)===1n;
  });
  const calling=snapshots.nativeCalling=await workflow(sender,native);
  assert.equal(calling.phase,'Calling'); assert.equal(calling.attempt,1);
  assert.equal(calling.uncertain,false);
  assert.deepEqual(calling.request,Uint8Array.of(1,0,0,0,0,0,0,0));
  await rejectedKeep(sender,/requires drained callbacks and executor tasks/);
  assert.deepEqual(await workflow(sender,native),calling);
  record('live native callback KEEP rejects and preserves exact original Calling/request/deadline');
  await control(peer);
  await blocked(sender,native); await physicallyIdle(sender);
  const nativeBlocked=snapshots.nativeBlocked=await workflow(sender,native);
  assert.deepEqual(identity(nativeBlocked),identity(calling));
  assert.equal((await sender.actor.state()).sentinel,0n);
  assert.equal(calls(await peer.actor.state(),1n),1n);
  for(let n=0;n<8;n++) await pic.tick();
  assert.deepEqual(await workflow(sender,native),nativeBlocked);
  await rejectedKeep(sender,/requires full business and transport drain/);
  assert.deepEqual(await workflow(sender,native),nativeBlocked);
  record('native mapper callback trap rolls back sentinel; cleanup reports uncertainty and releases logical/physical slots once');
  await control(sender);
  const next=await sender.actor.launch(2n); await succeeded(sender,next,102n); await physicallyIdle(sender);
  assert.deepEqual(await workflow(sender,native),nativeBlocked);
  assert.equal(calls(await peer.actor.state(),1n),1n); assert.equal(calls(await peer.actor.state(),2n),1n);
  record('capacity-one native slot is reusable while original uncertain request remains unchanged and unretried');
  await sender.actor.reconcile(native,101n); await succeeded(sender,native,101n); await physicallyIdle(sender);
  const beforeNativeKeep=await sender.actor.state(); assert.equal(beforeNativeKeep.pending,0);
  await keep(sender); assert.deepEqual(await sender.actor.state(),beforeNativeKeep);
  record('explicit original-operation reconciliation permits drained KEEP and preserved state');

  await control(peer,{hold:true});
  const handler=await sender.actor.launch(3n);
  await until('handler holds physical call',async()=>
    (await sender.actor.state()).physical===1 && calls(await peer.actor.state(),3n)===1n);
  const handlerCalling=await workflow(sender,handler);
  await control(peer); await blocked(sender,handler); await physicallyIdle(sender);
  const handlerBlocked=snapshots.handlerBlocked=await workflow(sender,handler);
  assert.deepEqual(identity(handlerBlocked),identity(handlerCalling));
  const handlerClean=await sender.actor.state(); assert.equal(handlerClean.handler_cleanups,1n); assert.equal(handlerClean.sentinel,0n);
  await sender.actor.reconcile(handler,103n); await succeeded(sender,handler,103n); await physicallyIdle(sender);
  record('real handler callback trap drops owned future in recovery, opens a fresh frame and finalizes Unknown once');

  await control(peer,{hold:true});
  const early=await sender.actor.launch(4n);
  await succeeded(sender,early,104n);
  await until('early sink keeps handler physical lifetime',async()=>
    (await sender.actor.state()).physical===1 && calls(await peer.actor.state(),4n)===1n);
  const earlyState=await sender.actor.state(); assert.equal(earlyState.logical,0); assert.equal(earlyState.pending,0);
  await rejectedKeep(sender,/requires drained callbacks and executor tasks/);
  await control(peer); await physicallyIdle(sender);
  assert.equal((await workflow(sender,early)).status,'Succeeded(104)');
  assert.equal((await sender.actor.state()).handler_cleanups,2n);
  assert.equal((await sender.actor.state()).sentinel,0n);
  record('early handler sink ends logical work; callback trap retains result and releases only physical lifetime');

  const missing=await sender.actor.launch(5n); await blocked(sender,missing); await physicallyIdle(sender);
  assert.equal((await sender.actor.state()).handler_cleanups,2n);
  await sender.actor.reconcile(missing,105n); await succeeded(sender,missing,105n); await physicallyIdle(sender);
  record('normal handler return without sink reports Unknown and releases physical slot without trap cleanup');
  const finalBefore=await sender.actor.state(); assert.equal(finalBefore.pending,0);
  await keep(sender); assert.deepEqual(await sender.actor.state(),finalBefore);
  const post=await sender.actor.launch(2n); await succeeded(sender,post,102n); await physicallyIdle(sender);
  assert.equal(calls(await peer.actor.state(),2n),2n);
  record('drained KEEP after callback recovery rebinds services and accepts a fresh real native operation');
  snapshots.final=await sender.actor.state(); snapshots.peer=await peer.actor.state();
  await writeFile(join(output,'actual-ic.json'),stringify({checks,rejections,snapshots,
    source_commit:manifest.commit,wasm_sha256:manifest.wasmSha256,filesChecked,
    server:manifest.server,serverUrl:process.env.RRT_PIC_SERVER_URL,ownedInstance:pic.client.instancePath,
    runner_sha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex')}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({error:String(error),stack:error.stack,checks,rejections,snapshots,
    sender:sender?await sender.actor.state().catch(String):null,
    peer:peer?await peer.actor.state().catch(String):null}));
  throw error;
} finally { await session.shutdown(); }
