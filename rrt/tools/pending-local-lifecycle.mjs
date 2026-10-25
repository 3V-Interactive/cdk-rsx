// Opt-in unchanged local pending work; physical and uncertain work still reject.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL} from 'node:url';
const option = name => process.argv.find(v => v.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => { const v=option(name); assert.ok(v,`Missing --${name}`); return resolve(v); };
const source=required('runtime-root'), output=required('output'), binary=required('pocket-ic');
const within=relative(join(source,'rrt/tmp'),output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'));
const load=p=>import(pathToFileURL(join(source,p)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit}=await load('cdk-rsx/ver1/tools/wire-client.mjs');
const sha=b=>createHash('sha256').update(b).digest('hex');
const json=x=>JSON.stringify(x,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const artifacts={},checks=[],failures=[],snapshots={};
await mkdir(output,{recursive:false});
for (const name of ['v1','v2','bad-definition','bad-namespace']) {
  const stem=required(name), {manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
}
const picPackage=JSON.parse(await readFile(join(source,'tests/pocketic/node_modules/@dfinity/pic/package.json'),'utf8'));
assert.equal(picPackage.version,'0.16.1');
const session=await createSession({stateDirectory: join(source, 'rrt/tmp/pocketic-state'), binary,subnets:1}), {pic}=session;
const pass=name=>{checks.push(name);console.log(name)};
const actor=(id,artifact)=>createWireActor({pic,canisterId:id,interface:artifact.iface});
const wf=async(app,id)=>(await app.workflow(id))?.some;
async function until(name,test) {
  for(let round=0;round<200;round++) {if(await test()) return; await pic.tick()}
  throw new Error(`did not settle: ${name}`);
}
const keep=async(id,artifact)=>{
  // Install-code debit refills per scheduler round. Keep the IC clock fixed:
  // these empty rounds neither refresh nor consume the saved local deadline.
  for(let round=0;round<16;round++) await pic.tick();
  return pic.upgradeCanister({canisterId:id,wasm:gzipSync(artifact.wasm),
  arg:encodeWireInit(artifact.iface,[]),
  upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
};
async function rejected(name,pattern,op) {
  await assert.rejects(op,error=>{const text=String(error);failures.push({name,error:text});return pattern.test(text)});
}
try {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(artifacts.v1.wasm),arg:encodeWireInit(artifacts.v1.iface,[])});
  let app=actor(id,artifacts.v1);
  assert.equal(await app.revision(),1);
  assert.equal(await app.driver_ordinal(),'DriverId { serial: 0, slot: 0 }');
  const wake=(await app.now())+600_000_000_000n;
  const local=await app.launch(wake);
  await until('saved local wait',async()=>(await wf(app,local))?.phase==='Waiting');
  const saved=snapshots.local=await wf(app,local), localCounts=await app.state();
  assert.equal(saved.wake.some,wake); assert.equal(saved.attempt,0);
  assert.equal(localCounts.pending,1); assert.equal(localCounts.logical,0); assert.equal(localCounts.physical,0);
  assert.equal(localCounts.local_upgrade_error,null);
  pass('pending local wait has exact saved identity and deadline with zero physical work');

  await app.controls(false,false,true);
  const beforeTrap=await app.state();
  await rejected('late restore rollback',/intentional pending-local restore rollback/,()=>keep(id,artifacts.v1));
  assert.deepEqual(await wf(app,local),saved); assert.deepEqual(await app.state(),beforeTrap);
  assert.equal(await app.revision(),1);
  pass('late restore trap rolls back old-code teardown, rebound services and retained writes');
  await app.controls(false,false,false);
  await keep(id,artifacts.v1); app=actor(id,artifacts.v1);
  assert.deepEqual(await wf(app,local),saved); assert.deepEqual(await app.state(),localCounts);
  pass('exact-artifact KEEP preserves pending local work and rebuilds its controller');

  await keep(id,artifacts.v2); app=actor(id,artifacts.v2);
  assert.equal(await app.revision(),2); assert.equal(await app.driver_ordinal(),'DriverId { serial: 1, slot: 1 }');
  assert.deepEqual(await wf(app,local),saved); assert.deepEqual(await app.state(),localCounts);
  pass('new executable with reordered driver registration restores the same durable workflow identities');
  await rejected('changed definition',/Canister trapped: unreachable[\s\S]*CanisterTrapped/,
    ()=>keep(id,artifacts['bad-definition']));
  assert.equal(await app.revision(),2); assert.equal(await app.driver_ordinal(),'DriverId { serial: 1, slot: 1 }');
  assert.deepEqual(await wf(app,local),saved); assert.deepEqual(await app.state(),localCounts);
  pass('compiled changed-definition catalog rejects before retained root interpretation');
  await rejected('changed namespace',/local-work KEEP definition differs/,
    ()=>keep(id,artifacts['bad-namespace']));
  assert.equal(await app.revision(),2);
  assert.deepEqual(await wf(app,local),saved); assert.deepEqual(await app.state(),localCounts);
  pass('changed namespace rejects at rebind despite identical graph and source contracts');

  const millis=Number((wake-await app.now()-1_000_000n)/1_000_000n);
  assert.ok(millis>1); await pic.advanceTime(millis); await pic.tick();
  assert.deepEqual(await wf(app,local),saved);
  const remaining=wake-await app.now();
  await pic.advanceTime(Number((remaining+999_999n)/1_000_000n));
  await until('original deadline resumes',async()=>(await wf(app,local))?.status===`Succeeded(${wake})`);
  const completed=snapshots.localCompleted=await wf(app,local);
  assert.equal(completed.id,saved.id); assert.equal(completed.created,saved.created);
  assert.equal(completed.input,wake);
  assert.ok(completed.finished.some>=wake && completed.finished.some<wake+1_000_000n);
  assert.equal((await app.state()).pending,0);
  pass('restored timer fires at or after the original absolute deadline without refreshing or duplicating work');

  await app.controls(true,true,false);
  const remote=await app.launch(18_446_744_073_709_551_615n);
  await until('live native call',async()=>{const s=await app.state();return s.physical===1&&s.native_calls===1n});
  const calling=snapshots.calling=await wf(app,remote);
  assert.equal(calling.phase,'Calling'); assert.equal(calling.attempt,1);
  await rejected('live physical callback',/requires drained callbacks and executor tasks/,
    ()=>keep(id,artifacts.v2));
  assert.deepEqual(await wf(app,remote),calling); assert.equal((await app.state()).native_calls,1n);
  pass('SDK callback and executor gate still rejects a live physical handler');

  await app.controls(false,true,false);
  await until('uncertain physically idle workflow',async()=>{
    const w=await wf(app,remote), s=await app.state();
    return w?.phase.startsWith('Blocked(')&&w.uncertain&&s.logical===0&&s.physical===0;
  });
  const uncertain=snapshots.uncertain=await wf(app,remote), idleCounts=await app.state();
  assert.equal(idleCounts.sentinel,0n); assert.equal(idleCounts.native_calls,1n);
  assert.deepEqual(uncertain.key,calling.key); assert.equal(uncertain.attempt,calling.attempt);
  assert.deepEqual(uncertain.request,calling.request);
  await rejected('uncertain with zero physical calls',/nonlocal or uncertain nodes/,()=>keep(id,artifacts.v2));
  assert.deepEqual(await wf(app,remote),uncertain); assert.deepEqual(await app.state(),idleCounts);
  pass('uncertain addressed request stays pinned and rejects KEEP after physical counts reach zero');
  await app.controls(false,false,false); await app.reconcile(remote,700n);
  await until('explicit original-operation reconciliation',async()=>(await wf(app,remote))?.status==='Succeeded(700)');
  const drained=await app.state(), reconciled=await wf(app,remote);
  assert.equal(drained.pending,0); assert.equal(drained.native_calls,1n); assert.equal(drained.sentinel,0n);
  await keep(id,artifacts.v2); app=actor(id,artifacts.v2);
  assert.deepEqual(await app.state(),drained); assert.deepEqual(await wf(app,remote),reconciled);
  pass('explicit reconciliation permits KEEP without reissuing the saved remote operation');
  await writeFile(join(output,'result.json'),json({status:'PASS',checks,failures,snapshots,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    clientVersion:picPackage.version,preUpgradeIdleRounds:16,artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,
      {commit:a.manifest.commit,
       wasm_sha256:sha(a.wasm),files_checked:a.filesChecked}])) ,
    runner_sha256:sha(await readFile(new URL(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),json({status:'FAIL',checks,failures,snapshots,error:String(error)}));
  throw error;
} finally {await session.shutdown()}
