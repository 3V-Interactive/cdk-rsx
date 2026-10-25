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
for (const name of ['old-small', 'old-medium', 'new-small', 'new-medium']) {
  const dir = `${output}/${name}`, stem = 'value-slot-abi';
  const receipt = JSON.parse(await readFile(`${dir}/${stem}.build.json`, 'utf8'));
  assert.equal(receipt.candid_source, "root::candid() from the application's native rlib");
  assert.equal(receipt.cargo_fingerprint, 'content');
  assert.equal(receipt.qualification, undefined);
  const lines = (await readFile(`${dir}/${stem}.SHA256SUMS`, 'utf8')).trimEnd().split('\n');
  assert.equal(lines.length, 6);
  for (const line of lines) {
    const [digest, file] = line.split('  ');
    assert.equal(hash(await readFile(`${dir}/${file}`)), digest);
  }
  const bytes = await readFile(`${dir}/${stem}.wasm`);
  assert.equal(hash(bytes), build.artifacts.find(row => row.revision === name).wasm_sha256);
  artifacts[name] = {bytes, definitions: await import(pathToFileURL(`${dir}/bindings.mjs`)), sha256: hash(bytes)};
}
assert.equal(new Set(build.artifacts.slice(0, 4).map(row => row.did_sha256)).size, 1);
const request = IDL.Record({canister_id: IDL.Principal});
const statusType = IDL.Record({memory_size: IDL.Nat, module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});
const session = await createSession({binary, subnets: 1});
const {pic} = session, checks = [], rejections = [];
const started = performance.now();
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
  const actor = pic.createActor(artifact.definitions.idlFactory, id); actor.setPrincipal(owner);
  return {id, actor};
}
try {
  for (const kind of ['small', 'medium']) {
    const old = await install(artifacts[`old-${kind}`]);
    const fresh = await install(artifacts[`new-${kind}`]);
    const multiplier = kind === 'medium' ? 13n : 1n;
    await old.actor.set(7n); await fresh.actor.set(7n);
    const oldSnapshot = await old.actor.snapshot(), newSnapshot = await fresh.actor.snapshot();
    assert.equal(oldSnapshot[0], 7n * multiplier); assert.equal(newSnapshot[0], 7n * multiplier);
    if (kind === 'small') {
      assert.deepEqual(oldSnapshot.slice(1), [384n, true, 0n]);
      assert.deepEqual(newSnapshot.slice(1), [8n, true, 0n]);
    } else {
      assert.deepEqual(oldSnapshot.slice(1), [64n, false, 1n]);
      assert.ok(newSnapshot[1] > 64n && newSnapshot[1] <= 384n);
      assert.deepEqual(newSnapshot.slice(2), [true, 0n]);
    }
    const before = await status(old.id);
    await pic.stopCanister({sender: owner, canisterId: old.id});
    let rejection;
    try {
      await pic.upgradeCanister({sender: owner, canisterId: old.id, wasm: gzipSync(artifacts[`new-${kind}`].bytes),
        arg: IDL.encode([], []), upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
    } catch (error) { rejection = String(error); }
    assert.ok(rejection); assert.match(rejection, /SchemaMismatch/); rejections.push(rejection);
    await pic.startCanister({sender: owner, canisterId: old.id});
    assert.deepEqual(await old.actor.snapshot(), oldSnapshot);
    const after = await status(old.id);
    assert.deepEqual(after.module_hash, before.module_hash);
    assert.equal(after.memory_size, before.memory_size);
    await old.actor.set(19n);
    const afterWrite = await old.actor.snapshot();
    assert.equal(afterWrite[0], 19n * multiplier);
    assert.deepEqual(afterWrite.slice(1), oldSnapshot.slice(1));
    const row = {name: `ABI1_${kind}_rejects_ABI2_and_old_binary_remains_writable`, oldSnapshot, newSnapshot,
      oldMemoryBefore: before.memory_size, oldMemoryAfterFailedUpgrade: after.memory_size, afterWrite};
    checks.push(row); console.log(JSON.stringify(row, json));
  }
  const receipt = {scope: 'Two isolated physical ABI rejection cases; no migration, compatibility reader or throughput claim',
    passed: true, checks, rejections, buildSource: build.sources,
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, artifact]) => [name, {sha256: artifact.sha256, bytes: artifact.bytes.length}])),
    pocketIc: {binary, sha256: hash(await readFile(binary))},
    harness: {path: import.meta.filename, sha256: hash(await readFile(import.meta.filename))},
    sessionHelper: {path: `${tools}/rrt/bench/chat-rsx/bench/session.mjs`, sha256: hash(await readFile(`${tools}/rrt/bench/chat-rsx/bench/session.mjs`))},
    wall_millis: performance.now() - started};
  await writeFile(`${output}/abi-rejection-receipt.json`, JSON.stringify(receipt, json, 2) + '\n');
  console.log(JSON.stringify({passed: true, checks: checks.length, wall_millis: receipt.wall_millis}));
} finally { await session.shutdown(); }
