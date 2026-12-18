// Generated root admission against declared and undeclared compiled sources.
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
const {createWireActor,encodeWireArgs,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const checks=[],failures=[],artifacts={};
await mkdir(output,{recursive:false});
for(const name of ['v1','v2','bad-policy','undeclared-source','trap-after-save']) {
  const stem=required(name),{manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
  assert.equal(artifacts[name].iface.constructor.requestBytes,2);
  assert.equal(artifacts[name].iface.constructor.requestAllocation,1024);
  assert.equal(artifacts[name].iface.constructor.requestNodes,16);
  assert.equal(artifacts[name].iface.constructor.requestDepth,4);
  assert.deepEqual(artifacts[name].iface.constructor.request,{k:'extension-tuple',items:[{k:'tuple',items:[{k:'u',bits:64}]}],extensions:[],projected:true});
}
const session=await createSession({binary,subnets:1}),{pic}=session;
const actor=(id,artifact)=>createWireActor({pic,canisterId:id,interface:artifact.iface});
async function upgrade(id,artifact) {
  await pic.upgradeCanister({canisterId:id,wasm:gzipSync(artifact.wasm),arg:encodeWireInit(artifact.iface,[0n]),
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
}
async function rejected(name,expected,operation) {
  let message;
  try {await operation()} catch(error) {message=String(error)}
  assert.ok(message,`${name} unexpectedly succeeded`);
  assert.match(message,expected,`${name} rejected for the wrong reason`);
  failures.push({name,message});
}
// Literal case IDs form the ordered receipt checked by startup_admission.py.
const pass=(name,description)=>{checks.push(name);console.log(description)};
try {
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  const oversizedInit=Uint8Array.of(128,1,0);
  const widened={...artifacts.v1.iface,constructor:{...artifacts.v1.iface.constructor,requestBytes:3}};
  assert.deepEqual(encodeWireInit(widened,[128n]),oversizedInit,'Oversized input must remain a valid Wire u64 tuple');
  await rejected('constructor-byte-budget',/raw request exceeds endpoint byte allowance[\s\S]*CanisterCalledTrap/,
    ()=>pic.installCode({canisterId:id,wasm:gzipSync(artifacts.v1.wasm),arg:oversizedInit}));
  await rejected('malformed-constructor',/invalid or excessive Wire arguments[\s\S]*CanisterCalledTrap/,
    ()=>pic.installCode({canisterId:id,wasm:gzipSync(artifacts.v1.wasm),arg:Uint8Array.of(0x80)}));
  await pic.installCode({canisterId:id,wasm:gzipSync(artifacts.v1.wasm),arg:encodeWireInit(artifacts.v1.iface,[0n])});
  pass('constructor-limits','private root descriptor carries constructor limits; valid oversized integer tuple rejects before decoding');
  let app=actor(id,artifacts.v1);
  assert.equal(await app.generation(),1n);
  assert.equal(await app.last_score_key(),null);

  const iface=artifacts.v1.iface;
  const textMethod=iface.methods.find(method=>method.name==='put_text');
  const wideKey=(1n<<64n)-1n;
  const maxText='é'.repeat(60),overlongText=maxText+'x';
  assert.equal(textMethod.requestBytes,132);
  assert.equal(encodeWireArgs(iface,'put_text',[wideKey,maxText]).length,132);
  assert.deepEqual(await app.put_text(wideKey,maxText),{ok:null});
  assert.deepEqual(await app.get(wideKey),{some:120n});

  const shortKey=7n;
  assert.ok(encodeWireArgs(iface,'put_text',[shortKey,overlongText]).length<=textMethod.requestBytes);
  assert.deepEqual(await app.put_text(shortKey,overlongText),{err:null});
  assert.equal(await app.get(shortKey),null);
  assert.deepEqual(await app.last_score_key(),{some:wideKey});

  const widenedText={...iface,methods:[{...textMethod,requestBytes:133}]};
  const rejectedKey=wideKey-1n;
  const oversizedText=encodeWireArgs(widenedText,'put_text',[rejectedKey,overlongText]);
  assert.equal(oversizedText.length,133);
  await rejected('typed-update-byte-budget',/raw request exceeds endpoint byte allowance[\s\S]*CanisterCalledTrap/,
    ()=>pic.updateCall({canisterId:id,method:'put_text',arg:oversizedText}));
  assert.equal(await app.get(rejectedKey),null);
  assert.deepEqual(await app.get(wideKey),{some:120n});
  assert.deepEqual(await app.last_score_key(),{some:wideKey});
  pass('typed-update-bytes','maximum UTF-8 request succeeds, domain limit returns a typed refusal, and a valid cap-plus-one frame traps without mutation');

  const validText=encodeWireArgs(iface,'put_text',[rejectedKey,maxText]);
  const boundedUpdate=kind=>{
    const method=`put_text_${kind}_limit`;
    const bounded=iface.methods.find(candidate=>candidate.name===method);
    assert.deepEqual(bounded.request,textMethod.request);
    assert.ok(validText.length<=bounded.requestBytes);
    return ()=>pic.updateCall({canisterId:id,method,arg:validText});
  };
  await rejected('typed-update-allocation-budget',/Wire request rejected: wire allocation limit[\s\S]*CanisterCalledTrap/,boundedUpdate('allocation'));
  await rejected('typed-update-nodes-budget',/Wire request rejected: wire nodes limit[\s\S]*CanisterCalledTrap/,boundedUpdate('nodes'));
  await rejected('typed-update-depth-budget',/Wire request rejected: wire depth limit[\s\S]*CanisterCalledTrap/,boundedUpdate('depth'));
  await rejected('malformed-typed-update',/invalid or excessive evolving Wire arguments[\s\S]*CanisterCalledTrap/,
    ()=>pic.updateCall({canisterId:id,method:'put_text',arg:validText.slice(0,-1)}));
  assert.equal(await app.get(rejectedKey),null);
  assert.deepEqual(await app.last_score_key(),{some:wideKey});
  pass('typed-update-budgets','same legal frame reports allocation, nodes, and depth independently; malformed frame keeps its generic trap');

  for (const [long, length] of [[false,1],[true,256]]) {
    assert.deepEqual(await app.evolving_reply(long),{value:42n,label:{some:'x'.repeat(length)}});
  }
  await app.put(7n,91n);
  await app.put(8n,92n);
  const assertOld=async()=>{
    assert.equal(await app.generation(),1n);
    assert.deepEqual(await app.get(7n),{some:91n});
    assert.deepEqual(await app.get(8n),{some:92n});
    assert.equal(await app.get(999n),null);
    assert.deepEqual(await app.last_score_key(),{some:8n});
  };
  await upgrade(id,artifacts.v1);
  await assertOld();
  pass('populated-keep','generated defaults admit populated exact-artifact KEEP and preserve a retained tagged payload');
  await rejected('bad-policy',/root catalog rejected[\s\S]*CanisterCalledTrap/,()=>upgrade(id,artifacts['bad-policy']));
  await assertOld();
  await rejected('undeclared-source',/root catalog rejected[\s\S]*CanisterCalledTrap/,()=>upgrade(id,artifacts['undeclared-source']));
  await assertOld();
  pass('source-rejection','changed custom policy and undeclared source reject before app restoration; old values remain live');
  await rejected('late-callback-error',/root rebind: IntentionalAfterSave[\s\S]*CanisterCalledTrap/,
    ()=>upgrade(id,artifacts['trap-after-save']));
  await assertOld();
  await app.put(8n,92n);
  pass('late-rollback','callback error after converted app save restores old root layout and child mutation');
  await upgrade(id,artifacts.v2);
  app=actor(id,artifacts.v2);
  const assertNew=async()=>{
    assert.equal(await app.generation(),2n);
    assert.deepEqual(await app.get(7n),{some:91n});
    assert.deepEqual(await app.get(8n),{some:92n});
    assert.equal(await app.get(999n),null);
    assert.deepEqual(await app.last_score_key(),{some:8n});
  };
  await assertNew();
  await rejected('downgrade',/root catalog rejected[\s\S]*CanisterCalledTrap/,
    ()=>upgrade(id,artifacts.v1));
  await assertNew();
  await upgrade(id,artifacts.v2);
  await assertNew();
  await app.put(9n,93n);
  assert.deepEqual(await app.get(9n),{some:93n});
  assert.deepEqual(await app.last_score_key(),{some:9n});
  pass('published-keep','declared owner conversion publishes V2 catalog; downgrade rejects at admission and V2 KEEP remains writable');
  await writeFile(join(output,'result.json'),stringify({status:'PASS',checks,failures,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{
      commit:a.manifest.commit,wasm_sha256:a.manifest.wasmSha256,files_checked:a.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({checks,failures,error:String(error.stack??error)}));
  throw error;
} finally {await session.shutdown()}
