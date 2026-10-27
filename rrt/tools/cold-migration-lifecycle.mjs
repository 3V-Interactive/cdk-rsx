// Two exact images: declared typed predecessor, cold conversion, original timer.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL} from 'node:url';
const option = name => process.argv.find(v => v.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => { const value=option(name); assert.ok(value, `Missing --${name}`); return resolve(value); };
const source=required('runtime-root'), output=required('output'), binary=required('pocket-ic');
const within=relative(join(source,'rrt/tmp'),output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'));
const load=path=>import(pathToFileURL(join(source,path)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit}=await load('cdk-rsx/ver1/tools/wire-client.mjs');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const json=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const artifacts={}, checks=[], snapshots={}, failures=[];
await mkdir(output,{recursive:false});
for (const name of ['v1','v2']) {
  const stem=required(name), {manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
}
const picPackage=JSON.parse(await readFile(join(source,'tests/pocketic/node_modules/@dfinity/pic/package.json'),'utf8'));
assert.equal(picPackage.version,'0.16.1');
const session=await createSession({stateDirectory:join(source,'rrt/tmp/pocketic-state'),binary,subnets:1}), {pic}=session;
const pass=name=>{checks.push(name);console.log(name)};
const actor=(id,artifact)=>createWireActor({pic,canisterId:id,interface:artifact.iface});
const workflow=async(app,id)=>(await app.workflow(id))?.some;
const contracts=async app=>Object.fromEntries(Object.entries(await app.contracts()).map(([name,bytes])=>[name,Array.from(bytes)]));
async function until(name,test) {
  for(let round=0;round<200;round++) {if(await test()) return; await pic.tick()}
  throw new Error(`did not settle: ${name}`);
}
async function keep(id,artifact) {
  for(let round=0;round<16;round++) await pic.tick();
  await pic.upgradeCanister({canisterId:id,wasm:gzipSync(artifact.wasm),arg:encodeWireInit(artifact.iface,[]),
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
}
try {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(artifacts.v1.wasm),arg:encodeWireInit(artifacts.v1.iface,[])});
  let app=actor(id,artifacts.v1);
  const sourceContracts=snapshots.sourceContracts=await contracts(app);
  assert.deepEqual(sourceContracts.root,sourceContracts.previous_root);
  assert.deepEqual(sourceContracts.definition,sourceContracts.previous_definition);
  assert.deepEqual(sourceContracts.catalog,sourceContracts.previous_catalog);
  for(const digest of Object.values(sourceContracts)) assert.equal(digest.length,32);
  assert.deepEqual(await app.state(),{revision:1,carrier_bits:64,pending:0,logical:0,physical:0,callback_units:0,permits:0});
  const terminal=await app.launch(0n);
  await until('source terminal result',async()=>(await workflow(app,terminal))?.result?.some==='0');
  const beforeTerminal=snapshots.sourceTerminal=await workflow(app,terminal);
  const wake=await app.now()+20n*86_400_000_000_000n;
  const pending=await app.launch(wake);
  await until('source absolute wait',async()=>(await workflow(app,pending))?.phase==='Waiting');
  const before=snapshots.sourceWaiting=await workflow(app,pending);
  assert.equal(before.version,1); assert.equal(before.step.some,0); assert.equal(before.wake.some,wake);
  assert.equal(before.input,String(wake)); assert.equal(before.attempt,0); assert.equal(before.uncertain,false);
  assert.equal(before.retained_events,0n);
  await pic.advanceTime(5*86_400_000); await pic.tick();
  assert.deepEqual(await workflow(app,pending),before);
  pass('old image retains an absolute twenty-day local wait with no tasks, effects or trace recording');
  await keep(id,artifacts.v2); app=actor(id,artifacts.v2);
  const state=await app.state(), after=snapshots.targetWaiting=await workflow(app,pending);
  const targetContracts=snapshots.targetContracts=await contracts(app);
  assert.deepEqual(targetContracts.previous_root,sourceContracts.root);
  assert.deepEqual(targetContracts.previous_definition,sourceContracts.definition);
  assert.deepEqual(targetContracts.previous_catalog,sourceContracts.catalog);
  assert.notDeepEqual(targetContracts.root,sourceContracts.root);
  assert.notDeepEqual(targetContracts.definition,sourceContracts.definition);
  assert.notDeepEqual(targetContracts.catalog,sourceContracts.catalog);
  assert.deepEqual(state,{revision:2,carrier_bits:128,pending:1,logical:0,physical:0,callback_units:0,permits:0});
  assert.equal(after.version,2); assert.equal(after.step.some,10);
  assert.equal(after.input,String(wake+7n)); assert.equal(after.wake.some,wake);
  assert.equal(after.created,before.created); assert.deepEqual(after.key.slice(0,4),before.key.slice(0,4));
  assert.equal(after.key[4],2n); assert.notDeepEqual(after.signature,before.signature);
  assert.equal(after.attempt,0); assert.equal(after.uncertain,false); assert.equal(after.retained_events,0n);
  const afterTerminal=snapshots.targetTerminal=await workflow(app,terminal);
  assert.equal(afterTerminal.result.some,'7'); assert.equal(afterTerminal.version,beforeTerminal.version);
  assert.deepEqual(afterTerminal.finished,beforeTerminal.finished); assert.deepEqual(afterTerminal.expires,beforeTerminal.expires);
  pass('frozen source-only predecessor catalog admits an unpredeclared u128 target before binding graph version two');
  await keep(id,artifacts.v2); app=actor(id,artifacts.v2);
  assert.deepEqual(await contracts(app),targetContracts);
  assert.deepEqual(await workflow(app,pending),after); assert.deepEqual(await workflow(app,terminal),afterTerminal);
  pass('same-target KEEP reopens the converted owner without repeating conversion or changing the deadline');
  await assert.rejects(()=>keep(id,artifacts.v1), error=>{
    failures.push({name:'undeclared downgrade',error:String(error)});
    return /root catalog rejected|Canister trapped: unreachable[\s\S]*CanisterTrapped/.test(String(error));
  });
  assert.deepEqual(await app.state(),state); assert.deepEqual(await workflow(app,pending),after);
  assert.deepEqual(await contracts(app),targetContracts);
  pass('old image rejects an undeclared target catalog and IC rollback preserves the migrated state');
  const remaining=wake-await app.now();
  await pic.advanceTime(Number((remaining-1_000_000n)/1_000_000n)); await pic.tick();
  assert.deepEqual(await workflow(app,pending),after);
  await pic.advanceTime(2); await until('target resumes at original deadline',async()=>
    (await workflow(app,pending))?.result?.some===String((wake+7n)*2n));
  const completed=snapshots.completed=await workflow(app,pending);
  assert.equal(completed.id,before.id); assert.equal(completed.created,before.created);
  assert.equal(completed.version,2); assert.ok(completed.finished.some>=wake && completed.finished.some<wake+2_000_000n);
  assert.equal((await app.state()).pending,0);
  const fresh=await app.launch(0n);
  await until('fresh target work',async()=>(await workflow(app,fresh))?.result?.some==='14');
  assert.ok(fresh>pending);
  pass('target graph resumes at the original deadline and admits fresh work with monotonic execution IDs');
  await writeFile(join(output,'result.json'),json({status:'PASS',checks,failures,snapshots,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    clientVersion:picPackage.version,preUpgradeIdleRounds:16,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{commit:a.manifest.commit,
      wasm_sha256:sha(a.wasm),files_checked:a.filesChecked}])),runner_sha256:sha(await readFile(new URL(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),json({status:'FAIL',checks,failures,snapshots,error:String(error)}));
  throw error;
} finally { await session.shutdown(); }
