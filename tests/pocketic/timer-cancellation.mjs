// Physical timer/real callback qualification; no benchmark endpoint changes.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const [artifactArg, outputArg, binaryArg, sourceArg=fileURLToPath(new URL('../../',import.meta.url))] = process.argv.slice(2);
assert.ok(artifactArg && outputArg && binaryArg, 'usage: timer-cancellation.mjs ARTIFACT_STEM OUTPUT_DIR POCKET_IC [TOOLS_ROOT]');
const artifact=resolve(artifactArg), output=resolve(outputArg), source=resolve(sourceArg), binary=resolve(binaryArg);
assert.ok(output.startsWith(join(source,'tests/tmp/')));
const load=relative=>import(pathToFileURL(join(source,relative)));
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {readRawTrace}=await load('tests/pocketic/native-memory-trace.mjs');
const {manifest,filesChecked}=await verifyBuild(artifact+'.manifest.json');
assert.equal(manifest.package,'rrt-callback-probe-canister');
const iface=JSON.parse(await readFile(artifact+'.wire.json','utf8'));
const wasm=await readFile(artifact+'.wasm');
const init=encodeWireInit(iface,[]);
const session=await createSession({stateDirectory: join(source, 'tests/tmp/pocketic-state'), binary,subnets:1});
const {pic}=session, checks=[], rejections=[], snapshots={};
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const record=name=>{checks.push(name); console.log(name);};
await mkdir(output,{recursive:false});
console.log(JSON.stringify({owned_instance:pic.client.instancePath,server:process.env.RRT_PIC_SERVER_URL}));
async function until(name,test) {
  for(let round=0;round<160;round++) { if(await test()) return; await pic.tick(); }
  throw new Error(`timer gate did not settle: ${name}`);
}
async function install() {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(wasm),arg:init});
  return {id,actor:createWireActor({pic,canisterId:id,interface:iface})};
}
const traceBody=id=>({canister_id:Buffer.from(id.toUint8Array()).toString('base64')});
const keep=cell=>pic.upgradeCanister({canisterId:cell.id,wasm:gzipSync(wasm),arg:init,
  upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
const control=(cell,hold)=>cell.actor.controls(false,hold,false,false);
const calls=(state,input)=>state.native_calls.find(([key])=>key===input)?.[1]??0n;
let sender,peer;
try {
  sender=await install(); peer=await install();
  await pic.client.post('/update/start_memory_access_tracing',traceBody(sender.id));
  snapshots.cancel=await sender.actor.timer_cancel_probe();
  assert.equal(snapshots.cancel[2],0n); assert.equal(snapshots.cancel[4],2n);
  await pic.advanceTime(180_000); for(let i=0;i<8;i++) await pic.tick();
  const {trace,raw}=await readRawTrace(pic,sender.id);
  await writeFile(join(output,'cancelled-timer-trace.json.gz'),gzipSync(Buffer.from(raw)));
  assert.equal(trace.executions.filter(row=>/global.?timer/i.test(row.api_type)).length,0,
    'cancelling the last registration must not leave an empty global-timer tick');
  await pic.client.post('/update/stop_memory_access_tracing',traceBody(sender.id));
  assert.equal((await sender.actor.timer_counts()).started,0n);
  record('earliest cancellation moves the physical deadline; last/reentrant cancellation disables it with no empty global tick');

  for(const [kind,name] of [[0,'once'],[1,'repeated'],[2,'serial']]) {
    const tag=101n+BigInt(kind);
    await control(peer,true);
    await sender.actor.timer_run(peer.id,kind,tag);
    await pic.advanceTime(1_000);
    await until(`${name} native call is live`,async()=>
      (await sender.actor.timer_counts()).started===1n && calls(await peer.actor.state(),tag)===1n);
    const cancelled=snapshots[`${name}Cancelled`]=await sender.actor.timer_cancel();
    assert.deepEqual(cancelled,{started:1n,finished:0n,drops:0n,registered:false});
    await assert.rejects(()=>keep(sender),error=>{
      rejections.push(String(error)); return /requires drained callbacks and executor tasks/.test(String(error));
    });
    assert.deepEqual(await sender.actor.timer_counts(),cancelled);
    await pic.advanceTime(2_000); for(let i=0;i<8;i++) await pic.tick();
    assert.deepEqual(await sender.actor.timer_counts(),cancelled);
    assert.equal(calls(await peer.actor.state(),tag),1n);
    await control(peer,false);
    await until(`${name} physical callback returns`,async()=>{
      const counts=await sender.actor.timer_counts(); return counts.finished===1n && counts.drops===1n;
    });
    for(let i=0;i<4;i++) await pic.tick();
    await keep(sender);
    assert.deepEqual(await sender.actor.timer_counts(),{started:0n,finished:0n,drops:0n,registered:false});
    assert.equal(await sender.actor.timer_deadline(),0n);
    record(`${name} cancellation stops future dispatch without freeing its live native callback; drained KEEP succeeds`);
  }

  await sender.actor.timer_trap_probe();
  await until('one-shot trap terminal cleanup drops/cancels both captures',async()=>
    (await sender.actor.timer_counts()).drops===2n);
  for(let i=0;i<8;i++) await pic.tick();
  snapshots.trap=await sender.actor.timer_counts();
  assert.deepEqual(snapshots.trap,{started:0n,finished:0n,drops:2n,registered:false});
  assert.equal(await sender.actor.timer_deadline(),0n);
  await keep(sender);
  assert.equal(await sender.actor.timer_deadline(),0n);
  record('a real one-shot timer trap rolls back execution then terminal cleanup cancels another timer exactly once');
  await writeFile(join(output,'actual-ic.json'),stringify({checks,rejections,snapshots,
    source_commit:manifest.commit,wasm_sha256:manifest.wasmSha256,filesChecked,
    server:manifest.server,serverUrl:process.env.RRT_PIC_SERVER_URL,ownedInstance:pic.client.instancePath,
    runner_sha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex')}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({error:String(error),stack:error.stack,checks,rejections,snapshots,
    sender:sender?await sender.actor.timer_counts().catch(String):null,
    peer:peer?await peer.actor.state().catch(String):null}));
  throw error;
} finally { await session.shutdown(); }
