// Actual sparse memory32 growth, shared ownership, rollback and exact-image KEEP.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';

const option = (name, fallback) => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value)};
const source = resolve(option('source-root', fileURLToPath(new URL('../../', import.meta.url))));
const stem = required('artifact'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'), 'Results belong in source-root/tests/tmp');
const load = path => import(pathToFileURL(join(source, path)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const {resources} = await load('tests/pocketic/resources.mjs');
const require = createRequire(join(source, 'tests/pocketic/package.json'));
const {IDL} = require('@icp-sdk/core/candid');
const {Principal} = require('@icp-sdk/core/principal');
const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const GiB = 1n << 30n, page = 65_536n, limit = 4n * GiB - page, highBytes = GiB - page;
const checks = [], rejections = [], snapshots = [];
await mkdir(output, {recursive: false});
const report = {status: 'running', checks, rejections, snapshots,
  scope: 'Sparse actual wasm32 address-cap qualification. Logical memory size is not touched/resident payload; no heap export or large Rust slice.',
  server: {path: binary, sha256: sha(await readFile(binary))},
  runner_sha256: sha(await readFile(fileURLToPath(import.meta.url)))};
let session;

function allocation(value, address, bytes) {
  assert.equal(value.address, address);
  assert.equal(value.bytes, bytes);
  assert.equal(value.owned, true);
  assert.equal(value.payload_valid, true);
}
function empty(value) {
  assert.deepEqual(value, {address: 0n, bytes: 0n, owned: false, payload_valid: true});
}
function atLimit(value) {
  assert.equal(value.pointer_width, 32);
  assert.equal(value.address_limit, limit);
  assert.equal(value.committed_pages, 65_535n);
}
const pattern = (seed, tail) => Uint8Array.from({length: 64}, (_, index) => (seed + 17 * index + (tail ? 128 : 0)) & 255);
const pass = name => {checks.push(name); console.log(name)};

try {
  const {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  const memory = JSON.parse(await readFile(stem + '.memory.json', 'utf8'));
  const inspect = JSON.parse(await readFile(stem + '.inspect.json', 'utf8'));
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.target, 'wasm32-unknown-unknown');
  assert.equal(manifest.canonicalBuild.wire_source, "generated __cdk_rsx_wire_interface symbol from the application's native rlib");
  assert.equal(memory.pointer_width, 32);
  assert.equal(memory.memory64, false);
  assert.equal(memory.platform_format, 33);
  assert.equal(memory.address_limit, Number(limit));
  assert.equal(memory.initial_memory_bytes, 481 * Number(page));
  assert.equal(inspect.pointer_width, 32);
  assert.equal(inspect.memory64, false);
  report.artifact = {stem, wasm_sha256: manifest.wasmSha256, files_checked: filesChecked, memory, inspect};
  const wasm = await readFile(stem + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256);
  const iface = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  session = await createSession({binary, subnets: 1});
  const {pic} = session;
  report.ownedInstance = pic.client.instancePath;
  const id = await pic.createCanister({sender: owner, controllers: [owner], cycles: 1_000_000_000_000_000_000n});
  report.canister = id.toText();

  // The pinned PIC JS version does not expose wasm_memory_limit in its settings
  // helper. Use its existing typed client at this fixed public Candid boundary.
  const settings = IDL.Record({canister_id: IDL.Principal,
    settings: IDL.Record({wasm_memory_limit: IDL.Opt(IDL.Nat)})});
  const changed = await pic.client.updateCall({canisterId: Principal.managementCanister(), sender: owner,
    effectivePrincipal: {canisterId: id}, method: 'update_settings',
    payload: new Uint8Array(IDL.encode([settings], [{canister_id: id, settings: {wasm_memory_limit: [4n * GiB]}}]))});
  IDL.decode([], changed.body);
  await pic.installCode({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: encodeWireInit(iface, [])});
  let app = createWireActor({pic, canisterId: id, interface: iface, sender: owner});
  const snapshot = async label => {
    const value = await app.snapshot();
    snapshots.push({label, ...value});
    return value;
  };
  const management = async label => {
    const value = await resources(pic, [{canisterId: id, index: 0}], owner);
    assert.equal(value.rows[0].settings.wasm_memory_limit, 4n * GiB);
    (report.management ??= []).push({label, ...value});
    return value.rows[0];
  };
  const upgrade = async () => {
    await pic.upgradeCanister({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: encodeWireInit(iface, []),
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
    app = createWireActor({pic, canisterId: id, interface: iface, sender: owner});
  };

  const initial = await snapshot('initial');
  assert.equal(initial.committed_pages, 481n);
  empty(initial.retained);
  initial.runtime.forEach(empty);
  await management('configured-before-growth');
  pass('canonical memory32 artifact installs with an explicitly verified 4 GiB canister setting');

  const before = await app.allocate_retained(0x31);
  snapshots.push({label: 'retained-at-cap', ...before});
  atLimit(before);
  allocation(before.retained, 3n * GiB, highBytes);
  allocation(before.runtime[0], GiB, GiB);
  allocation(before.runtime[1], 2n * GiB, GiB);
  empty(before.runtime[2]);
  assert.equal(before.revision, 1n);
  assert.deepEqual(await app.retained_window(0n, 64), {some: pattern(0x31, false)});
  assert.deepEqual(await app.retained_window(highBytes - 64n, 64), {some: pattern(0x31, true)});
  const grown = await management('grown-to-cap');
  assert.equal(grown.memory_metrics.wasm_memory_size, limit);
  assert.equal(grown.memory_metrics.stable_memory_size, 0n);
  pass('shared provider reaches 65,535 pages; retained head at 3 GiB and tail at 4 GiB minus 64 KiB roundtrip');

  for (const [offset, length] of [[highBytes - 63n, 64], [highBytes, 1], [(1n << 64n) - 1n, 64], [0n, 65], [64n, 1]]) {
    assert.equal(await app.retained_window(offset, length), null);
  }
  const rejected = await app.capacity_rejections();
  report.capacityRejections = rejected;
  assert.deepEqual(rejected, {runtime_capacity: true, runtime_address: 0n, retained_capacity: true, memory_grow: true,
    retained_outside_limit: true, runtime_outside_limit: true});
  assert.deepEqual(await snapshot('after-capacity-rejections'), before);
  pass('valid Rust allocation requests reject at capacity, one-page memory.grow rejects at the module cap, and bounded windows reject overflow');

  let trapped;
  try {await app.release_and_trap()} catch (error) {trapped = String(error)}
  assert.ok(trapped, 'ownership-changing update unexpectedly committed');
  assert.match(trapped, /intentional high-address ownership and payload rollback/);
  rejections.push({name: 'high-address release/reallocate/write trap', message: trapped});
  assert.deepEqual(await snapshot('after-trap-rollback'), before);
  assert.deepEqual(await app.retained_window(highBytes - 64n, 64), {some: pattern(0x31, true)});
  pass('IC update trap restores high retained ownership, bytes, revision and both transient padding owners');

  await upgrade();
  const kept = await snapshot('retained-after-exact-artifact-KEEP');
  atLimit(kept);
  allocation(kept.retained, 3n * GiB, highBytes);
  kept.runtime.forEach(empty);
  assert.equal(kept.store_pages, before.store_pages);
  assert.ok(kept.runtime_pages < before.runtime_pages - 32_767n);
  assert.equal(kept.revision, 1n);
  assert.deepEqual(await app.retained_window(highBytes - 64n, 64), {some: pattern(0x31, true)});
  pass('same-artifact KEEP preserves the native high retained pointer/windows and releases registered 2 GiB transient padding');

  const padded = await app.allocate_padding();
  atLimit(padded);
  allocation(padded.runtime[0], GiB, GiB);
  allocation(padded.runtime[1], 2n * GiB, GiB);
  const moved = await app.release_to_runtime(0x62);
  snapshots.push({label: 'high-run-returned-to-Runtime', ...moved});
  atLimit(moved);
  empty(moved.retained);
  allocation(moved.runtime[2], 3n * GiB, highBytes);
  assert.equal(moved.revision, 2n);
  assert.equal(moved.store_pages + highBytes / page, kept.store_pages);
  assert.equal(await app.retained_window(0n, 1), null);
  const released = await app.release_runtime();
  snapshots.push({label: 'high-Runtime-run-released', ...released});
  atLimit(released);
  empty(released.runtime[2]);
  assert.equal(released.runtime_pages + highBytes / page, moved.runtime_pages);
  const reused = await app.allocate_runtime(0x73);
  snapshots.push({label: 'high-Runtime-run-reused', ...reused});
  atLimit(reused);
  allocation(reused.runtime[2], 3n * GiB, highBytes);
  assert.equal(reused.runtime_pages, moved.runtime_pages);
  assert.deepEqual(await app.capacity_rejections(), rejected);
  pass('high Nyxus deallocation transfers its exact run to Runtime; Runtime deallocate/reallocate reuses it without linear-memory growth');

  await upgrade();
  const final = await snapshot('after-Runtime-KEEP');
  atLimit(final);
  empty(final.retained);
  final.runtime.forEach(empty);
  assert.equal(final.store_pages, moved.store_pages);
  assert.equal(final.revision, 2n);
  assert.ok(final.runtime_pages < reused.runtime_pages - 49_150n);
  assert.equal(await app.bump(), 3n);
  assert.equal((await snapshot('fresh-write-after-KEEP')).revision, 3n);
  const last = await management('after-final-KEEP');
  assert.equal(last.memory_metrics.wasm_memory_size, limit);
  assert.equal(last.memory_metrics.stable_memory_size, 0n);
  pass('KEEP clears all registered high transient owners, preserves scalar progress and accepts fresh writes at unchanged memory high-water');
  report.status = 'PASS';
} catch (error) {
  report.status = 'FAIL';
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await writeFile(join(output, 'result.json'), stringify(report));
  if (session) await session.shutdown();
}
