import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from '../session.mjs';
import {verifyBuild} from '../verify-build.mjs';

const {values} = parseArgs({options: Object.fromEntries(
  ['v1', 'v2', 'pocket-ic', 'output'].map(name => [name, {type: 'string'}]),
)});
for (const name of ['v1', 'v2', 'pocket-ic', 'output']) assert.ok(values[name], `Missing --${name}`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private pinned PocketIC instance');
const output = resolve(values.output);
const binary = resolve(values['pocket-ic']);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const pin = JSON.parse(await readFile(new URL('../../../benches/ci/config.json', import.meta.url))).pocketIcSha256;
assert.equal(sha(await readFile(binary)), pin, 'PocketIC binary must match repository pin');

async function loadImage(stem) {
  const path = resolve(stem);
  const receipt = path + '.manifest.json';
  const {manifest, filesChecked} = await verifyBuild(receipt);
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  const wasm = await readFile(path + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256);
  const iface = JSON.parse(await readFile(path + '.wire.json'));
  const client = await import(pathToFileURL(path + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(path + '.wire.runtime.mjs'));
  const init = iface.constructor;
  const arg = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth}, iface.types).encode([null]);
  const sourceArchive = manifest.outputs.find(file => file.path.endsWith('.source-archive.json.gz'));
  assert.ok(sourceArchive, 'Canonical receipt must bind the source archive');
  return {wasm, iface, client, arg, identity: {
    commit: manifest.commit, wasm: manifest.wasmSha256, receipt: sha(await readFile(receipt)),
    sourceArchive: sourceArchive.sha256, sourceFiles: manifest.sources.length, filesChecked,
    buildSeconds: manifest.buildSeconds,
  }};
}

const [baseline, successor] = await Promise.all([loadImage(values.v1), loadImage(values.v2)]);
const controller = Principal.selfAuthenticating(Uint8Array.of(42));
const outside = Principal.anonymous();
const remoteInput = (1n << 64n) - 1n;
const callBytes = Uint8Array.of(188, 2, 0, 0, 0, 0, 0, 0);
const statusRequest = IDL.Record({canister_id: IDL.Principal});
const statusResponse = IDL.Record({status: IDL.Variant({running: IDL.Null, stopping: IDL.Null, stopped: IDL.Null}),
  module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});
await mkdir(output);
const session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
const {pic} = session;
const started = performance.now();
const checks = [];
const snapshots = {};
const pass = check => { checks.push(check); console.log(check); };
const writeResult = report => writeFile(join(output, 'result.json'), JSON.stringify(report,
  (_, value) => typeof value === 'bigint' ? value.toString() : value, 2) + '\n');

function actor(id, sender) {
  const calls = baseline.iface.methods.map(({name}) => {
    const spec = baseline.client[name];
    return [name, async (...args) => {
      const request = {canisterId: id, sender, method: spec.methodName, arg: spec.encodeRequest(args)};
      const reply = spec.mode === 'query' ? await pic.queryCall(request) : await pic.updateCall(request);
      return spec.decodeResponse(reply);
    }];
  });
  return Object.fromEntries(calls);
}

async function install() {
  const id = await pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, sender: controller, wasm: baseline.wasm, arg: baseline.arg});
  return id;
}
async function status(id, expectedModule) {
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), effectivePrincipal: {canisterId: id}, sender: controller,
    method: 'canister_status', payload: new Uint8Array(IDL.encode([statusRequest], [{canister_id: id}])),
  });
  const [{status, module_hash: [module]}] = IDL.decode([statusResponse], reply.body);
  assert.deepEqual(status, {running: null});
  assert.equal(Buffer.from(module).toString('hex'), expectedModule);
}
async function ticks(count) {
  for (let round = 0; round < count; round++) await pic.tick();
}
async function until(label, read) {
  for (let round = 0; round < 100; round++) {
    const value = await read();
    if (value) return value;
    await pic.tick();
  }
  throw new Error(`Did not settle: ${label}`);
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

try {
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
  await writeResult({status: 'PASS', checks, snapshots, pocketIc: pin,
    elapsedMs: Math.round(performance.now() - started), baseline: baseline.identity, successor: successor.identity});
} catch (error) {
  await writeResult({status: 'FAIL', checks, snapshots, error: String(error)});
  throw error;
} finally {
  await session.shutdown();
}
