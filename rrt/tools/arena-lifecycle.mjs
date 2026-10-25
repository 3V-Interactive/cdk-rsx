// Actual IC tests for the composable native runtime. Use independently built
// source variants; never patch a Wasm to simulate a schema or business change.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';

const option = (name, fallback) => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value)};
const source = resolve(option('source-root', fileURLToPath(new URL('../../',import.meta.url))));
const output = required('output');
const relativeOutput = relative(join(source, 'rrt/tmp'), output);
assert.ok(relativeOutput && !relativeOutput.startsWith('..') && !relativeOutput.startsWith('/'), 'Output must be a new directory under the source checkout rrt/tmp directory');
const binary = required('pocket-ic');
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const {createSession} = await import(pathToFileURL(join(source, 'tests/pocketic/session.mjs')));
const {createWireActor, encodeWireInit} = await import(pathToFileURL(join(source, 'cdk-rsx/ver1/tools/wire-client.mjs')));
const {verifyBuild} = await import(pathToFileURL(join(source, 'tests/pocketic/verify-build.mjs')));
await mkdir(output, {recursive: false});
const report = {status: 'running', started_at: new Date().toISOString(), checks: {}, snapshots: {}, rejections: {}, artifacts: {},
  scope: 'Nested native root conversion and allocator/teardown lifecycle fixture; no pending async work or Heavy16 performance claim',
  runner: {path: fileURLToPath(import.meta.url), sha256: sha256(await readFile(fileURLToPath(import.meta.url)))},
  server: {path: binary, sha256: sha256(await readFile(binary)), url: process.env.RRT_PIC_SERVER_URL ?? null}};
