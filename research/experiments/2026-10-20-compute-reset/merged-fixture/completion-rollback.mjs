import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';

const [artifactArg, toolsArg, reportArg] = process.argv.slice(2);
assert.ok(artifactArg && toolsArg && reportArg,
  'usage: node completion-rollback.mjs ARTIFACT_DIR TOOL_ROOT REPORT.json');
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
assert.ok(build.features.includes('completion-rollback'));
for (const line of (await readFile(join(artifact, `${stem}.SHA256SUMS`), 'utf8')).trim().split('\n')) {
  const [expected, file] = line.split('  ');
  assert.equal(hash(await readFile(join(artifact, file))), expected, file);
}
const wasm = await readFile(join(artifact, `${stem}.wasm`));
const wire = await readFile(join(artifact, `${stem}.wire.json`));
const definitions = JSON.parse(wire);
const binary = process.env.POCKET_IC_BIN || join(tools, 'ver1/tmp/pocketic16/pocket-ic');
const session = await createSession({binary, subnets: 1});
const {pic} = session, checks = [], rejections = [], snapshots = {};
const record = name => {checks.push(name); console.log(name);};
const until = async condition => {
  for (let turn = 0; turn < 200; turn++) {
    if (await condition()) return;
    await pic.tick();
  }
  assert.fail('bounded completion qualification did not settle');
};
const init = encodeWireInit(definitions, []);
async function install() {
  const id = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
  await pic.installCode({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: init});
  const actor = createWireActor({pic, canisterId: id, interface: definitions, sender: owner});
  assert.equal(await actor.completion_launch(), 0n);
  const initial = await actor.completion_state(0n, 0n);
  assert.equal(initial.phase, 1);
  assert.equal(initial.attempt, 1);
  assert.equal(initial.key.length, 5);
  assert.equal(initial.physical, 0); // Reactor identity survives separately from native handler slots.
  assert.equal(initial.logical, 1);
  assert.equal(initial.pending, 1);
  assert.equal(initial.uncertain, false);
  assert.ok(initial.wake?.some);
  assert.deepEqual(initial.deadline, initial.wake);
  assert.equal(initial.address.some[1], 0n);
  assert.ok(initial.request?.some.length);
  return {id, actor, initial};
}
const state = actor => actor.completion_state(0n, 0n);
async function replyStored(actor, advanceMillis = 0) {
  await actor.completion_release();
  if (advanceMillis) await pic.advanceTime(advanceMillis);
  await until(async () => (await state(actor)).mailbox !== null);
}
async function settled(actor) {
  await until(async () => {
    await actor.completion_step();
    return (await state(actor)).status === 2;
  });
  const saved = await state(actor);
  assert.equal(saved.value.some, 202n);
  assert.equal(saved.pending, 0);
  assert.equal(saved.logical, 0);
  assert.equal(saved.physical, 0);
  assert.equal(saved.address, null);
  assert.equal(saved.mailbox, null);
  assert.equal(saved.completions, 0n);
  assert.equal(saved.mapped, 1);
  assert.equal(await actor.completion_capture(0n, false, false), false);
  await pic.advanceTime(65_000);
  for (let turn = 0; turn < 8; turn++) await pic.tick();
  assert.deepEqual(await state(actor), saved);
  return saved;
}
try {
  const first = await install();
  await replyStored(first.actor);
  const stored = snapshots.calling = await state(first.actor);
  assert.equal(stored.phase, 1);
  assert.equal(stored.route_replies, 1);
  assert.equal(stored.sent_requests, 1n);
  assert.equal(stored.mapped, 0);
  assert.equal(stored.completions, 1n);
  assert.deepEqual(stored.wake, first.initial.wake);
  assert.equal(await first.actor.completion_capture(0n, true, false), false);
  assert.deepEqual(await state(first.actor), stored);
  record('invalid target preserves the completed mailbox and exact Calling visit without mapping');

  await assert.rejects(() => first.actor.completion_capture(0n, false, true), error => {
    rejections.push(String(error));
    return /intentional completion mapper rollback/.test(String(error));
  });
  assert.deepEqual(await state(first.actor), stored);
  record('mapper sees the original mailbox; IC trap restores mailbox, Calling, absolute deadline, identity, request and accounting');
  assert.equal(await first.actor.completion_capture(0n, false, false), true);
  const captured = snapshots.captured = await state(first.actor);
  assert.equal(captured.phase, 2);
  assert.equal(captured.logical, 0);
  assert.equal(captured.wake, null);
  assert.equal(captured.mailbox, null);
  assert.equal(captured.address, null);
  assert.equal(captured.mapped, 1);
  assert.deepEqual(captured.key, stored.key);
  assert.deepEqual(captured.request, stored.request);
  snapshots.settled = await settled(first.actor);
  record('the original completed mailbox replays successfully once, consumes once and drains without another request');

  const late = await install();
  await pic.advanceTime(2_000);
  assert.equal(await late.actor.completion_step(), true); // Due timeout blocks its unresolved address directly.
  assert.equal(await late.actor.completion_step(), false);
  const blocked = snapshots.blocked = await state(late.actor);
  assert.equal(blocked.phase, 3);
  assert.equal(blocked.uncertain, true);
  assert.equal(blocked.logical, 0);
  for (const name of ['address', 'key', 'attempt', 'request']) assert.deepEqual(blocked[name], late.initial[name]);
  assert.equal(await late.actor.completion_retry(0n), 'Err(Pending)');
  assert.equal(await late.actor.completion_step(), false);
  assert.deepEqual(await state(late.actor), blocked);
  record('logical timeout keeps the original physical Reactor address and uncertainty; retry cannot replace unresolved work');

  await pic.stopCanister({sender: owner, canisterId: late.id});
  await pic.upgradeCanister({sender: owner, canisterId: late.id, wasm: gzipSync(wasm), arg: init,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  await pic.startCanister({sender: owner, canisterId: late.id});
  const restored = snapshots.restored = await state(late.actor);
  for (const name of ['status', 'phase', 'uncertain', 'address', 'key', 'attempt', 'request', 'wake', 'pending', 'logical', 'physical']) {
    assert.deepEqual(restored[name], blocked[name], name);
  }
  assert.equal(await late.actor.completion_retry(0n), 'Err(Pending)');
  assert.equal(await late.actor.completion_step(), false);
  await replyStored(late.actor, 65_000); // Original delayed inbox retry, preserved by KEEP.
  const lateStored = snapshots.lateMailbox = await state(late.actor);
  assert.equal(lateStored.phase, 3);
  assert.equal(lateStored.uncertain, true);
  assert.equal(lateStored.attempt, 1);
  assert.deepEqual(lateStored.address, blocked.address);
  assert.equal(await late.actor.completion_capture(0n, false, false), true);
  snapshots.lateSettled = await settled(late.actor);
  assert.equal(snapshots.lateSettled.route_replies, 1);
  assert.equal(snapshots.lateSettled.sent_requests, 0n); // Restored transport uses saved request, no new admission.
  record('same-artifact KEEP retains the unresolved identity; its late positive reply settles exactly once with no replacement');

  await writeFile(report, stringify({status: 'passed', scope: 'Actual wasm64 IC completion rollback and lifecycle; no performance claim',
    checks, rejections, snapshots, wasmSha256: hash(wasm), wireSha256: hash(wire),
    buildSha256: hash(await readFile(join(artifact, `${stem}.build.json`))),
    serverSha256: hash(await readFile(binary)), serverUrl: process.env.RRT_PIC_SERVER_URL || null,
    source: resolve(process.argv[1]), sourceSha256: hash(await readFile(resolve(process.argv[1])))}));
} catch (error) {
  await writeFile(report, stringify({status: 'failed', checks, snapshots, rejections, error: String(error), stack: error.stack,
    wasmSha256: hash(wasm), wireSha256: hash(wire)}));
  throw error;
} finally {
  await session.shutdown();
}
