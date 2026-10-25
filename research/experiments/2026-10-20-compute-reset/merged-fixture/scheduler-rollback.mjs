import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';

const [artifactArg, toolsArg, reportArg] = process.argv.slice(2);
assert.ok(artifactArg && toolsArg && reportArg,
  'usage: node scheduler-rollback.mjs ARTIFACT_DIR TOOL_ROOT REPORT.json');
const artifact = resolve(artifactArg), tools = resolve(toolsArg), report = resolve(reportArg);
const load = path => import(pathToFileURL(join(tools, path)));
const {createWireActor, encodeWireInit} = await load('ver1/tools/wire-client.mjs');
const {createSession} = await load('rrt/bench/chat-rsx/bench/session.mjs');
const {Principal} = await load('rrt/bench/chat-rsx/node_modules/@icp-sdk/core/lib/esm/principal/index.js');
const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
const stem = 'rrt-takt-probe';
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';
const build = JSON.parse(await readFile(join(artifact, `${stem}.build.json`), 'utf8'));
assert.equal(build.cargo_fingerprint, 'content');
assert.equal(build.wire_source, "root::wire_interface() from the application's native rlib");
assert.ok(build.features.includes('manual-scheduler'), 'Build the probe with --features manual-scheduler');
const marker = await readFile(join(artifact, `${stem}.SHA256SUMS`), 'utf8');
for (const line of marker.trim().split('\n')) {
  const [expected, file] = line.split('  ');
  assert.equal(hash(await readFile(join(artifact, file))), expected, file);
}
const wasm = await readFile(join(artifact, `${stem}.wasm`));
const wire = await readFile(join(artifact, `${stem}.wire.json`));
const definitions = JSON.parse(wire);
const session = await createSession({
  binary: process.env.POCKET_IC_BIN || join(tools, 'ver1/tmp/pocketic16/pocket-ic'), subnets: 1,
});
const {pic} = session, checks = [];
const record = name => {checks.push(name); console.log(name);};
const until = async condition => {
  for (let turn = 0; turn < 200; turn++) {
    if (await condition()) return;
    await pic.tick();
  }
  assert.fail('bounded scheduler qualification did not settle');
};
try {
  const id = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
  const init = encodeWireInit(definitions, []);
  await pic.installCode({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: init});
  const actor = createWireActor({pic, canisterId: id, interface: definitions, sender: owner});
  // The fixture feature leaves its wait driver unregistered on fresh install,
  // then restores it at KEEP startup when saved wait executions exist.
  const at = (BigInt(await pic.getTime()) + 7_200_000n) * 1_000_000n;
  const later = at + 1_000_000_000n;
  assert.deepEqual(await actor.wait_until(at), {ok: 0n});
  assert.deepEqual(await actor.wait_until(later), {ok: 1n});
  const waiting = await actor.wait_state(0n);
  assert.deepEqual(waiting, [1, {some: at}, null]);
  await assert.rejects(() => actor.scheduler_step(at, true), /intentional scheduler queue pop rollback/);
  assert.deepEqual(await actor.wait_state(0n), waiting);
  assert.deepEqual(await actor.scheduler_counts(), [2, 0, 0, 0, 0]);
  assert.equal(await actor.scheduler_step(at, false), true);
  assert.deepEqual(await actor.wait_state(0n), [1, null, null]);
  record('due-wake pop and saved-node mutation roll back together');

  await assert.rejects(() => actor.scheduler_step(at, true), /intentional scheduler queue pop rollback/);
  assert.deepEqual(await actor.wait_state(0n), [1, null, null]);
  assert.deepEqual(await actor.wait_state(1n), [1, {some: later}, null]);
  // Consume the same transient ready queue before KEEP can reconstruct it.
  // Waiting -> Ready is one work item; evaluating Succeed is the next.
  assert.equal(await actor.scheduler_step(at, false), true);
  assert.deepEqual(await actor.wait_state(0n), [1, null, null]);
  assert.equal(await actor.scheduler_step(at, false), true);
  assert.deepEqual(await actor.wait_state(0n), [2, null, {some: at}]);
  assert.deepEqual(await actor.wait_state(1n), [1, {some: later}, null]);
  assert.deepEqual(await actor.scheduler_counts(), [1, 0, 0, 0, 0]);
  record('ready-queue trap permits a successful retry before KEEP reconstruction');

  // Recreate a fired continuation independently for the KEEP recovery check.
  assert.deepEqual(await actor.wait_until(at), {ok: 2n});
  assert.deepEqual(await actor.wait_state(2n), [1, {some: at}, null]);
  assert.equal(await actor.scheduler_step(at, false), true);
  assert.deepEqual(await actor.wait_state(2n), [1, null, null]);
  assert.deepEqual(await actor.scheduler_counts(), [2, 0, 0, 0, 0]);

  await pic.stopCanister({sender: owner, canisterId: id});
  await pic.upgradeCanister({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: init,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  await pic.startCanister({sender: owner, canisterId: id});
  await until(async () => (await actor.wait_state(2n))[0] === 2);
  assert.deepEqual(await actor.wait_state(0n), [2, null, {some: at}]);
  assert.deepEqual(await actor.wait_state(1n), [1, {some: later}, null]);
  assert.deepEqual(await actor.scheduler_counts(), [1, 0, 0, 0, 0]);
  assert.deepEqual(await actor.wait_state(2n), [2, null, {some: at}]);
  record('same-artifact KEEP restores a separate fired wait continuation and the original future deadline');

  await pic.advanceTime(Number(later / 1_000_000n) - await pic.getTime());
  await until(async () => (await actor.wait_state(1n))[0] === 2);
  assert.deepEqual(await actor.wait_state(1n), [2, null, {some: later}]);
  assert.deepEqual(await actor.scheduler_counts(), [0, 0, 0, 0, 0]);
  record('restored timer completes the remaining wait with no callback permits or logical calls');
  await writeFile(report, stringify({status: 'passed', checks, wasmSha256: hash(wasm),
    wireSha256: hash(wire), serverUrl: process.env.RRT_PIC_SERVER_URL, instancePath: pic.client.instancePath, source: resolve(process.argv[1]), sourceSha256: hash(await readFile(resolve(process.argv[1])))}));
} catch (error) {
  await writeFile(report, stringify({status: 'failed', checks, error: String(error), stack: error.stack,
    wasmSha256: hash(wasm), wireSha256: hash(wire)}));
  throw error;
} finally {
  await session.shutdown();
}