const save = () => writeFile(join(output, 'result.json'), stringify(report));
const passed = async name => {report.checks[name] = true; await save(); console.log(`PASS ${name}`)};
let session;
try {
  const artifacts = {};
  for (const name of ['v1', 'business', 'v2', 'incompatible']) {
    const directory = required(name), manifestPath = join(directory, 'manifest.json');
    const {manifest, filesChecked} = await verifyBuild(manifestPath);
    assert.equal(manifest.format, 'rrt-typed-root-artifacts-v1');
    assert.equal(manifest.sourceUnchangedDuringBuild, true);
    const features = {v1: [], business: ['business-two'], v2: ['revision-two'], incompatible: ['incompatible-layout']};
    assert.deepEqual(manifest.features, features[name], `${name} source features`);
    const wasm = await readFile(join(directory, 'reactor_cell.wasm'));
    const raw = await readFile(join(directory, 'reactor_cell.raw.wasm'));
    const iface = JSON.parse(await readFile(join(directory, 'reactor_cell.wire.json'), 'utf8'));
    artifacts[name] = {wasm, iface};
    report.artifacts[name] = {directory, manifest_sha256: sha256(await readFile(manifestPath)), files_checked: filesChecked,
      wasm_sha256: sha256(wasm), raw_sha256: sha256(raw), wasm_bytes: wasm.length, commit: manifest.commit, features: manifest.features};
  }
  assert.notEqual(report.artifacts.v1.raw_sha256, report.artifacts.business.raw_sha256, 'Business change must be a different compiler output');
  assert.notEqual(report.artifacts.v1.wasm_sha256, report.artifacts.business.wasm_sha256);
  await passed('four_source_built_variants_verified');
  session = await createSession({stateDirectory: join(source, 'rrt/tmp/pocketic-state'), binary, subnets: 1});
  const pic = session.pic;
  const canisterId = await pic.createCanister({cycles: 100_000_000_000_000n});
  report.canister_id = canisterId.toText();
  const init = encodeWireInit(artifacts.v1.iface, [7n]);
  await pic.installCode({canisterId, wasm: gzipSync(artifacts.v1.wasm), arg: init});
  const actor = name => createWireActor({pic, canisterId, interface: artifacts[name].iface});
  let api = actor('v1');
  const keep = (name, skip = false) => pic.upgradeCanister({canisterId, wasm: gzipSync(artifacts[name].wasm), arg: init,
    upgradeModeOptions: {skip_pre_upgrade: skip ? [true] : [], wasm_memory_persistence: [{keep: null}]}});
  const checksum = values => values.reduce((a, b) => BigInt.asUintN(64, a * 31n + b), 0n);
  const values = [7n, 8n];
  let increments = 0n;
  function assertPayload(snapshot) {
    assert.equal(snapshot.value, 7n + increments);
    assert.equal(snapshot.len, BigInt(values.length));
    assert.equal(snapshot.checksum, checksum(values));
    assert.equal(snapshot.leaf.value, 17n + increments);
    assert.equal(snapshot.leaf.len, 2048n);
    assert.equal(snapshot.leaf.checksum, checksum(Array.from({length: 2048}, (_, n) => BigInt((17 + n) % 251))));
    assert.equal(snapshot.leaf.strong, 2n, 'Exactly one retained owner and one inventoried transient alias');
    assert.equal(snapshot.branch, 55n); // Branch seed 27 plus its own leaf seed 28.
    assert.ok(snapshot.buffer > 0n && snapshot.leaf.buffer > 0n);
  }
  async function append(count, seed) {
    const snapshot = await api.append(count, seed);
    increments += BigInt(count);
    for (let n = 0; n < count; n++) values.push(seed + BigInt(n));
    assertPayload(snapshot);
    return snapshot;
  }
  async function reject(name, operation, pattern) {
    let failure;
    try {await operation()} catch (error) {failure = String(error)}
    assert.ok(failure, `${name} must reject`);
    if (pattern) assert.match(failure, pattern);
    report.rejections[name] = failure;
  }
  const installed = await api.state();
  assertPayload(installed);
  assert.equal(installed.schema, 1); assert.equal(installed.business, 1);
  assert.equal(installed.added, 0n); assert.equal(installed.leaf.added, 0n);
  assert.equal(installed.fail_upgrade, false);
  report.snapshots.installed = installed;
  await passed('v1_install_has_one_nested_root_and_inventoried_alias');
  let before = await append(128, 100n);
  assert.deepEqual(await api.tree_probe(), {moved: true, cycle_rejected: true, forgotten_retired: true, stale_rejected: true});
  assert.deepEqual(await api.state(), before);
  await passed('child_move_cycle_rejection_forgotten_ticket_retirement_and_stale_binding');
  await reject('ordinary_late_trap', () => api.trap_after_append(4096, 900n), /intentional retained allocator rollback/);
  assert.deepEqual(await api.state(), before);
  before = await append(17, 500n);
  await passed('ordinary_ic_trap_rolls_back_native_allocations_and_payloads');
  await keep('business'); api = actor('business');
  before = {...before, business: 2};
  assert.deepEqual(await api.state(), before);
  await passed('changed_business_wasm_preserves_native_addresses_and_payloads');
  for (let n = 0; n < 3; n++) {
    await keep('business');
    assert.deepEqual(await api.state(), before);
  }
  await passed('repeated_keep_drops_transient_cycle_and_retained_alias_before_static_reset');
  await reject('skip_old_shutdown', () => keep('business', true));
  assert.deepEqual(await api.state(), before);
  await passed('clean_marker_cannot_be_reused_by_skip_pre_upgrade');
  await reject('incompatible_physical_layout', () => keep('incompatible'));
  assert.deepEqual(await api.state(), before);
  await passed('changed_physical_layout_rejected_without_reinterpreting_saved_state');
  await api.set_upgrade_failure(true);
  before = await api.state(); assertPayload(before); assert.equal(before.fail_upgrade, true);
  await reject('nested_conversion_late_trap', () => keep('v2'), /intentional nested root conversion rollback/);
  assert.deepEqual(await api.state(), before);
  await append(9, 700n);
  await api.set_upgrade_failure(false);
  before = await api.state(); assertPayload(before);
  await passed('nested_conversion_trap_restores_old_code_memory_allocator_and_services');
  report.snapshots.before_conversion = before;
  await keep('v2'); api = actor('v2');
  const converted = await api.state();
  assert.deepEqual(converted, {...before, schema: 2, business: 1, added: 900n, leaf: {...before.leaf, added: 700n}});
  assertPayload(converted);
  report.snapshots.converted = converted;
  await passed('root_and_children_convert_without_copying_unchanged_payload_buffers');
  for (let n = 0; n < 2; n++) {
    await keep('v2');
    assert.deepEqual(await api.state(), converted);
  }
  await passed('already_converted_root_reopens_without_reapplying_v1_conversion');
  const final = await append(256, 1000n);
  assert.deepEqual(await api.tree_probe(), {moved: true, cycle_rejected: true, forgotten_retired: true, stale_rejected: true});
  assert.deepEqual(await api.state(), final);
  report.snapshots.final = final;
  await passed('converted_modules_continue_to_mutate_and_manage_nested_owners');
  const freshId = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: freshId, wasm: gzipSync(artifacts.v2.wasm), arg: encodeWireInit(artifacts.v2.iface, [7n])});
  const fresh = await createWireActor({pic, canisterId: freshId, interface: artifacts.v2.iface}).state();
  assert.deepEqual(fresh, {...installed, schema: 2, added: 900n, buffer: fresh.buffer, leaf: {...installed.leaf, added: 700n, buffer: fresh.leaf.buffer}});
  assert.ok(fresh.buffer > 0n && fresh.leaf.buffer > 0n);
  report.snapshots.fresh_v2 = fresh;
  await passed('fresh_v2_install_needs_no_historical_root');
  report.status = 'passed';
} catch (error) {
  report.status = 'failed'; report.error = String(error.stack ?? error); throw error;
} finally {
  report.finished_at = new Date().toISOString();
  await save();
  if (session) await session.shutdown();
}
