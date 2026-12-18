// Actual Minima + Hylix composition: typed values, query purity, rollback and KEEP.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative, isAbsolute} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';

const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value);};
const source = required('source-root'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !isAbsolute(within), 'Output must be inside selected source tests/tmp');
const load = path => import(pathToFileURL(join(source, path)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const checks = [], failures = [], artifacts = {}, snapshots = [];
const pass = name => {checks.push(name); console.log(name);};
let session;
await mkdir(output, {recursive: false});

async function artifact(name) {
  const stem = required(name), {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.package, 'engine-composition-probe-canister');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
  const wasm = await readFile(stem + '.wasm'), wire = await readFile(stem + '.wire.json');
  assert.equal(sha(wasm), manifest.wasmSha256, `${name}: selected prepared Wasm hash`);
  for (const suffix of ['wasm', 'wire.json', 'inspect.json', 'memory.json']) {
    const path = stem + '.' + suffix;
    const record = manifest.outputs.find(record => resolve(record.path) === path);
    assert.ok(record, `${name}: selected ${suffix} must be in canonical receipt`);
    assert.equal(sha(await readFile(path)), record.sha256);
  }
  const iface = JSON.parse(wire);
  assert.equal(iface.format, 'cdk-rsx-wire-v1');
  assert.equal(iface.encoding, 'postcard');
  assert.deepEqual(iface.constructor.request, {k: 'extension-tuple', items: [{k: 'unit'}], extensions: [], projected: true});
  assert.deepEqual(encodeWireInit(iface, []), Uint8Array.of(0));
  const methods = new Map(iface.methods.map(method => [method.name, method.mode]));
  for (const [method, mode] of [['seed', 'update'], ['mutate', 'update'], ['trap_after_change', 'update'],
      ['snapshot', 'query'], ['obsolete_generations', 'query']]) {
    assert.equal(methods.get(method), mode, `${name}: ${method} interface mode`);
  }
  return {manifest, filesChecked, wasm, iface};
}
function assertValues(state, salt, count = 256) {
  salt = BigInt(salt);
  assert.equal(state.minima.schema,state.migration);assert.equal(state.hylix.schema,state.migration);
  assert.deepEqual(state.minima.values, Array.from({length: count}, (_, index) => BigInt(index) * 17n + salt * 1009n + 3n));
  assert.deepEqual(state.hylix.keys, Array.from({length: count}, (_, index) => BigInt(index)));
  assert.deepEqual(state.hylix.values, Array.from({length: count}, (_, index) => BigInt(index) * 31n + salt * 1013n + 7n));
  assert.equal(state.minima.slot_value, salt * 1009n + 3n);
  assert.equal(state.minima.revision, salt);
  assert.equal(state.hylix.revision, salt);
  assert.equal(state.minima.previous_valid, false);
  assert.equal(state.minima.owner.length, 24);
  assert.equal(state.minima.current_slot.length, 40);
  assert.equal(state.minima.previous_slot.length, salt === 0n ? 0 : 40);
  assert.equal(state.minima.payload_blocks, 2n);
  assert.ok(state.minima.allocated_blocks > state.minima.payload_blocks, 'Hylix pages also own live blocks');
  assert.equal(state.minima.physical_bytes % 65_536n, 0n);
  assert.equal(state.hylix.carriers.length, 48);
  assert.deepEqual(state.hylix.nested,Array.from({length:count},(_,index)=>Uint8Array.from({length:64},(_,offset)=>Number((BigInt(index+offset)+salt)%251n))));
  assert.equal(state.hylix.nested_carriers.length,count);
  assert.ok(state.hylix.nested_carriers.every(carrier=>carrier.length===24));
  assert.deepEqual(state.hylix.added,state.migration===1n?Array(count).fill(0n):state.hylix.values.map(value=>value+5000n));
  const len = salt % 2n === 0n ? 100_000 : 6000;
  assert.deepEqual(state.hylix.blob, Uint8Array.from({length: len}, (_, index) => Number((BigInt(index) + salt) % 251n)));
}
function slotGeneration(state) {
  return Buffer.from(state.minima.current_slot).readBigUInt64LE(32);
}
function recordSnapshot(phase, state, obsolete_generations) {
  snapshots.push({phase, revision: state.minima.revision, physical_bytes: state.minima.physical_bytes,
    obsolete_generations,
    allocated_blocks: state.minima.allocated_blocks, owner: Buffer.from(state.minima.owner).toString('hex'),
    slot: Buffer.from(state.minima.current_slot).toString('hex'),
    hylix_carriers: Buffer.from(state.hylix.carriers).toString('hex'), blob_sha256: sha(state.hylix.blob)});
}
async function rejected(name, expected, operation) {
  let message;
  try {await operation();} catch (error) {message = String(error);}
  assert.ok(message, `${name} unexpectedly succeeded`);
  assert.match(message, expected, `${name} rejected for the wrong reason`);
  failures.push({name, message});
}

try {
  for (const name of ['v1', 'v2', 'fail-migration']) artifacts[name] = await artifact(name);
  assert.deepEqual(artifacts.v1.manifest.features, []);
  assert.deepEqual(artifacts.v2.manifest.features, ['v2']);
  assert.deepEqual(artifacts['fail-migration'].manifest.features, ['fail-migration', 'v2']);
  for (const entry of Object.values(artifacts)) {
    assert.equal(entry.manifest.commit, artifacts.v1.manifest.commit);
    assert.equal(entry.manifest.canonicalBuild.target, artifacts.v1.manifest.canonicalBuild.target);
    assert.equal(entry.manifest.canonicalBuild.debug_artifacts, artifacts.v1.manifest.canonicalBuild.debug_artifacts);
    assert.deepEqual(entry.iface, artifacts.v1.iface);
  }
  session = await createSession({binary, subnets: 1});
  const {pic} = session;
  const actor = (id, entry) => createWireActor({pic, canisterId: id, interface: entry.iface});
  const image = async id => Buffer.from(await pic.getStableMemory(id));
  const upgrade = (id, entry) => pic.upgradeCanister({canisterId: id, wasm: gzipSync(entry.wasm),
    arg: encodeWireInit(entry.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(artifacts.v1.wasm), arg: encodeWireInit(artifacts.v1.iface, [])});
  const original = actor(id, artifacts.v1);
  let app = original;
  const generations = async (phase, live, stale) => {
    const observed = await original.obsolete_generations();
    assert.deepEqual(observed, {live, stale}, phase);
    return observed;
  };
  await app.seed(256); await app.mutate(1n);
  const old = await app.snapshot(), oldImage = await image(id);
  assertValues(old, 1); assert.equal(old.migration, 1n);
  recordSnapshot('old-populated', old, await generations('populated V1', 256, 0));
  await upgrade(id, artifacts.v1);
  await generations('populated V1 KEEP', 256, 0);
  assert.deepEqual(await app.snapshot(), old); assert.deepEqual(await image(id), oldImage);
  pass('populated V1 KEEP preserves all mixed-engine rows and the exact shared stable image');

  for (let attempt=1; attempt<=2; attempt++) {
    await rejected('late migration failure '+attempt, /root rebind: WrongOwner/, () => upgrade(id, artifacts['fail-migration']));
    await generations('V1 after rejected conversion '+attempt, 256, 0);
    assert.deepEqual(await app.snapshot(), old, 'old executable/schema must still serve every value');
    assert.deepEqual(await image(id), oldImage, 'IC rollback must restore every stable byte');
  }
  pass('two late failures after owner conversion, app save and completed dirty frame restore V1 values, identities and every stable byte');

  await upgrade(id, artifacts.v2); app=actor(id,artifacts.v2);
  let target=await app.snapshot(); assertValues(target,1); assert.equal(target.migration,2n);
  const payloadState=({allocated_blocks,physical_bytes,schema,...value})=>value;
  assert.deepEqual(payloadState(target.minima),payloadState(old.minima),'all unchanged Minima carriers, slots and payloads survive owner conversion');
  assert.deepEqual(target.hylix.keys,old.hylix.keys);assert.deepEqual(target.hylix.values,old.hylix.values);
  assert.deepEqual(target.hylix.blob,old.hylix.blob);
  assert.deepEqual(target.hylix.nested,old.hylix.nested);
  assert.deepEqual(target.hylix.nested_carriers,old.hylix.nested_carriers,'each unchanged nested Blob retains its physical identity');
  assert.deepEqual(target.hylix.added,target.hylix.values.map(value=>value+5000n));
  assert.deepEqual(target.hylix.carriers.slice(24),old.hylix.carriers.slice(24),'unaffected top-level Blob identity');
  recordSnapshot('converted', target, await generations('converted V2', 0, 256));
  pass('V1 to V2 preserves every key, scalar and nested byte owner while adding specified fields and removing obsolete owners');
  let stable=await image(id);
  await rejected('published V2 rejects downgrade',/root catalog rejected/,()=>upgrade(id,artifacts.v1));
  await generations('V2 after rejected downgrade', 0, 256);
  assert.deepEqual(await app.snapshot(),target); assert.deepEqual(await image(id),stable);
  pass('successful target catalog publication rejects V1 and preserves the installed V2 state');
  await upgrade(id,artifacts.v2); app=actor(id,artifacts.v2);
  await generations('populated V2 KEEP', 0, 256);
  assert.deepEqual(await app.snapshot(),target);assert.deepEqual(await image(id),stable);
  await app.mutate(2n);target=await app.snapshot();assertValues(target,2);assert.equal(target.migration,2n);
  assert.deepEqual(target.minima.owner,old.minima.owner);
  assert.deepEqual(target.minima.previous_slot,old.minima.current_slot);
  assert.equal(slotGeneration(target),slotGeneration(old)+1n);
  stable=await image(id);
  for(let index=0;index<3;index++)assert.deepEqual(await app.snapshot(),target);
  recordSnapshot('fresh-work', target, await generations('V2 after fresh writes', 0, 256));
  assert.deepEqual(await image(id),stable);
  pass('converted V2 survives populated KEEP and remains writable with stable owner identity and query purity');

  await writeFile(join(output,'result.json'),stringify({status:'PASS',checks,failures,snapshots,
    boundary:'finite 256-row wasm64 mixed-engine synchronous upgrade; IC atomic rollback assumed; no arbitrary converter, exhaustion or total budget theorem',
    stable:{bytes:stable.length,sha256:sha(stable)},server:{path:binary,sha256:sha(await readFile(binary))},ownedInstance:pic.client.instancePath,
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,entry])=>[name,{commit:entry.manifest.commit,wasm_sha256:entry.manifest.wasmSha256,
      features:entry.manifest.features,target:entry.manifest.canonicalBuild.target,files_checked:entry.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'failure.json'),stringify({checks,failures,snapshots,error:String(error.stack??error)}));throw error;
} finally {if(session)await session.shutdown();}
