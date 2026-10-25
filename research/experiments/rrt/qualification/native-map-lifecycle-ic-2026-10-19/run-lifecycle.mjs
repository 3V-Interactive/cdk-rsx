// Reuse the qualified ValueSlot lifecycle protocol and the existing pic-js host.
import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';

const [outputArg, toolRootArg] = process.argv.slice(2);
assert.ok(outputArg && toolRootArg, 'usage: node run-lifecycle.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT');
const output = resolve(outputArg), tools = resolve(toolRootArg);
const {IDL} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js`));
const {Principal} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js`));
const {createSession} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`));
const binary = `${tools}/ver1/tmp/pocketic16/pocket-ic`;
const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : ArrayBuffer.isView(value) ? Array.from(value) : value;
const vector = value => Array.from(value);
const build = JSON.parse(await readFile(`${output}/build-receipt.json`, 'utf8'));
assert.equal(build.status, 'built_with_unchanged_sources');
assert.equal(build.source_unchanged, true);
const artifacts = {};
for (const name of ['v1', 'replacement', 'incompatible']) {
  const dir = `${output}/${name}`, stem = 'native-map-lifecycle';
  const receipt = JSON.parse(await readFile(`${dir}/${stem}.build.json`, 'utf8'));
  assert.equal(receipt.candid_source, "root::candid() from the application's native rlib");
  assert.equal(receipt.cargo_fingerprint, 'content');
  assert.equal(receipt.qualification, undefined);
  const marker = await readFile(`${dir}/${stem}.SHA256SUMS`, 'utf8');
  const lines = marker.trimEnd().split('\n');
  assert.equal(lines.length, 6);
  for (const line of lines) {
    const [digest, file] = line.split('  ');
    assert.equal(hash(await readFile(`${dir}/${file}`)), digest);
  }
  const bytes = await readFile(`${dir}/${stem}.wasm`);
  assert.equal(hash(bytes), build.artifacts.find(row => row.revision === name).wasm_sha256);
  artifacts[name] = {bytes, definitions: await import(pathToFileURL(`${dir}/bindings.mjs`)),
    path: `${dir}/${stem}.wasm`, sha256: hash(bytes)};
}
assert.equal(new Set(Object.values(artifacts).map(item => item.sha256)).size, 3);
const request = IDL.Record({canister_id: IDL.Principal});
const statusType = IDL.Record({memory_size: IDL.Nat, module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});
const session = await createSession({binary, subnets: 1});
const {pic} = session, checks = [], rejections = [], snapshots = [];
const started = performance.now();
function checked(name, details = {}) {
  checks.push({name, ...details});
  console.log(JSON.stringify({passed: name, ...details}, json));
}
async function status(id) {
  const result = await pic.client.updateCall({canisterId: Principal.managementCanister(), sender: owner,
    effectivePrincipal: {canisterId: id}, method: 'canister_status',
    payload: new Uint8Array(IDL.encode([request], [{canister_id: id}]))});
  return IDL.decode([statusType], result.body)[0];
}
async function install(artifact) {
  const id = await pic.createCanister({sender: owner, cycles: 100_000_000_000_000n});
  await pic.installCode({sender: owner, canisterId: id, wasm: gzipSync(artifact.bytes),
    arg: IDL.encode(artifact.definitions.init({IDL}), [])});
  const actor = pic.createActor(artifact.definitions.idlFactory, id);
  actor.setPrincipal(owner);
  return {id, actor};
}
async function upgrade(id, artifact) {
  await pic.upgradeCanister({sender: owner, canisterId: id, wasm: gzipSync(artifact.bytes), arg: IDL.encode([], []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}
async function keep(id, artifact) {
  await pic.stopCanister({sender: owner, canisterId: id});
  await upgrade(id, artifact);
  await pic.startCanister({sender: owner, canisterId: id});
}
async function reject(body, pattern) {
  let error;
  try { await body(); } catch (caught) { error = String(caught); }
  assert.ok(error, 'operation must reject');
  assert.match(error, pattern);
  rejections.push(error);
}
async function summary(actor, label) {
  const value = vector(await actor.lc_summary());
  assert.equal(value.length, 1 + Number(value[0]) * 10);
  snapshots.push({label, value});
  return value;
}
function checkHead(state, index, key, marker, seed) {
  const head = state.slice(1 + index * 10, 11 + index * 10);
  assert.deepEqual(head.slice(0, 6), [BigInt(key), BigInt(marker), BigInt(seed * 512), 2_000_000n, 2_000_000n, 0n]);
  return head;
}
function ids(head) { return head.slice(6); }
async function bodies(actor, key, seed, kinds = [0, 1, 2, 3]) {
  const result = [];
  for (const kind of kinds) {
    const digest = createHash('sha256');
    for (let offset = 0; offset < 2_000_000; offset += 1_000_000) {
      const actual = Buffer.from(await actor.lc_body(key, kind, offset, 1_000_000));
      assert.equal(actual.length, 1_000_000);
      const expected = Buffer.alloc(1_000_000), tag = kind === 3 ? 29 : 17;
      for (let i = 0; i < expected.length; i++) expected[i] = ((offset + i) * 13 + seed + tag) % 251;
      assert.deepEqual(actual, expected);
      digest.update(actual);
    }
    result.push({kind, bytes: 2_000_000, sha256: digest.digest('hex')});
  }
  return result;
}
async function drain(actor) {
  const initial = await actor.lc_reclaim(0);
  assert.equal(initial[0], 0n);
  let turns = 0, units = 0n, pending = initial[1];
  while (pending) {
    const result = await actor.lc_reclaim(1);
    assert.ok(result[0] <= 1n);
    units += result[0]; pending = result[1];
    assert.ok(++turns < 4096);
  }
  assert.deepEqual(await actor.lc_reclaim(0), [0n, false]);
  return {initialPending: initial[1], turns, units};
}
let passed = false, failure;
try {
  const {id, actor} = await install(artifacts.v1);
  assert.equal(await actor.binary_revision(), 1);
  const layout = vector(await actor.lc_layout());
  assert.deepEqual(layout, [512n, 4136n, 384n, 2_000_000n]);
  assert.deepEqual(await summary(actor, 'empty'), [0n]);
  assert.equal(await actor.lc_captured_present(), false);
  await actor.lc_populate(7n, false);
  const populated = await summary(actor, 'populated');
  assert.equal(populated[0], 2n);
  const original = checkHead(populated, 0, 0, 7, 7);
  assert.deepEqual(ids(checkHead(populated, 1, 1, 7, 7)), ids(original));
  assert.deepEqual(vector(await actor.lc_audit()), [6n, 2n]);
  checked('two_heads_three_exact_2MB_aliases_and_external_ValueSlot_fallback', {layout, bodies: await bodies(actor, 0, 7)});

  await actor.lc_capture();
  assert.equal(await actor.lc_captured_present(), true);
  await actor.lc_detach_one();
  const detached = await summary(actor, 'one_detached');
  assert.equal(detached[0], 1n);
  assert.deepEqual(ids(checkHead(detached, 0, 1, 7, 7)), ids(original));
  assert.deepEqual(vector(await actor.lc_audit()), [3n, 1n]);
  await actor.lc_move_last();
  const moved = await summary(actor, 'last_detach_and_reattach');
  assert.equal(moved[0], 1n);
  assert.deepEqual(ids(checkHead(moved, 0, 2, 7, 7)), ids(original));
  assert.deepEqual(await actor.lc_stale_copies(), [false, false]);
  assert.deepEqual(vector(await actor.lc_audit()), [3n, 1n]);
  checked('exact_multiplicity_and_last_remove_reattach_in_one_write');

  await actor.lc_set_marker(999n);
  const committed = await summary(actor, 'marker_999');
  checkHead(committed, 0, 2, 999, 7);
  const beforeTrap = await status(id);
  await reject(() => actor.lc_populate(11n, true), /intentional NativeMap late publication rollback/);
  assert.deepEqual(await summary(actor, 'after_late_trap'), committed);
  assert.equal((await status(id)).memory_size, beforeTrap.memory_size);
  assert.equal(await actor.lc_captured_present(), true);
  assert.deepEqual(await actor.lc_stale_copies(), [false, false]);
  assert.deepEqual(vector(await actor.lc_audit()), [3n, 1n]);
  checked('late_endpoint_trap_restores_publication_aliases_fallback_and_memory_size', {memory_size: beforeTrap.memory_size, bodies: await bodies(actor, 2, 7)});

  await keep(id, artifacts.replacement);
  assert.equal(await actor.binary_revision(), 2);
  assert.deepEqual(await summary(actor, 'first_KEEP'), committed);
  assert.deepEqual(vector(await actor.lc_audit()), [3n, 1n]);
  assert.equal(await actor.lc_captured_present(), false);
  await actor.lc_set_marker(1000n);
  const kept = await summary(actor, 'post_KEEP_write');
  checkHead(kept, 0, 2, 1000, 7);
  checked('changed_binary_first_KEEP_resets_transient_copies_and_accepts_post_KEEP_write');

  const bad = await install(artifacts.incompatible);
  assert.deepEqual(vector(await bad.actor.lc_layout()), layout);
  await bad.actor.lc_populate(3n, false);
  const badState = await summary(bad.actor, 'valid_incompatible_fresh_install');
  checkHead(badState, 0, 0, 3, 3);
  const beforeBad = await status(id);
  await pic.stopCanister({sender: owner, canisterId: id});
  await reject(() => upgrade(id, artifacts.incompatible), /SchemaMismatch/);
  await pic.startCanister({sender: owner, canisterId: id});
  assert.equal(await actor.binary_revision(), 2);
  assert.deepEqual(await summary(actor, 'after_rejected_KEEP'), kept);
  const afterBad = await status(id);
  assert.deepEqual(afterBad.module_hash, beforeBad.module_hash);
  assert.equal(afterBad.memory_size, beforeBad.memory_size);
  checked('same_size_nested_native_value_contract_rejected_before_saved_state_interpretation');

  await keep(id, artifacts.v1);
  assert.equal(await actor.binary_revision(), 1);
  assert.deepEqual(await summary(actor, 'second_KEEP'), kept);
  assert.equal(await actor.lc_captured_present(), false);
  await actor.lc_set_marker(1001n);
  checkHead(await summary(actor, 'second_post_KEEP_write'), 0, 2, 1001, 7);
  assert.deepEqual(vector(await actor.lc_audit()), [3n, 1n]);
  checked('changed_binary_second_KEEP_and_post_KEEP_write', {bodies: await bodies(actor, 2, 7)});

  await actor.lc_capture();
  await actor.lc_clear();
  assert.deepEqual(await summary(actor, 'cleared_live_map_owner'), [0n]);
  assert.deepEqual(await actor.lc_stale_copies(), [true, true]);
  checked('last_detach_retires_non_owning_transient_copies_while_map_owner_remains_live', await drain(actor));
  const churn = [];
  for (let round = 0; round < 3; round++) {
    await actor.lc_retire_batch(4);
    assert.deepEqual(await summary(actor, `retired_batch_${round}`), [0n]);
    const progress = await drain(actor);
    assert.equal(progress.initialPending, true);
    churn.push(progress);
    assert.deepEqual(await actor.lc_stale_copies(), [true, true]);
  }
  assert.ok(churn.every(row => row.units === churn[0].units));
  checked('three_four_payload_batches_with_live_empty_owner_reclaim_at_exact_budget_one', {churn});

  await actor.lc_populate(13n, false);
  const reused = await summary(actor, 'new_incarnations');
  assert.equal(reused[0], 2n);
  const fresh = checkHead(reused, 0, 0, 13, 13);
  assert.notDeepEqual(ids(fresh).slice(0, 2), ids(original).slice(0, 2));
  assert.notDeepEqual(ids(fresh).slice(2), ids(original).slice(2));
  assert.deepEqual(ids(checkHead(reused, 1, 1, 13, 13)), ids(fresh));
  assert.deepEqual(vector(await actor.lc_audit()), [6n, 2n]);
  assert.deepEqual(await actor.lc_stale_copies(), [true, true]);
  checked('post_cleanup_reuse_keeps_old_copies_stale_and_new_aliases_live', {bodies: await bodies(actor, 0, 13)});
  await actor.lc_clear();
  const finalCleanup = await drain(actor);
  assert.deepEqual(await summary(actor, 'final_empty_live_owner'), [0n]);
  assert.deepEqual(await actor.lc_stale_copies(), [true, true]);
  checked('final_cleanup_has_zero_pending_work', finalCleanup);
  passed = true;
} catch (error) {
  failure = String(error.stack ?? error);
  throw error;
} finally {
  const receipt = {scope: 'NativeMap primitive e757 actual IC ownership/lifecycle qualification on phase4 Store; no Takt throughput claim, no custom observer, no Cell/cache candidate',
    passed, failure, checks, rejections, snapshots, build, pocketIc: {binary, sha256: hash(await readFile(binary))},
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, item]) => [name, {path: item.path, sha256: item.sha256, bytes: item.bytes.length}])),
    harness: {path: import.meta.filename, sha256: hash(await readFile(import.meta.filename))},
    sessionHelper: {path: `${tools}/rrt/bench/chat-rsx/bench/session.mjs`, sha256: hash(await readFile(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`))},
    wall_millis: performance.now() - started};
  await writeFile(`${output}/actual-ic-receipt.json`, JSON.stringify(receipt, json, 2) + '\n');
  console.log(JSON.stringify({passed, checks: checks.length, wall_millis: receipt.wall_millis}));
  await session.shutdown();
}
