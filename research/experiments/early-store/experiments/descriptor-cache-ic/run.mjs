import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';

const [outputArg, toolRootArg] = process.argv.slice(2);
assert.ok(outputArg && toolRootArg, 'usage: node run.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT');
const output = resolve(outputArg), tools = resolve(toolRootArg);
const {IDL} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/candid/index.js`));
const {Principal} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js`));
const {createSession} = await import(pathToFileURL(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`));
const binary = `${tools}/ver1/tmp/pocketic16/pocket-ic`;
const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : ArrayBuffer.isView(value) ? Array.from(value) : value;
const build = JSON.parse(await readFile(`${output}/build-receipt.json`, 'utf8'));
assert.equal(build.status, 'built_with_unchanged_sources');
assert.equal(build.source_unchanged, true);
const artifacts = {};
for (const name of ['v1', 'replacement', 'incompatible']) {
  const dir = `${output}/${name}`, stem = 'descriptor-cache-lifecycle';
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
const {pic} = session, checks = [], rejections = [];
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
async function drain(actor) {
  const initial = await actor.reclaim(0);
  assert.equal(initial[0], 0n);
  let turns = 0, units = 0n, pending = initial[1];
  while (pending) {
    const result = await actor.reclaim(1);
    assert.ok(result[0] <= 1n);
    units += result[0]; pending = result[1];
    assert.ok(++turns < 1024);
  }
  assert.deepEqual(await actor.reclaim(0), [0n, false]);
  return {initialPending: initial[1], turns, units};
}
try {
  // A separate owner population keeps descriptor serial reuse deterministic.
  // Every cache_touch is a returning Write update, including the first call
  // after a trap. No manual Store reopen/reset or query can mask stale cache.
  const cache = await install(artifacts.v1);
  const pair = Array.from(await cache.actor.cache_prepare());
  const a = Number(pair[0]), b = Number(pair[1]);
  assert.notEqual(pair[2], pair[3]); assert.equal(pair[2] & 63n, pair[3] & 63n);
  const first = Array.from(await cache.actor.cache_touch(a));
  assert.equal(first[0], BigInt(a));
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), first);
  const sibling = Array.from(await cache.actor.cache_touch(b));
  assert.equal(sibling[0], BigInt(b));
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), first);
  checked('warm_returning_Write_updates_and_full_key_descriptor_collision', {pair, first, sibling});

  let current = Array.from(await cache.actor.cache_replace_root(a, 991n, false));
  assert.equal(current[0], 991n); assert.deepEqual(current.slice(1, 3), first.slice(1, 3));
  assert.ok(current[3] > first[3]); assert.notDeepEqual(current.slice(4), first.slice(4));
  assert.deepEqual(Array.from(await cache.actor.cache_touch(b)), sibling);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  checked('colliding_current_root_revision_and_typed_payload_replacement', {before: first, after: current});

  const cacheBeforeTrap = await status(cache.id);
  await reject(() => cache.actor.cache_replace_root(a, 777n, true), /intentional warm descriptor rollback/);
  // This first post-trap access uses Write and the same HostedStore cache.
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(b)), sibling);
  assert.equal((await status(cache.id)).memory_size, cacheBeforeTrap.memory_size);
  checked('late_trap_restores_warm_Write_descriptor_and_root_without_reopen');

  await keep(cache.id, artifacts.replacement);
  assert.equal(await cache.actor.binary_revision(), 2);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  current = Array.from(await cache.actor.cache_replace_root(a, 992n, false));
  assert.equal(current[0], 992n);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  checked('warm_cache_checked_startup_reset_first_KEEP_and_post_KEEP_write');

  const cacheBeforeBad = await status(cache.id);
  await pic.stopCanister({sender: owner, canisterId: cache.id});
  await reject(() => upgrade(cache.id, artifacts.incompatible), /SchemaMismatch/);
  await pic.startCanister({sender: owner, canisterId: cache.id});
  assert.equal(await cache.actor.binary_revision(), 2);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  assert.deepEqual((await status(cache.id)).module_hash, cacheBeforeBad.module_hash);
  checked('warm_cache_incompatible_contract_rejection_preserves_binary_and_Write_state');

  await keep(cache.id, artifacts.v1);
  assert.equal(await cache.actor.binary_revision(), 1);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), current);
  current = Array.from(await cache.actor.cache_replace_root(a, 993n, false));
  assert.equal(current[0], 993n);
  checked('warm_cache_second_KEEP_reset_and_post_KEEP_root_replacement');

  await cache.actor.cache_retire(a);
  const cacheCleanup = await drain(cache.actor);
  assert.equal(cacheCleanup.initialPending, true);
  assert.equal(await cache.actor.cache_old_rejects(), true);
  const reused = Array.from(await cache.actor.cache_reuse(a, 1234n));
  assert.equal(reused[0], 1234n); assert.equal(reused[1], current[1]); assert.notEqual(reused[2], current[2]);
  assert.equal(await cache.actor.cache_old_rejects(), true);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(a)), reused);
  assert.deepEqual(Array.from(await cache.actor.cache_touch(b)), sibling);
  checked('warm_retired_descriptor_bounded_cleanup_serial_reuse_and_stale_Write_rejection', {cacheCleanup, old: current, reused});

  const {id, actor} = await install(artifacts.v1);
  assert.equal(await actor.binary_revision(), 1);
  const layout = await actor.layout();
  assert.ok(layout[0] <= 128n && layout[0] > 32n);
  assert.deepEqual(layout.slice(3), [true, false, true]);
  assert.equal((await actor.snapshot()).document_copies, 0);
  await actor.populate(7n, false);
  const populated = await actor.snapshot();
  assert.deepEqual(Buffer.from(populated.document_bytes), Buffer.alloc(4096, 7));
  assert.deepEqual(populated.document_counter, [7n]);
  assert.deepEqual(Array.from(populated.child_values), [107n, 107n]);
  assert.deepEqual(populated.child_ids[0], populated.child_ids[1]);
  assert.deepEqual(populated.fallback_edges[0], populated.fallback_edges[1]);
  assert.equal(populated.document_copies, 2); assert.equal(populated.fallback_copies, 2);
  assert.equal(populated.fallback_sum, 7n * 65536n); assert.equal(populated.scalar, 7n);
  assert.deepEqual(await actor.audit(), [4n, 2n]);
  checked('fitting_owning_bytes_and_cell_aliases_plus_64KiB_external_fallback', {layout});

  await actor.detach_one();
  assert.deepEqual(await actor.audit(), [2n, 1n]);
  const detached = await actor.snapshot();
  assert.equal(detached.document_copies, 1); assert.equal(detached.fallback_copies, 1);
  assert.deepEqual(detached.child_ids, populated.child_ids);
  await actor.move_last();
  assert.deepEqual(await actor.snapshot(), detached);
  assert.deepEqual(await actor.audit(), [2n, 1n]);
  checked('alias_multiplicity_and_last_detach_reattach_within_one_write');

  await actor.set_scalar(999n);
  const committed = await actor.snapshot();
  assert.equal(committed.scalar, 999n);
  assert.deepEqual({...committed, scalar: detached.scalar}, detached);
  checked('zero_reference_ValueSlot_scalar_replacement');
  const beforeTrap = await status(id);
  await reject(() => actor.populate(11n, true), /intentional ValueSlot publication rollback/);
  assert.deepEqual(await actor.snapshot(), committed);
  assert.equal((await status(id)).memory_size, beforeTrap.memory_size);
  checked('late_endpoint_trap_restores_inline_fallback_aliases_and_memory_size');

  await keep(id, artifacts.replacement);
  assert.equal(await actor.binary_revision(), 2);
  assert.deepEqual(await actor.snapshot(), committed);
  assert.deepEqual(await actor.audit(), [2n, 1n]);
  await actor.set_scalar(1000n);
  const kept = await actor.snapshot();
  assert.equal(kept.scalar, 1000n);
  checked('changed_binary_first_KEEP_and_post_KEEP_write');

  const bad = await install(artifacts.incompatible);
  assert.deepEqual(await bad.actor.layout(), layout);
  await bad.actor.populate(3n, false);
  assert.deepEqual((await bad.actor.snapshot()).document_counter, [3n]);
  const beforeBad = await status(id);
  await pic.stopCanister({sender: owner, canisterId: id});
  await reject(() => upgrade(id, artifacts.incompatible), /SchemaMismatch/);
  await pic.startCanister({sender: owner, canisterId: id});
  assert.equal(await actor.binary_revision(), 2);
  assert.deepEqual(await actor.snapshot(), kept);
  assert.deepEqual((await status(id)).module_hash, beforeBad.module_hash);
  checked('same_size_nested_ValueSlot_contract_rejection_preserves_state_and_binary');

  await keep(id, artifacts.v1);
  assert.equal(await actor.binary_revision(), 1);
  assert.deepEqual(await actor.snapshot(), kept);
  await actor.set_scalar(1001n);
  assert.equal((await actor.snapshot()).scalar, 1001n);
  assert.deepEqual(await actor.audit(), [2n, 1n]);
  checked('changed_binary_second_KEEP_and_post_KEEP_write');

  await actor.drop_all();
  const empty = await actor.snapshot();
  assert.equal(empty.document_copies, 0); assert.equal(empty.fallback_copies, 0);
  assert.equal(empty.scalar, 1001n);
  assert.deepEqual(await actor.stale_copies_reject(), [true, true]);
  const detachedCleanup = await drain(actor);
  checked('last_detach_finalization_rejects_transient_stale_copies', detachedCleanup);

  const churn = [];
  for (let round = 0; round < 3; round++) {
    await actor.discard_batch(32);
    const progress = await drain(actor);
    assert.equal(progress.initialPending, true);
    churn.push(progress);
  }
  assert.ok(churn.every(row => row.units === churn[0].units));
  assert.deepEqual(await actor.stale_copies_reject(), [true, true]);
  checked('three_32_payload_churn_batches_reclaim_with_exact_budget_one', {churn});
  await actor.populate(13n, false);
  const final = await actor.snapshot();
  assert.equal(final.fallback_sum, 13n * 65536n);
  assert.deepEqual(Buffer.from(final.document_bytes), Buffer.alloc(4096, 13));
  assert.notDeepEqual(final.child_ids[0], populated.child_ids[0]);
  assert.deepEqual(await actor.audit(), [4n, 2n]);
  assert.deepEqual(await actor.stale_copies_reject(), [true, true]);
  checked('post_cleanup_reuse_keeps_old_copies_stale_and_new_aliases_live');

  const receipt = {scope: 'Focused descriptor5388 warm-cache actualIC lifecycle plus unchanged ValueSlot alias/fallback checks; no throughput claim or old-format rerun',
    passed: true, checks, rejections, build, pocketIc: {binary, sha256: hash(await readFile(binary))},
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, item]) => [name, {path: item.path, sha256: item.sha256, bytes: item.bytes.length}])),
    harness: {path: import.meta.filename, sha256: hash(await readFile(import.meta.filename))},
    sessionHelper: {path: `${tools}/rrt/bench/chat-rsx/bench/session.mjs`, sha256: hash(await readFile(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`))},
    wall_millis: performance.now() - started, final};
  await writeFile(`${output}/actual-ic-receipt.json`, JSON.stringify(receipt, json, 2) + '\n');
  console.log(JSON.stringify({passed: true, checks: checks.length, wall_millis: receipt.wall_millis}));
} finally {
  await session.shutdown();
}
