// Byte-only abandoned Runtime allocations are reclaimed only by admitted startup.
import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve,join,relative} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const option=(name,fallback)=>process.argv.find(value=>value.startsWith(`--${name}=`))?.slice(name.length+3)??fallback;
const required=name=>{const value=option(name);assert.ok(value,`Missing --${name}=...`);return resolve(value)};
const source=resolve(option('source-root',fileURLToPath(new URL('../../',import.meta.url))));
const output=required('output'),binary=required('pocket-ic');
const within=relative(join(source,'tests/tmp'),output);
assert.ok(within&&!within.startsWith('..')&&!within.startsWith('/'));
const load=path=>import(pathToFileURL(join(source,path)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const checks=[],rejections=[],snapshots=[],artifacts={};
await mkdir(output,{recursive:false});
for(const name of ['normal','trap-after-save']) {
  const stem=required(name),{manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  const memory=JSON.parse(await readFile(stem+'.memory.json','utf8'),
    (key,value,context)=>key==='clean_marker_magic'?BigInt(context.source):value);
  assert.equal(memory.typed_root.handoff_policy,'quiescent-owners-runtime-recovery-v1');
  assert.equal(memory.typed_root.clean_marker_magic,0x334e41454c435453n);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
}
assert.equal(artifacts.normal.manifest.commit,artifacts['trap-after-save'].manifest.commit);
const session=await createSession({binary,subnets:1}),{pic}=session;
async function upgrade(id,artifact,skip=false) {
  await pic.upgradeCanister({canisterId:id,wasm:gzipSync(artifact.wasm),arg:encodeWireInit(artifact.iface,[0n]),
    upgradeModeOptions:{skip_pre_upgrade:skip?[true]:[],wasm_memory_persistence:[{keep:null}]}});
}
async function rejected(name,expected,operation) {
  let message;
  try {await operation()} catch(error) {message=String(error)}
  assert.ok(message,`${name} unexpectedly succeeded`);
  assert.match(message,expected,`${name} rejected for the wrong reason`);
  rejections.push({name,message});
}
const pass=name=>{checks.push(name);console.log(name)};
try {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(artifacts.normal.wasm),arg:encodeWireInit(artifacts.normal.iface,[0n])});
  const app=createWireActor({pic,canisterId:id,interface:artifacts.normal.iface});
  const values=new Map([[7n,91n],[8n,92n],[11n,0xffffffffffffffffn],[12n,0xfedcba9876543210n]]);
  for(const [key,value] of values) await app.put(key,value);
  const state=async label=>{const value=await app.runtime_snapshot();snapshots.push({label,...value});return value};
  const assertData=async()=>{
    assert.equal(await app.generation(),1n);
    for(const [key,value] of values) assert.deepEqual(await app.get(key),{some:value});
    assert.equal(await app.get(999n),null);
  };
  await assertData();
  const baseline=await state('initial-runtime');
  assert.equal(baseline.leaked_bytes,0n);
  const bytes=786432n,leakPages=2n*(bytes/65536n);
  const leak=async label=>{
    const response=await app.forget_transient(Number(bytes));
    assert.equal(response.leaked_bytes,2n*bytes);
    const value=await state(label);
    assert.equal(value.payload_valid,true);
    assert.equal(value.vector_owned,true);assert.equal(value.boxed_owned,true);
    assert.ok(value.runtime_pages>=baseline.runtime_pages+leakPages);
    assert.equal(value.store_pages,baseline.store_pages);
    return value;
  };
  const recovered=async label=>{
    await assertData();
    const value=await state(label);
    assert.equal(value.leaked_bytes,0n);
    assert.equal(value.vector_address,0n);assert.equal(value.boxed_address,0n);
    assert.equal(value.payload_valid,true);
    assert.equal(value.runtime_pages,baseline.runtime_pages);
    assert.equal(value.store_pages,baseline.store_pages);
    return value;
  };
  const first=await leak('forgotten-Vec-and-Box');
  await rejected('skip-pre-upgrade lacks quiescent marker',/Canister(?:CalledTrap|Trapped)|unreachable/i,
    ()=>upgrade(id,artifacts.normal,true));
  assert.deepEqual(await state('after-skip-rejection'),first);
  await assertData();
  pass('running image cannot bypass old-code quiescence with skip_pre_upgrade');
  await upgrade(id,artifacts.normal);
  const clean=await recovered('after-byte-only-leak-KEEP');
  assert.equal(clean.committed_pages,first.committed_pages);
  pass('forgotten Global Vec and Box permit KEEP; only Runtime ownership is recovered and all retained values survive');
  const beforeFailure=await leak('before-late-restore-error');
  await rejected('late restore error after target save',/root rebind: IntentionalAfterSave[\s\S]*CanisterCalledTrap/,
    ()=>upgrade(id,artifacts['trap-after-save']));
  assert.deepEqual(await state('after-late-restore-error'),beforeFailure);
  await assertData();
  values.set(8n,1092n);await app.put(8n,1092n);await assertData();
  pass('late restore error rolls back recovered page ownership, forgotten payload bytes and old executable; old state remains writable');
  await upgrade(id,artifacts.normal);
  await recovered('after-retry-KEEP');
  pass('subsequent KEEP succeeds after failed conversion without forging counters or old-code Runtime reset');
  for(let cycle=0;cycle<2;cycle++) {
    const before=await leak('reuse-leak-'+cycle);
    await upgrade(id,artifacts.normal);
    const after=await recovered('reuse-KEEP-'+cycle);
    assert.equal(after.committed_pages,before.committed_pages);
  }
  pass('repeated forgotten-byte recovery returns Runtime ownership to the same baseline without growing the memory high-water');
  await writeFile(join(output,'result.json'),stringify({status:'PASS',checks,rejections,snapshots,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{
      commit:a.manifest.commit,wasm_sha256:a.manifest.wasmSha256,files_checked:a.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url))),
    scope:'Two byte-only ordinary Global owners, exact retained scalar values and Runtime/Store ownership counts. No persistent-pointer escape, retained leak collection or destructor synthesis.'}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({checks,rejections,snapshots,error:String(error.stack??error)}));
  throw error;
} finally {await session.shutdown()}
