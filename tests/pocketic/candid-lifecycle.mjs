// Real SDK codec teardown, IC rollback, callback drain and repeated KEEP.
import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve,join,relative} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const option=name=>process.argv.find(value=>value.startsWith(`--${name}=`))?.slice(name.length+3);
const required=name=>{const value=option(name);assert.ok(value,`Missing --${name}=...`);return resolve(value)};
const source=resolve(option('source-root')??fileURLToPath(new URL('../../',import.meta.url)));
const output=required('output'),binary=required('pocket-ic');
const within=relative(join(source,'tests/tmp'),output);
assert.ok(within&&!within.startsWith('..')&&!within.startsWith('/'), 'Output must be inside source-root/tests/tmp');
const load=path=>import(pathToFileURL(join(source,path)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit,encodeWireArgs,decodeWireResponse}=await load('tests/pocketic/wire-client.mjs');
const {IDL}=await load('tests/pocketic/node_modules/@icp-sdk/core/lib/esm/candid/index.js');
const {Principal}=await load('tests/pocketic/node_modules/@icp-sdk/core/lib/esm/principal/index.js');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const checks=[],failures=[],snapshots={},artifacts={};
await mkdir(output,{recursive:false});
for(const name of ['normal','trap-after-save']) {
  const stem=required(name),{manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
}
const session=await createSession({binary,subnets:1}),{pic}=session;
const actor=id=>createWireActor({pic,canisterId:id,interface:artifacts.normal.iface});
async function install() {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(artifacts.normal.wasm),arg:encodeWireInit(artifacts.normal.iface,[])});
  return {id,app:actor(id)};
}
async function keep(cell,artifact=artifacts.normal) {
  await pic.upgradeCanister({canisterId:cell.id,wasm:gzipSync(artifact.wasm),arg:encodeWireInit(artifact.iface,[]),
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
}
const statusRequest=IDL.Record({canister_id:IDL.Principal});
const statusResponse=IDL.Record({module_hash:IDL.Opt(IDL.Vec(IDL.Nat8))});
async function moduleHash(id) {
  const reply=await pic.client.updateCall({canisterId:Principal.managementCanister(),sender:Principal.anonymous(),
    effectivePrincipal:{canisterId:id},method:'canister_status',
    payload:new Uint8Array(IDL.encode([statusRequest],[{canister_id:id}]))});
  return Buffer.from(IDL.decode([statusResponse],reply.body)[0].module_hash[0]).toString('hex');
}
async function rejected(name,expected,operation) {
  let message;
  try {await operation()} catch(error) {message=String(error)}
  assert.ok(message,`${name} unexpectedly succeeded`);
  assert.match(message,expected,`${name} rejected for the wrong reason`);
  failures.push({name,message});
}
const empty=state=>assert.deepEqual(state,Array(7).fill(0n));
const populated=state=>assert.ok(state.every(count=>count>0n));
const pass=name=>{checks.push(name);console.log(name)};
try {
  const cell=await install(),{app}=cell;
  await app.put(1n,71n);
  snapshots.warm=await app.warm(7n);
  populated(snapshots.warm);
  assert.deepEqual(await app.random(),{ok:32n});
  const before=await app.cache_state(),hash=await moduleHash(cell.id);
  await rejected('update rollback',/intentional update trap after Candid reset\/refill/,()=>app.reset_and_trap());
  assert.deepEqual(await app.get(1n),{some:71n});
  assert.deepEqual(await app.cache_state(),before);
  assert.equal(await moduleHash(cell.id),hash);
  populated(await app.warm(8n));
  pass('committed updates warm every codec root; real raw_rand callback completes; reset/refill trap rolls back data, caches and module');

  const iface=artifacts.normal.iface;
  const outcall=await pic.client.submitCall({canisterId:cell.id,sender:Principal.anonymous(),
    method:'transformed_http',payload:encodeWireArgs(iface,'transformed_http',[])});
  let pending=[];
  for(let round=0;round<20&&!pending.length;round++) {
    await pic.tick();
    pending=await pic.getPendingHttpsOutcalls();
  }
  assert.equal(pending.length,1,'expected one pending HTTPS outcall');
  const {requestId,subnetId,url}=pending[0];
  assert.equal(url,'https://example.invalid/transform');
  await pic.mockPendingHttpsOutcall({requestId,subnetId,response:{
    type:'success',statusCode:200,headers:[],body:new TextEncoder().encode('mock reply'),
  }});
  const transformed=await pic.client.awaitCall(outcall);
  assert.deepEqual(decodeWireResponse(iface,'transformed_http',transformed.body),{ok:'normalized:mock reply'});
  await rejected('direct transform query',/transform expects a management canister call/,
    ()=>pic.queryCall({canisterId:cell.id,method:'normalize_http_response',arg:new Uint8Array()}));
  pass('management outcall invokes the declared raw query and preserves the supplied transform context');

  await app.cleanup_failure(true);
  const beforeCleanup=await app.cache_state();
  await rejected('cleanup rollback',/intentional failure after Candid cache cleanup/,()=>keep(cell));
  assert.deepEqual(await app.get(1n),{some:71n});
  assert.deepEqual(await app.cache_state(),beforeCleanup);
  assert.equal(await moduleHash(cell.id),hash);
  populated(await app.warm(9n));
  await app.cleanup_failure(false);
  pass('trap after generic codec cleanup rolls back old module and committed cache ownership; old codec remains reusable');

  for(let round=0;round<2;round++) {
    await keep(cell);
    assert.deepEqual(await app.get(1n),{some:71n});
    empty(await app.cache_state());
    populated(await app.warm(BigInt(10+round)));
    assert.deepEqual(await app.random(),{ok:32n});
    populated(await app.warm(BigInt(20+round)));
  }
  pass('two same-code KEEP upgrades pass quiescent owner/provider and callback checks and preserve retained data; cold/warm Candid and management calls work again');

  const beforeRestore=await app.cache_state();
  await rejected('restore rollback',/intentional restore trap after save/,()=>keep(cell,artifacts['trap-after-save']));
  assert.deepEqual(await app.get(1n),{some:71n});
  assert.equal(await app.get(999n),null);
  assert.deepEqual(await app.cache_state(),beforeRestore);
  assert.equal(await moduleHash(cell.id),hash);
  populated(await app.warm(30n));
  await keep(cell);
  empty(await app.cache_state());
  pass('admitted restoration trap after app save restores old retained state and caches; a successful KEEP retry remains usable');

  const late=await install();
  await late.app.put(1n,72n);
  // No lifecycle/cache inspection before the timer destructor first uses Candid.
  await late.app.arm_timer();
  await keep(late);
  assert.deepEqual(await late.app.get(1n),{some:72n});
  empty(await late.app.cache_state());
  populated(await late.app.warm(40n));
  pass('timer future Drop can initialize Candid for the first time; library cleanup follows timer/executor destruction');

  const peer=await install();
  await peer.app.put(3n,1n);
  await app.launch(peer.id);
  for(let round=0;round<100;round++) {
    if((await peer.app.get(4n))?.some===1n) break;
    await pic.tick();
  }
  assert.deepEqual(await peer.app.get(4n),{some:1n});
  await rejected('unresolved physical callback',/requires drained callbacks and executor tasks/,()=>keep(cell));
  assert.deepEqual(await app.get(2n),{some:0n});
  await peer.app.put(3n,0n);
  for(let round=0;round<100;round++) {
    if((await app.get(2n))?.some===91n) break;
    await pic.tick();
  }
  assert.deepEqual(await app.get(2n),{some:91n});
  assert.deepEqual(await peer.app.get(4n),{some:1n});
  await keep(cell);
  assert.deepEqual(await app.get(2n),{some:91n});
  empty(await app.cache_state());
  populated(await app.warm(50n));
  pass('unresolved physical callback still rejects KEEP; original call completes normally and drained KEEP succeeds');
  snapshots.final=await app.cache_state();
  await writeFile(join(output,'result.json'),stringify({status:'PASS',checks,failures,snapshots,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{
      commit:a.manifest.commit,wasm_sha256:a.manifest.wasmSha256,files_checked:a.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({checks,failures,snapshots,error:String(error.stack??error)}));
  throw error;
} finally {await session.shutdown()}
