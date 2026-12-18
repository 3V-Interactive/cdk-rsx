// Selected owning-edge and balanced migration gates on ordinary application subnets.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {join, relative, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value)};
const source = required('source-root'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'), 'Output must be inside source tests/tmp');
const populations = (option('rows') ?? '10000').split(',').map(Number);
assert.ok(populations.every(n => Number.isSafeInteger(n) && n > 0));
const load = name => import(pathToFileURL(join(source, name)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {readRawTrace} = await load('tests/pocketic/native-memory-trace.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const artifacts = {}, checks = [], failures = [], measurements = [], restorations = [];
await mkdir(output, {recursive: false});
const smallOnly = process.argv.includes('--small-only');
assert.ok(!(smallOnly && process.argv.includes('--skip-small')), 'No selected Hylix checks');
for (const name of smallOnly ? ['v1', 'v2'] : ['v1', 'v2', 'bulk', 'bulk-trap']) {
  const stem = required(name), wasm = stem + '.wasm', wire = stem + '.wire.json';
  const {manifest, manifestSha256, filesChecked, outputs} = await verifyBuild(
    stem + '.manifest.json', [wasm, wire], {requireCompletion: true});
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  artifacts[name] = {manifest, manifestSha256, filesChecked, wasm: outputs.get(wasm).bytes,
    iface: JSON.parse(outputs.get(wire).bytes.toString('utf8'))};
}
let ticks = 0;
const session = await createSession({binary, subnets: 1, processingTimeoutMs: 600_000,
  observeTick: event => {if (event.kind === 'tick-post') ticks++}});
const {pic} = session;
const pass = name => {checks.push(name); console.log(name)};
const image = async id => Buffer.from(await pic.getStableMemory(id));
const highWater = bytes => bytes.readBigUInt64LE(40);
const actor = (id, artifact) => createWireActor({pic, canisterId: id, interface: artifact.iface});
const payload = key => Uint8Array.from({length: 24}, () => Number(key) & 255);
// PocketIC can omit Wasm frames. Require the exact Store panic and trap class,
// and check the finish site and method whenever a backtrace is present.
const blockedAtFinish = (endpoint, classification = 'Hylix') => new RegExp(
  String.raw`Store invariant: ${classification}', [^\n]*cdk-rsx-store/src/lib\.rs:\d+:\d+`
  + String.raw`(?:(?![\s\S]*canister_update)|[\s\S]*Context>::finish[\s\S]*canister_update ${endpoint})[\s\S]*CanisterCalledTrap`);
async function install() {
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(artifacts.v1.wasm), arg: encodeWireInit(artifacts.v1.iface, [])});
  return {id, app: actor(id, artifacts.v1)};
}
async function upgrade(id, artifact) {
  const before = ticks;
  await pic.upgradeCanister({canisterId: id, wasm: gzipSync(artifact.wasm), arg: encodeWireInit(artifact.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  return ticks - before;
}
async function rejected(name, pattern, operation) {
  try {await operation(); assert.fail(`${name} unexpectedly succeeded`)}
  catch (error) {
    assert.ok(!String(error).includes('unexpectedly succeeded'));
    assert.match(String(error), pattern);
    failures.push({name, error: String(error)});
  }
}
async function restored(name, id, before, app, expectedStats) {
  const after = await image(id);
  assert.deepEqual(after, before);
  const retainedAttachmentsAndCounter = await app.stats();
  assert.deepEqual(retainedAttachmentsAndCounter, expectedStats);
  restorations.push({name, stable_bytes: before.length, before_sha256: sha(before), after_sha256: sha(after),
    retained_attachments_and_counter: retainedAttachmentsAndCounter});
}
async function sampled(app, rows) {
  const keys = [...new Set([0, 1, 15, 16, 31, 32, Math.floor(rows / 2), rows - 2, rows - 1])]
    .filter(key => key >= 0 && key < rows);
  for (const key of keys) assert.deepEqual(await app.records_get(BigInt(key)), {some: payload(key)});
  assert.equal(await app.records_get(BigInt(rows)), null);
  return keys;
}
try {
  if (!process.argv.includes('--skip-small')) {
    const {id, app} = await install();
    await app.add(17n);
    const originalStats = {value: 17n, doubled: 0n, leaf: 17n};
    assert.deepEqual(await app.stats(), originalStats);
    await app.records_seed(0n, 96n);
    let records = await app.records_snapshot();
    assert.deepEqual(records.owners, Array(96).fill(2n));
    await app.records_replace(50n, Uint8Array.of(9, 8, 7));
    assert.equal(await app.records_move(10n), true);
    assert.equal(await app.records_remove(11n), true);
    assert.deepEqual(await app.records_pop(32n), Array.from({length: 32}, (_, i) => payload(i)));
    records = await app.records_snapshot();
    assert.equal(records.owners[records.keys.indexOf(50n)], 1n);
    const beforeCompact = records;
    await app.records_compact();
    records = await app.records_snapshot();
    assert.deepEqual({...records, edits: beforeCompact.edits, carrier: beforeCompact.carrier}, beforeCompact);
    assert.deepEqual(records.carrier.slice(24), beforeCompact.carrier.slice(24));
    pass('scoped create/share/replace/remove/pop and balanced conversion preserve payloads and shared edges');

    const beforeProjected = records;
    assert.equal(await app.records_projected_edits(1000n), records.edits + 1000n);
    records = await app.records_snapshot();
    assert.deepEqual(records, {...beforeProjected, edits: beforeProjected.edits + 1000n});
    assert.deepEqual(await app.records_retire_buffered(), [1n, 1n]);
    assert.deepEqual(await app.records_snapshot(), records);
    pass('repeated projected writes observe current frame values and dirty temporary records retire current shared owners');

    const populated = await image(id);
    for (let i = 0; i < 8; i++) assert.deepEqual(await app.records_snapshot(), records);
    await restored('read-only queries', id, populated, app, originalStats);
    await rejected('forgotten module writer', blockedAtFinish('records_forget_module_guard', 'Borrowed'),
      () => app.records_forget_module_guard());
    await restored('forgotten module writer', id, populated, app, originalStats);
    assert.deepEqual(await app.records_snapshot(), records);
    for (const [name, endpoint, invoke] of [
      ['forgotten Cell writer', 'records_forget_cell_guard', () => app.records_forget_cell_guard()],
      ['forgotten Map writer', 'records_forget_map_guard', () => app.records_forget_map_guard(records.keys[0])],
    ]) {
      await rejected(name, blockedAtFinish(endpoint), invoke);
      await restored(name, id, populated, app, originalStats);
      assert.deepEqual(await app.records_snapshot(), records);
    }
    assert.equal(await app.records_projected_edits(1n), records.edits + 1n);
    records = {...records, edits: records.edits + 1n};
    const afterGuardRecovery = await image(id);
    assert.deepEqual(await app.records_snapshot(), records);
    pass('forgotten module and nested writers restore the complete image and permit fresh projected work');
    await rejected('forgotten temporary owner', blockedAtFinish('records_forget_owner'),
      () => app.records_forget_owner());
    await restored('forgotten temporary owner', id, afterGuardRecovery, app, originalStats);
    assert.deepEqual(await app.records_snapshot(), records);
    await rejected('retirement rollback', /intentional stable and attachment rollback/, () => app.trap_after_change());
    await restored('late retirement trap', id, afterGuardRecovery, app, originalStats);
    assert.deepEqual(await app.records_snapshot(), records);
    assert.deepEqual(await app.stats(), originalStats);
    pass('forgotten temporary owner and late retirement trap restore the complete stable image');

    await upgrade(id, artifacts.v1);
    assert.deepEqual(await app.records_snapshot(), records);
    await restored('V1 KEEP', id, afterGuardRecovery, app, originalStats);
    assert.deepEqual(await app.stats(), originalStats);
    await upgrade(id, artifacts.v2);
    const v2 = actor(id, artifacts.v2), converted = {...records, version: 2n};
    assert.deepEqual(await v2.records_snapshot(), converted);
    assert.deepEqual(await v2.stats(), {...originalStats, doubled: 34n});
    const convertedImage = await image(id);
    await upgrade(id, artifacts.v2);
    assert.deepEqual(await v2.records_snapshot(), converted);
    await restored('V2 KEEP', id, convertedImage, v2, {...originalStats, doubled: 34n});
    assert.equal(await v2.records_projected_edits(1n), converted.edits + 1n);
    assert.deepEqual(await v2.records_retire_buffered(), [1n, 1n]);
    assert.deepEqual(await v2.records_snapshot(), {...converted, edits: converted.edits + 1n});
    await v2.add(5n);
    assert.deepEqual(await v2.stats(), {value: 22n, doubled: 44n, leaf: 22n});
    pass('temporary-owner cleanup leaves no Global backing before exact V1 KEEP, owner conversion and V2 KEEP');
  }

  if (!process.argv.includes('--skip-small')) {
    // Keep using the V1 client. Both owners and the temporary replacement share
    // a Store frame, then Hylix publishes their dirty segments at frame exit.
    const {id, app} = await install();
    await app.add(17n);
    await app.records_seed(0n, 96n);
    const {carrier} = await app.records_snapshot();
    let version = 1n, value = 17n, edits = 96n;
    const keys = Array.from({length: 96}, (_, i) => BigInt(i));
    const queue = keys.map(payload);
    const values = [...queue];
    const owners = Array(96).fill(2n);
    const stats = () => ({value, doubled: version === 1n ? 0n : 2n * value, leaf: value});
    async function checkOwners() {
      assert.deepEqual(await app.stats(), stats());
      assert.deepEqual(await app.records_snapshot(), {
        keys, values, owners, queue, queue_owners: owners, carrier, edits, version,
        watch: 96n, watch_owners: 1n,
      });
    }
    async function abortFlush() {
      const before = await image(id);
      await rejected('partial stable publication',
        /storage mutation failed: InvalidInput\("injected late Hylix flush failure"\)/,
        () => app.records_publish(100n, true));
      await restored('partial stable publication', id, before, app, stats());
      await checkOwners();
    }
    async function publish(acceptSecond) {
      const first = value + 1n;
      value = acceptSecond ? first + 2n : first;
      assert.deepEqual(await app.records_publish(value, false), acceptSecond ? {ok: value} : {err: value});
      const bytes = Buffer.alloc(8);
      bytes.writeBigUInt64LE(first);
      values[50] = new Uint8Array(bytes);
      owners[50] = 1n;
      edits++;
      await checkOwners();
    }
    async function coldReopen(artifact) {
      const before = await image(id);
      await upgrade(id, artifact);
      await restored('cold publication read', id, before, app, stats());
      await checkOwners();
    }
    await checkOwners();
    await abortFlush();
    await publish(false);
    await coldReopen(artifacts.v1);
    await publish(true);
    await upgrade(id, artifacts.v2);
    version = 2n;
    await checkOwners();
    await abortFlush();
    await publish(false);
    await coldReopen(artifacts.v2);
    pass('late flush abort rolls back both owners. Normal refusal preserves the first edit across cold KEEP');
  }

  for (const [index, rows] of (smallOnly ? [] : populations).entries()) {
    const {id, app} = await install();
    await app.add(17n);
    for (let start = 0; start < rows; start += 512) {
      await app.records_seed(BigInt(start), BigInt(Math.min(512, rows - start)));
      if (start % (512 * 50) === 0) console.log(`seed ${rows}: ${Math.min(rows, start + 512)}`);
    }
    const before = await app.records_summary();
    assert.deepEqual([before.entries, before.pending, before.edits, before.watch], Array(4).fill(BigInt(rows)));
    const sampledKeys = await sampled(app, rows);
    const populated = await image(id), initialHighWater = highWater(populated);
    if (index === 0 && !process.argv.includes('--skip-rollback')) {
      await rejected('bulk conversion rollback', /intentional bulk conversion rollback/, () => upgrade(id, artifacts['bulk-trap']));
      await restored('bulk conversion trap', id, populated, app, {value: 17n, doubled: 0n, leaf: 17n});
      assert.deepEqual(await app.records_summary(), before);
      assert.deepEqual(await app.stats(), {value: 17n, doubled: 0n, leaf: 17n});
      await sampled(app, rows);
      pass(`bulk conversion trap at ${rows} rows restores source code, carrier and complete stable image`);
    }
    await pic.client.post('/update/start_memory_access_tracing', {
      canister_id: Buffer.from(id.toUint8Array()).toString('base64')});
    const rounds = await upgrade(id, artifacts.bulk), bulk = actor(id, artifacts.bulk);
    const instructions = await bulk.bulk_instructions();
    const after = await bulk.records_summary(), converted = await image(id);
    assert.deepEqual({...after, edits: before.edits, version: before.version, carrier: before.carrier}, before);
    assert.equal(after.edits, before.edits + 1n);
    assert.equal(after.version, 2n);
    assert.deepEqual(await bulk.stats(), {value: 17n, doubled: 34n, leaf: 17n});
    assert.deepEqual(after.carrier.slice(24), before.carrier.slice(24));
    assert.ok(highWater(converted) <= initialHighWater, 'consuming conversion must reuse source arena capacity');
    await sampled(bulk, rows);
    const {trace, raw} = await readRawTrace(pic, id);
    const postUpgrade = trace.executions.filter(row => /post.?upgrade/i.test(`${row.api_type} ${row.function}`));
    assert.equal(postUpgrade.length, 1, 'expected one finished post-upgrade execution');
    assert.ok(BigInt(postUpgrade[0].instructions) >= instructions);
    const archive = gzipSync(Buffer.from(raw)), traceName = `trace-${rows}.json.gz`;
    await writeFile(join(output, traceName), archive, {flag: 'wx'});
    const measurement = {rows, bulk_instructions: instructions, install_rounds: rounds, post_upgrade: postUpgrade[0],
      exceeds_default_slice: instructions > 2_000_000_000n, sampled_keys: sampledKeys,
      stable_physical_bytes: converted.length, high_water_before: initialHighWater, high_water_after: highWater(converted),
      before_sha256: sha(populated), after_sha256: sha(converted), trace: {file: traceName, raw_sha256: sha(raw), gzip_sha256: sha(archive)}};
    measurements.push(measurement);
    console.log(json(measurement));
    // Application install debit refills by 2B per scheduler round. This is
    // ordinary idle scheduling at the same clock, not relaxed instruction limits.
    measurement.keep_cooldown_rounds = instructions > 2_000_000_000n ? 16 : 0;
    for (let round = 0; round < measurement.keep_cooldown_rounds; round++) await pic.tick();
    await upgrade(id, artifacts.bulk);
    assert.deepEqual(await bulk.records_summary(), after);
    assert.equal(await bulk.bulk_instructions(), 0n, 'exact KEEP must not repeat the conversion');
    assert.deepEqual(await image(id), converted);
    pass(`balanced ${rows}-row owner-local conversion preserves samples/counts/queue identity and exact subsequent KEEP`);
    await pic.client.post('/update/stop_memory_access_tracing', {
      canister_id: Buffer.from(id.toUint8Array()).toString('base64')});
  }
  if (process.argv.includes('--require-sliced')) assert.ok(measurements.some(m => m.exceeds_default_slice), 'no conversion exceeded the default 2B slice');
  await writeFile(join(output, 'result.json'), json({status: 'PASS', checks, failures, measurements, restorations,
    subnet: {type: 'application', deterministic_time_slicing: true, benchmarking_instruction_limits: false,
      default_install_slice: 2_000_000_000, default_install_message: 300_000_000_000},
    boundary: 'Stable domain collections under one native Store tree; KEEP retains the native directory and module anchors',
    server: {path: binary, sha256: sha(await readFile(binary))},
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, a]) => [name, {
      commit: a.manifest.commit, manifest_sha256: a.manifestSha256,
      wasm_sha256: a.manifest.wasmSha256, files_checked: a.filesChecked}])),
    runner_sha256: sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({checks, failures, measurements, error: String(error.stack ?? error)}));
  throw error;
} finally {await session.shutdown()}
