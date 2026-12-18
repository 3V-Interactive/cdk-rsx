import assert from 'node:assert/strict';
import {mkdir, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {canisterStatus, createSession, pocketIcHashes, pocketIcSha256, untilTick} from '../session.mjs';

const {values} = parseArgs({options: Object.fromEntries(
  [...['v1', 'v2', 'pocket-ic', 'output'].map(name => [name, {type: 'string'}]),
    ['consumer', {type: 'boolean'}]],
)});
for (const name of ['v1', 'v2', 'pocket-ic', 'output']) assert.ok(values[name], `Missing --${name}`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC instance');
const output = resolve(values.output);
const binary = resolve(values['pocket-ic']);
let sha256;
if (values.consumer) {
  sha256 = await pocketIcSha256(binary);
} else {
  const hashes = await pocketIcHashes(binary);
  assert.equal(hashes.sha256, hashes.pin, 'PocketIC binary must match the benchmark pin');
  sha256 = hashes.sha256;
}

async function loadImage(stem) {
  const {manifestSha256, manifest, filesChecked, wasm, descriptor: iface, wire: client, constructor} =
    await loadGeneratedArtifact(stem);
  const sourceSnapshot = manifest.outputs.find(file => file.path.endsWith('.source-before.json'));
  assert.ok(sourceSnapshot, 'Canonical receipt must bind the source snapshot');
  return {wasm, iface, client, arg: constructor.encode([null]), identity: {
    commit: manifest.commit, wasm: manifest.wasmSha256, receipt: manifestSha256,
    sourceSnapshot: sourceSnapshot.sha256, sourceFiles: manifest.sources.length, filesChecked,
    buildSeconds: manifest.buildSeconds,
  }};
}

const [baseline, successor] = await Promise.all([loadImage(values.v1), loadImage(values.v2)]);
const controller = Principal.selfAuthenticating(Uint8Array.of(42));
const outside = Principal.anonymous();
const remoteInput = (1n << 64n) - 1n;
const callBytes = Uint8Array.of(188, 2, 0, 0, 0, 0, 0, 0);
await mkdir(output);
const session = await createSession({binary, subnets: 1, stateDirectory: '/tmp',
  libraryPath: values.consumer ? process.env.POCKET_IC_LIBRARY_PATH : null});
const {pic} = session;
const started = performance.now();
const checks = [];
const snapshots = {};
const pass = check => { checks.push(check); console.log(check); };
const until = (label, read) => untilTick(pic, label, read);
const writeResult = report => writeFile(join(output, 'result.json'), JSON.stringify(report,
  (_, value) => typeof value === 'bigint' ? value.toString() : value, 2) + '\n');

function actor(id, sender) {
  const calls = baseline.iface.methods.map(({name}) =>
    [name, (...args) => callGenerated(pic, id, sender, baseline.client[name], args)]);
  return Object.fromEntries(calls);
}

async function install() {
  const id = await pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, sender: controller, wasm: baseline.wasm, arg: baseline.arg});
  return id;
}
async function status(id, expectedModule) {
  const {status, moduleHash} = await canisterStatus(pic, id, controller);
  assert.deepEqual(status, {running: null});
  assert.equal(moduleHash, expectedModule);
}
async function ticks(count) {
  for (let round = 0; round < count; round++) await pic.tick();
}
async function keep(id) {
  // Give the install-code debit time to refill without advancing IC time.
  await ticks(16);
  await pic.upgradeCanister({canisterId: id, sender: controller, wasm: successor.wasm, arg: successor.arg,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}
async function workflow(app, id) {
  const value = (await app.workflow(id))?.some;
  assert.ok(value, `Missing workflow ${id}`);
  return value;
}
async function queued(app, id) {
  const value = await until('request reaches the dispatch queue', async () => {
    const current = await workflow(app, id);
    return current.phase === 'QueuedCall' ? current : undefined;
  });
  assert.equal(value.attempt, 0);
  assert.equal(value.uncertain, false);
  assert.deepEqual(Uint8Array.from(value.request), callBytes);
  return value;
}
async function completed(app, id) {
  return until('retained request completes', async () => {
    const value = await workflow(app, id);
    return value.status === 'Succeeded(700)' ? value : undefined;
  });
}

async function checkCapacity() {
  const id = await install();
  const app = actor(id, controller);
  // Exceed the shared limit of eight in sequence. No request should ever leave.
  for (let i = 0; i < 9; i++) {
    const failed = await workflow(app, await app.launch(remoteInput - 1n));
    assert.equal(failed.status, 'Failed(Capacity)');
    assert.equal((await app.state()).pending, 0);
  }
  const expired = await workflow(app, await app.launch(remoteInput - 4n));
  assert.equal(expired.status, 'Failed(Timeout)');
  assert.equal((await app.state()).pending, 0);
  for (const [label, offset, attempt, effects] of [
    ['preparedReply', 2n, 1, 0n], ['localRetry', 3n, 2, 1n],
  ]) {
    const execution = await app.launch(remoteInput - offset);
    if (attempt === 2) await pic.advanceTime(1000);
    const blocked = snapshots[label] = await until(label, async () => {
      const current = await workflow(app, execution);
      return current.phase === 'Blocked(StorageLimit)' ? current : undefined;
    });
    assert.equal(blocked.attempt, attempt);
    assert.equal(blocked.uncertain, true);
    assert.equal(await app.retry_blocked(execution), 'Err(UnsafeRetry)');
    const state = await app.state();
    assert.deepEqual([state.pending, state.logical, state.physical, state.native_calls, state.sentinel],
      [1, 0, 0, 0n, effects]);
    await assert.rejects(() => keep(id), /nonlocal or uncertain nodes/);
    await status(id, baseline.identity.wasm);
    assert.deepEqual(await workflow(app, execution), blocked);
    await app.confirm_receipt(execution);
    await until('consume a compact receipt through Decode', async () =>
      (await workflow(app, execution)).status === 'Succeeded(42)');
    assert.equal((await app.state()).sentinel, effects);
    assert.equal((await app.state()).pending, 0);
  }
  await keep(id);
  await status(id, successor.identity.wasm);
  assert.equal((await app.state()).sentinel, 1n);
  assert.equal((await app.state()).native_calls, 0n);
  pass('Oversized unsent requests release capacity. Confirmed receipts follow Decode once and allow KEEP.');
}

try {
  await checkCapacity();
  const target = await install();
  const other = await install();
  const app = actor(target, controller);
  const peer = actor(other, controller);
  const unauthorized = actor(target, outside);
  await app.pair_dispatch_peer(other.toUint8Array());
  await peer.pair_dispatch_peer(target.toUint8Array());
  assert.equal(await app.dispatch_paused(), false);
  await assert.rejects(() => unauthorized.set_dispatch_paused(true), /controller required/);
  assert.equal(await app.dispatch_paused(), false);

  // The peer stays unpaused and can deliberately hold the original reply.
  await peer.controls(true, false, false);
  const active = await app.launch(remoteInput);
  await until('original live physical call', async () =>
    (await app.state()).physical === 1 && (await peer.state()).native_calls === 1n);
  const live = snapshots.live = await workflow(app, active);
  assert.equal(live.phase, 'Calling');
  assert.equal(live.attempt, 1);
  const pause = snapshots.pause = await app.set_dispatch_paused(true);
  assert.equal(pause.paused, true);
  assert.ok(pause.pending_call_callbacks >= 1n);
  await assert.rejects(() => unauthorized.set_dispatch_paused(false), /controller required/);
  assert.equal(await app.dispatch_paused(), true);
  pass('Only the controller toggles the Running canister; the live callback stays tracked.');

  assert.deepEqual(Array.from(await app.probe_raw_dispatch()), [true, true]);
  await app.arm_dispatch_timer();
  const manualId = await app.launch(remoteInput);
  const manual = snapshots.manualQueue = await queued(app, manualId);
  await ticks(16);
  assert.deepEqual(await workflow(app, manualId), manual);
  assert.equal((await app.state()).timer_fires, 0n);
  assert.equal((await peer.state()).native_calls, 1n);
  await status(target, baseline.identity.wasm);
  await assert.rejects(() => keep(target), /requires drained callbacks and executor tasks/);
  assert.equal(await app.dispatch_paused(), true);
  assert.deepEqual(await workflow(app, active), live);
  assert.deepEqual(await workflow(app, manualId), manual);
  pass('Pause retains the queued request and suppresses raw sends and new timer callbacks; premature KEEP refuses.');

  await peer.controls(false, false, false);
  await until('original tracked physical call drains', async () => (await app.state()).physical === 0);
  const drained = snapshots.drained = await app.set_dispatch_paused(true);
  assert.equal(drained.pending_call_callbacks, 0n);
  assert.equal(drained.pending_timer_callbacks, 0);
  assert.equal((await app.state()).local_upgrade_error, null);
  assert.equal((await peer.state()).native_calls, 1n);
  assert.equal((await app.set_dispatch_paused(false)).paused, false);
  assert.equal((await completed(app, active)).id, active);
  assert.equal((await completed(app, manualId)).created, manual.created);
  await until('resumed timer fires', async () => (await app.state()).timer_fires === 1n);
  await ticks(16);
  assert.equal((await peer.state()).native_calls, 2n);
  assert.equal((await app.state()).timer_fires, 1n);
  pass('Existing callbacks can retire while paused, then explicit resume releases the saved request and timer once.');

  await peer.controls(true, false, false);
  const receivedId = await app.launch(remoteInput);
  await until('second original call reaches the peer', async () =>
    (await app.state()).physical === 1 && (await peer.state()).native_calls === 3n);
  assert.equal((await app.set_dispatch_paused(true)).paused, true);
  const upgradeId = await app.launch(remoteInput);
  const saved = snapshots.upgradeQueue = await queued(app, upgradeId);
  await peer.controls(false, false, false);
  const received = snapshots.upgradeReply = await until('known reply is saved while paused', async () => {
    const value = await workflow(app, receivedId);
    return value.phase === 'Received' && (await app.state()).physical === 0 ? value : undefined;
  });
  assert.equal(received.attempt, 1);
  assert.equal(received.uncertain, false);
  assert.equal((await app.state()).local_upgrade_error, null);
  await app.controls(false, false, true);
  await assert.rejects(() => keep(target), /intentional pending-local restore rollback/);
  await status(target, baseline.identity.wasm);
  assert.equal(await app.dispatch_paused(), true);
  assert.deepEqual(await workflow(app, upgradeId), saved);
  assert.deepEqual(await workflow(app, receivedId), received);
  assert.equal((await peer.state()).native_calls, 3n);
  pass('A failed restore leaves the old module Running with its pause, queued intent, and known reply intact.');

  await app.controls(false, false, false);
  await keep(target);
  await status(target, successor.identity.wasm);
  assert.equal(await app.revision(), 2);
  assert.equal(await app.dispatch_paused(), false);
  const restored = snapshots.restored = await completed(app, upgradeId);
  assert.equal(restored.id, saved.id);
  assert.equal(restored.created, saved.created);
  assert.equal(restored.version, saved.version);
  const consumed = snapshots.consumed = await completed(app, receivedId);
  assert.equal(consumed.id, received.id);
  assert.equal(consumed.created, received.created);
  await ticks(16);
  assert.equal((await peer.state()).native_calls, 4n);
  assert.equal((await app.state()).pending, 0);
  pass('Successful Running KEEP sends the queued request once and consumes the known reply without another send.');
  await writeResult({status: 'PASS', checks, snapshots, pocketIc: sha256,
    elapsedMs: Math.round(performance.now() - started), baseline: baseline.identity, successor: successor.identity});
} catch (error) {
  await writeResult({status: 'FAIL', checks, snapshots, error: String(error)});
  throw error;
} finally {
  await session.shutdown();
}
