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
  for (const [method, mode] of [['seed', 'update'], ['mutate', 'update'], ['trap_after_change', 'update'], ['snapshot', 'query']]) {
    assert.equal(methods.get(method), mode, `${name}: ${method} interface mode`);
  }
  return {manifest, filesChecked, wasm, iface};
}
function assertValues(state, salt, count = 256) {
  salt = BigInt(salt);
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
  const len = salt % 2n === 0n ? 100_000 : 6000;
  assert.deepEqual(state.hylix.blob, Uint8Array.from({length: len}, (_, index) => Number((BigInt(index) + salt) % 251n)));
}
function slotGeneration(state) {
  return Buffer.from(state.minima.current_slot).readBigUInt64LE(32);
}
function recordSnapshot(phase, state) {
  snapshots.push({phase, revision: state.minima.revision, physical_bytes: state.minima.physical_bytes,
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
  for (const name of ['normal', 'reject-contract', ...(option('trap-upgrade') ? ['trap-upgrade'] : [])]) {
    artifacts[name] = await artifact(name);
  }
  assert.deepEqual(artifacts.normal.manifest.features, []);
  assert.deepEqual(artifacts['reject-contract'].manifest.features, ['reject-contract']);
  if (artifacts['trap-upgrade']) assert.deepEqual(artifacts['trap-upgrade'].manifest.features, ['trap-upgrade']);
  for (const entry of Object.values(artifacts)) {
    assert.equal(entry.manifest.canonicalBuild.target, artifacts.normal.manifest.canonicalBuild.target);
    assert.equal(entry.manifest.canonicalBuild.debug_artifacts, artifacts.normal.manifest.canonicalBuild.debug_artifacts);
    assert.deepEqual(entry.iface, artifacts.normal.iface, 'Feature companions must use the exact same Wire schema');
  }
  session = await createSession({binary, subnets: 1});
  const {pic} = session;
  const normal = artifacts.normal;
  const actor = (id, entry = normal) => createWireActor({pic, canisterId: id, interface: entry.iface});
  const image = async id => Buffer.from(await pic.getStableMemory(id));
  const upgrade = (id, entry) => pic.upgradeCanister({canisterId: id, wasm: gzipSync(entry.wasm),
    arg: encodeWireInit(entry.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const install = async entry => {
    const id = await pic.createCanister({cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, wasm: gzipSync(entry.wasm), arg: encodeWireInit(entry.iface, [])});
    return id;
  };
  const id = await install(normal);
  let app = actor(id);
  const empty = await app.snapshot();
  assert.deepEqual(empty.minima.values, []);
  assert.deepEqual(empty.hylix.keys, []);
  assert.equal(empty.hylix.blob.length, 0);
  // Populate in a completed earlier update, before any purity or KEEP checks.
  await app.seed(256);
  let expected = await app.snapshot();
  assertValues(expected, 0);
  recordSnapshot('seeded', expected);
  let stable = await image(id);
  assert.equal(BigInt(stable.length), expected.minima.physical_bytes);
  for (let index = 0; index < 4; index++) assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await image(id), stable);
  pass('constructor and earlier seed commit both owners; repeated full queries preserve every stable byte');

  await app.mutate(1n);
  let changed = await app.snapshot();
  assertValues(changed, 1);
  assert.deepEqual(changed.minima.owner, expected.minima.owner);
  assert.deepEqual(changed.minima.previous_slot, expected.minima.current_slot);
  assert.equal(slotGeneration(changed), slotGeneration(expected) + 1n);
  expected = changed;
  stable = await image(id);
  recordSnapshot('reused', expected);
  pass('Minima whole-block and generational-slot reuse coexist with Hylix Map/Blob retirement and repopulation');

  await rejected('composed update rollback', /intentional composed update rollback/, () => app.trap_after_change());
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await image(id), stable);
  pass('one trapped update restores both native Minima authority and physical Hylix payload/mapping bytes');

  await upgrade(id, normal);
  app = actor(id);
  assert.deepEqual(await app.snapshot(), expected, 'KEEP must preserve values and exact carrier identities');
  assert.deepEqual(await image(id), stable);
  pass('populated same-artifact KEEP drops/rebinds the sole provider and preserves the complete shared stable image');

  if (artifacts['trap-upgrade']) {
    await rejected('late composed restoration rollback', /intentional composed restoration rollback/,
      () => upgrade(id, artifacts['trap-upgrade']));
    assert.deepEqual(await app.snapshot(), expected);
    assert.deepEqual(await image(id), stable);
    pass('admitted restore mutation after app save traps and rolls back both owners and old executable');
  }
  await rejected('wrong owner contract', /root catalog rejected/, () => upgrade(id, artifacts['reject-contract']));
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await image(id), stable);
  pass('changed owner interpretation rejects before reopening retained pointers; old composed image remains valid');

  await app.mutate(2n);
  changed = await app.snapshot();
  assertValues(changed, 2);
  assert.deepEqual(changed.minima.owner, expected.minima.owner);
  assert.deepEqual(changed.minima.previous_slot, expected.minima.current_slot);
  assert.equal(slotGeneration(changed), slotGeneration(expected) + 1n);
  expected = changed;
  stable = await image(id);
  await upgrade(id, normal);
  app = actor(id);
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await image(id), stable);
  await app.mutate(3n);
  const final = await app.snapshot();
  assertValues(final, 3);
  assert.deepEqual(final.minima.owner, expected.minima.owner);
  assert.deepEqual(final.minima.previous_slot, expected.minima.current_slot);
  assert.equal(slotGeneration(final), slotGeneration(expected) + 1n);
  const finalImage = await image(id);
  for (let index = 0; index < 3; index++) assert.deepEqual(await app.snapshot(), final);
  assert.deepEqual(await image(id), finalImage);
  recordSnapshot('fresh-work-after-second-KEEP', final);
  pass('fresh work after rejected upgrades and a second populated KEEP preserves slot generations and query purity');

  const freshRejected = await install(artifacts['reject-contract']);
  const rejectedApp = actor(freshRejected, artifacts['reject-contract']);
  await rejectedApp.seed(1);
  assertValues(await rejectedApp.snapshot(), 0, 1);
  pass('the deliberately different contract is a valid fresh installation, rather than a broken artifact');

  await writeFile(join(output, 'result.json'), stringify({status: 'PASS', checks, failures, snapshots,
    optional_restore_rollback: artifacts['trap-upgrade'] ? 'PASS' : 'NOT_RUN: no --trap-upgrade artifact supplied',
    boundary: 'Same-candidate Minima+Hylix on one stable capability; retained native module/authority state requires matching-target KEEP',
    stable: {bytes: finalImage.length, sha256: sha(finalImage)},
    server: {path: binary, sha256: sha(await readFile(binary))}, ownedInstance: pic.client.instancePath,
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, entry]) => [name, {
      commit: entry.manifest.commit, wasm_sha256: entry.manifest.wasmSha256, features: entry.manifest.features,
      target: entry.manifest.canonicalBuild.target, files_checked: entry.filesChecked,
    }])), runner_sha256: sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), stringify({checks, failures, snapshots, error: String(error.stack ?? error)}));
  throw error;
} finally {
  if (session) await session.shutdown();
}
