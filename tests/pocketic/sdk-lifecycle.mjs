// Three ordinary SDK applications through the canonical builder and Wire client.
import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve,join,relative} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
const option=(name,fallback)=>process.argv.find(value=>value.startsWith(`--${name}=`))?.slice(name.length+3)??fallback;
const required=name=>{const value=option(name);assert.ok(value,`Missing --${name}=...`);return resolve(value)};
const source=resolve(option('source-root',fileURLToPath(new URL('../../',import.meta.url))));
const output=required('output'), binary=required('pocket-ic');
const within=relative(join(source,'tests/tmp'),output);
assert.ok(within&&!within.startsWith('..')&&!within.startsWith('/'));
const load=path=>import(pathToFileURL(join(source,path)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,decodeWireResponse,encodeWireArgs,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const checks=[],artifacts={};
await mkdir(output,{recursive:false});
for(const name of ['quickstart','shop','async']) {
  const stem=required(name), manifestPath=stem+'.manifest.json';
  const {manifest,filesChecked}=await verifyBuild(manifestPath);
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  artifacts[name]={manifest,filesChecked,wasm:await readFile(stem+'.wasm'),
    iface:JSON.parse(await readFile(stem+'.wire.json','utf8'))};
}
const session=await createSession({binary,subnets:1}), {pic}=session;
async function install(name, args = [], controllers) {
  const artifact=artifacts[name], id=await pic.createCanister({cycles:100_000_000_000_000n,controllers});
  const arg=encodeWireInit(artifact.iface,args);
  await pic.installCode({canisterId:id,wasm:gzipSync(artifact.wasm),arg});
  return {id,actor:createWireActor({pic,canisterId:id,interface:artifact.iface}),artifact,arg};
}
async function keep(cell) {
  await pic.upgradeCanister({canisterId:cell.id,wasm:gzipSync(cell.artifact.wasm),arg:cell.arg,
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
}
const pass=name=>{checks.push(name);console.log(name)};

async function guardedCallbacks() {
  const peer = await install('async');
  // Only this fresh caller gives its peer authority to rotate the test grant.
  const source = await install('async', [], [Principal.anonymous(), peer.id]);
  const user = Principal.selfAuthenticating(Uint8Array.of(42));
  const iface = source.artifact.iface;
  const actor = createWireActor({pic, canisterId: source.id, interface: iface, sender: user});
  const method = 'guarded_roundtrip';
  const limit = iface.methods.find(row => row.name === method).responseBytes;
  assert.equal(limit, 16);
  const invoke = (overlap, extra) => pic.updateCall({
    canisterId: source.id, sender: user, method,
    arg: encodeWireArgs(iface, method, [peer.id, overlap, extra]),
  });
  const check = async (started, completed, rejected, value, effects) => {
    assert.deepEqual(await source.actor.stats(), {started, completed, rejected, value: 0n});
    assert.equal(await source.actor.guarded_value(), value);
    assert.deepEqual(await peer.actor.stats(), {started: 0n, completed: 0n, rejected: 0n, value: effects});
  };
  assert.equal(await actor.my_epoch(), null);
  await assert.rejects(actor.grant_exclusive(user), /controller required/);
  assert.equal(await actor.guarded_roundtrip(peer.id, false, false), 'denied');
  assert.equal(await source.actor.grant_exclusive(user), 1n);
  assert.equal(await source.actor.guarded_roundtrip(peer.id, false, false), 'denied');
  await check(0n, 0n, 0n, 0n, 0n);
  const exact = await invoke(false, false);
  assert.equal(exact.length, limit);
  assert.equal(decodeWireResponse(iface, method, exact), 'x'.repeat(14));
  await check(1n, 1n, 0n, 1n, 1n);

  // A raw update isolates the server's reply trap from client decoding. Only
  // the callback's completion and protected value write must roll back.
  await assert.rejects(invoke(false, true), /Wire reply rejected/);
  await check(2n, 1n, 0n, 1n, 2n);
  await keep(source);
  await check(2n, 1n, 0n, 1n, 2n);
  assert.deepEqual(await actor.my_epoch(), {some: 1n});
  pass('one byte over the async Wire limit rolls back the callback and preserves earlier caller and peer writes through KEEP');

  // The peer first records 3, then takes the grant and completes a nested
  // round trip with value 4. Restoring the original user cannot revive epoch 1.
  assert.equal(decodeWireResponse(iface, method, await invoke(true, false)), 'stale');
  assert.deepEqual(await actor.my_epoch(), {some: 3n});
  await check(4n, 3n, 1n, 4n, 4n);
  assert.deepEqual(await invoke(false, false), exact);
  await check(5n, 4n, 1n, 5n, 5n);
  pass('a second grantee completes while the first is suspended, and regrant allows only a fresh operation');
}

try {
  const quick=await install('quickstart',[1n,23]);
  assert.equal(await quick.actor.count(),1n);
  assert.deepEqual(await quick.actor.get(1n),{some:23});
  await quick.actor.put(7n,99);
  assert.deepEqual(await quick.actor.get(7n),{some:99});
  assert.equal(await quick.actor.remove(8n),false);
  await keep(quick);
  assert.equal(await quick.actor.count(),2n);
  assert.deepEqual(await quick.actor.get(1n),{some:23});
  assert.deepEqual(await quick.actor.get(7n),{some:99});
  assert.equal(await quick.actor.remove(7n),true);
  assert.equal(await quick.actor.get(7n),null);
  pass('quickstart map operations and exact-artifact KEEP preserve typed values');

  const shop=await install('shop');
  assert.equal(await shop.actor.open_branch(10n),true);
  assert.equal(await shop.actor.put(10n,20n,125n,7),true);
  assert.deepEqual(await shop.actor.checkout(10n,20n,2),{some:250n});
  assert.deepEqual(await shop.actor.item(10n,20n),{some:{price:125n,stock:5}});
  assert.equal(await shop.actor.checkout(10n,20n,99),null);
  assert.equal(await shop.actor.set_tax(750),true);
  await keep(shop);
  assert.deepEqual(await shop.actor.branches(),[10n]);
  assert.equal(await shop.actor.tax(),750);
  assert.deepEqual(await shop.actor.item(10n,20n),{some:{price:125n,stock:5}});
  assert.equal(await shop.actor.close_branch(10n),true);
  assert.deepEqual(await shop.actor.branches(),[]);
  pass('shop nested modules preserve stock and tax through KEEP and release a removed child');

  const async=await install('async'), peer=await install('async');
  assert.equal(await async.actor.yielding_query(13n),13n);
  const method='yielding_query', iface=async.artifact.iface;
  const replicatedReply=await pic.updateCall({canisterId:async.id,method,arg:encodeWireArgs(iface,method,[14n])});
  assert.equal(decodeWireResponse(iface,method,replicatedReply),14n);
  const compositeReply=await pic.queryCall({canisterId:async.id,method:'yielding_composite_query',
    arg:encodeWireArgs(iface,'roundtrip',[peer.id,15n])});
  assert.deepEqual(decodeWireResponse(iface,'roundtrip',compositeReply),{ok:15n});
  pass('query self-wakes finish in both execution modes and across a composite query callback');
  assert.equal(await async.actor.echo(7n),7n);
  assert.deepEqual(await async.actor.roundtrip(peer.id,11n),{ok:11n});
  const before=await async.actor.stats();
  assert.deepEqual(before,{started:1n,completed:1n,rejected:0n,value:11n});
  await assert.rejects(()=>async.actor.trap_after_increment(),/intentional/);
  assert.deepEqual(await async.actor.stats(),before);
  await keep(async);
  assert.deepEqual(await async.actor.stats(),before);
  assert.deepEqual(await async.actor.roundtrip(peer.id,12n),{ok:12n});
  assert.deepEqual(await async.actor.stats(),{started:2n,completed:2n,rejected:0n,value:12n});
  pass('async native callback, update-trap rollback and drained KEEP retain counters and permit fresh calls');
  await guardedCallbacks();
  await writeFile(join(output,'result.json'),stringify({status:'PASS',checks,
    server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{
      commit:a.manifest.commit,wasm_sha256:a.manifest.wasmSha256,files_checked:a.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({checks,error:String(error.stack??error)}));
  throw error;
} finally {await session.shutdown()}
