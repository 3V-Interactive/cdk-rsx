// Stable records within the one native Store tree, through actual wasm64 KEEP.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';

const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => { const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value); };
const source = required('source-root'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'), 'Output must be inside the selected source tests/tmp');
const load = path => import(pathToFileURL(join(source, path)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {createWireActor, encodeWireInit} = await load('cdk-rsx/ver1/tools/wire-client.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const artifacts = {}, checks = [], failures = [];
await mkdir(output, {recursive: false});
for (const name of ['v1', 'v2', 'trap', 'bad-contract', 'bad-codec', ...(option('bad-semantics') ? ['bad-semantics'] : [])]) {
  const stem = required(name), {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  artifacts[name] = {manifest, filesChecked, wasm: await readFile(stem + '.wasm'),
    iface: JSON.parse(await readFile(stem + '.wire.json', 'utf8'))};
}
const session = await createSession({binary, subnets: 1}), {pic} = session;
const pass = name => { checks.push(name); console.log(name); };
const image = async id => Buffer.from(await pic.getStableMemory(id));
const payload = key => Uint8Array.from({length: 24}, () => Number(key) & 255);
const highWater = bytes => bytes.readBigUInt64LE(40);
function actor(id, artifact) { return createWireActor({pic, canisterId: id, interface: artifact.iface}); }
async function upgrade(id, artifact) {
  return pic.upgradeCanister({canisterId: id, wasm: gzipSync(artifact.wasm), arg: encodeWireInit(artifact.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}
async function rejected(name, expected, operation) {
  try { await operation(); assert.fail(`${name} unexpectedly succeeded`); }
  catch (error) {
    assert.ok(!String(error).includes('unexpectedly succeeded'));
    assert.match(String(error), expected, `${name} failed for the wrong reason`);
    failures.push({name, error: String(error)});
  }
}
try {
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(artifacts.v1.wasm), arg: encodeWireInit(artifacts.v1.iface, [])});
  let app = actor(id, artifacts.v1);
  assert.deepEqual(await app.stats(), {value: 0n, doubled: 0n, leaf: 0n});
  await app.add(17n);
  const original = {value: 17n, doubled: 0n, leaf: 17n};
  assert.deepEqual(await app.stats(), original);

  await app.records_seed(0n, 96n);
  let records = await app.records_snapshot();
  assert.deepEqual(records.keys, Array.from({length: 96}, (_, index) => BigInt(index)));
  assert.deepEqual(records.values, Array.from({length: 96}, (_, index) => payload(index)));
  assert.deepEqual(records.queue, records.values);
  assert.deepEqual(records.owners, Array(96).fill(2n));
  assert.deepEqual(records.queue_owners, Array(96).fill(2n));
  assert.equal(records.carrier.length, 80);
  assert.equal(records.watch, 96n);
  assert.equal(records.watch_owners, 1n);
  assert.deepEqual(await app.records_pop(32n), Array.from({length: 32}, (_, index) => payload(index)));
  records = await app.records_snapshot();
  assert.deepEqual(records.owners, [...Array(32).fill(1n), ...Array(64).fill(2n)]);
  await app.records_replace(50n, Uint8Array.of(9, 8, 7));
  records = await app.records_snapshot();
  assert.deepEqual(records.values[50], Uint8Array.of(9, 8, 7));
  assert.equal(records.owners[50], 1n);
  assert.deepEqual(records.queue[18], payload(50));
  assert.equal(records.queue_owners[18], 1n);
  assert.equal(await app.records_move(10n), true);
  assert.equal(await app.records_remove(11n), true);
  assert.equal(await app.records_remove(11n), false);
  records = await app.records_snapshot();
  assert.equal(records.keys.length, 94);
  assert.equal(records.queue.length, 65);
  assert.deepEqual(records.queue.at(-1), payload(10));
  assert.equal(records.queue_owners.at(-1), 1n);
  assert.equal(await app.records_get(10n), null);
  assert.equal(await app.records_get(11n), null);
  assert.deepEqual(await app.records_get(50n), {some: Uint8Array.of(9, 8, 7)});
  pass('stable Map splits, Queue pops, shared ownership replacement, movement and final removal');

  const previousHighWater = highWater(await image(id));
  await app.records_clear();
  records = await app.records_snapshot();
  assert.deepEqual(records.keys, []);
  assert.deepEqual(records.queue, []);
  await app.records_seed(1000n, 96n);
  const originalRecords = await app.records_snapshot();
  assert.deepEqual(originalRecords.keys, Array.from({length: 96}, (_, index) => 1000n + BigInt(index)));
  assert.deepEqual(originalRecords.values, Array.from({length: 96}, (_, index) => payload(1000 + index)));
  assert.deepEqual(originalRecords.queue, originalRecords.values);
  assert.deepEqual(originalRecords.owners, Array(96).fill(2n));
  assert.deepEqual(originalRecords.queue_owners, Array(96).fill(2n));
  assert.equal(originalRecords.watch, 192n);
  assert.equal(originalRecords.watch_owners, 1n);
  assert.ok(highWater(await image(id)) <= previousHighWater, 'clear/repopulation must reuse allocations');
  const populated = await image(id);
  for (let index = 0; index < 8; index++) {
    assert.deepEqual(await app.records_get(1000n + BigInt(index)), {some: payload(1000 + index)});
    assert.deepEqual(await app.records_snapshot(), originalRecords);
  }
  assert.deepEqual(await image(id), populated);
  pass('recursive clear and repopulation reuse stable allocations; repeated queries change no stable bytes');

  await rejected('forgotten Cell edit', /Store invariant: Hylix[\s\S]*Context>::finish[\s\S]*records_forget_cell_guard[\s\S]*CanisterCalledTrap/,
    () => app.records_forget_cell_guard());
  assert.deepEqual(await image(id), populated);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  await app.records_set_watch(originalRecords.watch + 1n);
  assert.equal((await app.records_snapshot()).watch, originalRecords.watch + 1n);
  await app.records_set_watch(originalRecords.watch);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.deepEqual(await image(id), populated);
  pass('forgotten stable Cell edit traps its frame; rollback permits fresh reads and edits');

  await rejected('forgotten Map edit', /Store invariant: Hylix[\s\S]*Context>::finish[\s\S]*records_forget_map_guard[\s\S]*CanisterCalledTrap/,
    () => app.records_forget_map_guard(1000n));
  assert.deepEqual(await image(id), populated);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.equal(await app.records_touch(1000n), true);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.deepEqual(await image(id), populated);
  pass('forgotten Map replacement traps and restores shared ownership; fresh Map/Queue edits publish safely');

  await rejected('update rollback', /intentional stable and attachment rollback/, () => app.trap_after_change());
  assert.deepEqual(await app.stats(), original);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.deepEqual(await image(id), populated);
  pass('update trap restores stable bytes and native child ownership after retirement');

  await upgrade(id, artifacts.v1);
  app = actor(id, artifacts.v1);
  assert.deepEqual(await app.stats(), original);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.deepEqual(await image(id), populated);
  pass('exact-artifact KEEP rebuilds transient bindings without stable writes');

  for (const [name, expected] of [['bad-codec', /Canister trapped: unreachable[\s\S]*CanisterTrapped/],
    ...(artifacts['bad-semantics'] ? [['bad-semantics', /Canister trapped: unreachable[\s\S]*CanisterTrapped/]] : []),
    ['bad-contract', /root rebind: Hylix[\s\S]*CanisterCalledTrap/]]) {
    await rejected(name, expected, () => upgrade(id, artifacts[name]));
    assert.deepEqual(await app.stats(), original);
    assert.deepEqual(await app.records_snapshot(), originalRecords);
    assert.deepEqual(await image(id), populated);
  }
  pass('compiled codec catalog and stable arena contract reject incompatible upgrades');

  await rejected('conversion rollback', /intentional stable conversion rollback/, () => upgrade(id, artifacts.trap));
  assert.deepEqual(await app.stats(), original);
  assert.deepEqual(await app.records_snapshot(), originalRecords);
  assert.deepEqual(await image(id), populated);
  pass('late upgrade trap restores old code, stable conversion bytes and native ownership');

  await upgrade(id, artifacts.v2);
  app = actor(id, artifacts.v2);
  assert.deepEqual(await app.stats(), {value: 17n, doubled: 34n, leaf: 17n});
  const convertedRecords = {...originalRecords, version: 2n};
  assert.deepEqual(await app.records_snapshot(), convertedRecords);
  const convertedImage = await image(id);
  assert.equal(convertedImage.length, populated.length);
  assert.equal(highWater(convertedImage), highWater(populated));
  const changedBytes = convertedImage.reduce((count, byte, index) => count + Number(byte !== populated[index]), 0);
  assert.ok(changedBytes <= 256, `conversion changed ${changedBytes} bytes despite moving collection handles`);
  pass('owner-local conversion keeps exact Map/Queue carriers, sharing counts and contents without allocation growth');
  await app.add(5n);
  const converted = {value: 22n, doubled: 44n, leaf: 22n};
  assert.deepEqual(await app.stats(), converted);
  assert.deepEqual(await app.records_snapshot(), convertedRecords);
  const final = await image(id);
  await upgrade(id, artifacts.v2);
  app = actor(id, artifacts.v2);
  assert.deepEqual(await app.stats(), converted);
  assert.deepEqual(await app.records_snapshot(), convertedRecords);
  assert.deepEqual(await image(id), final);
  pass('owner-local v1-to-v2 conversion and subsequent exact v2 KEEP preserve nested stable state');

  await writeFile(join(output, 'result.json'), stringify({status: 'PASS', checks, failures,
    stable: {physical_bytes: final.length, populated_sha256: sha(populated), final_sha256: sha(final),
      high_water_before_reuse: previousHighWater, high_water_after_conversion: highWater(convertedImage),
      conversion_changed_bytes: changedBytes, collection_carrier_bytes: originalRecords.carrier.length,
      shared_values: originalRecords.values.length, v1_fixed_record_bytes: 104, v2_fixed_record_bytes: 120},
    boundary: 'Stable domain records; native retained directory, module cells and attachment descriptors require KEEP',
    server: {path: binary, sha256: sha(await readFile(binary))}, ownedInstance: pic.client.instancePath,
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, value]) => [name, {
      commit: value.manifest.commit, wasm_sha256: value.manifest.wasmSha256, files_checked: value.filesChecked,
    }])), runner_sha256: sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), stringify({checks, failures, error: String(error.stack ?? error)}));
  throw error;
} finally { await session.shutdown(); }
