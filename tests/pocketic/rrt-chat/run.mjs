import assert from 'node:assert/strict';
import {mkdir, open} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcHashes, untilTick} from '../session.mjs';

const {values} = parseArgs({options: {
  artifact: {type: 'string'}, 'pocket-ic': {type: 'string'}, result: {type: 'string'},
}});
for (const name of ['artifact', 'pocket-ic', 'result']) assert.ok(values[name], `Missing --${name}=...`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use the pinned local PocketIC server');
const stem = resolve(values.artifact);
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const owner = Principal.selfAuthenticating(Uint8Array.of(1));
const member = Principal.selfAuthenticating(Uint8Array.of(2));
const report = {status: 'FAIL', checks: {}};
let session;

// Chat uses a numbered canister DCID with even object numbers for users and odd
// object numbers for channels. The demo derives its two keys from its local IDs.
function objectAddress(canister, object) {
  const bytes = canister.toUint8Array();
  assert.equal(bytes.length, 10);
  assert.deepEqual(bytes.slice(8), Uint8Array.of(1, 1));
  const number = new DataView(bytes.buffer, bytes.byteOffset, 8).getBigUint64(0);
  const width = Math.ceil(number.toString(2).length / 8);
  return (((object << BigInt(width * 8)) | number) << 3n) | BigInt(width - 1);
}

function ok(reply) {
  assert.equal(reply.tag, 'ok', String(reply.value));
  return reply.value;
}

await mkdir(dirname(result), {recursive: true});
const resultFile = await open(result, 'wx');
try {
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  report.serverSha256 = sha256;
  assert.equal(sha256, pin, 'PocketIC differs from its repository pin');

  const {manifest, filesChecked, wasm, wire, constructor} = await loadGeneratedArtifact(stem);
  assert.equal(manifest.package, 'rrt-chat-canister');
  report.artifact = {wasmSha256: manifest.wasmSha256, filesChecked};

  // The constructor takes one Rust tuple. Principal fields hold raw bytes.
  const arg = constructor.encode([[owner.toUint8Array(), 64n, 1_000_000_000n, 10n, 1_900_000n, 40n]]);

  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  async function install() {
    const canisterId = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId, sender: owner, wasm, arg});
    return canisterId;
  }
  const call = (canisterId, sender, name, ...args) => callGenerated(pic, canisterId, sender, wire[name], args);
  function keep(canisterId) {
    return pic.upgradeCanister({canisterId, sender: owner, wasm,
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  }

  const source = await install();
  const target = await install();
  assert.equal(await call(source, owner, 'admin_configure', [target.toUint8Array()]), true);
  assert.equal(await call(target, owner, 'admin_configure', [source.toUint8Array()]), true);
  const user = objectAddress(source, 2n);
  const channel = objectAddress(target, 1n);
  const principal = member.toUint8Array();
  assert.equal(ok(await call(source, owner, 'admin_populate_users', [{id: user, principal}])), 1n);
  assert.equal(ok(await call(target, owner, 'admin_populate_channels', [{id: channel}])), 1n);
  assert.equal(ok(await call(target, owner, 'admin_populate_memberships', [{user, channel, principal}])), 1n);

  async function settle(id) {
    for (let round = 0; round < 32; round++) {
      await pic.advanceTime(600);
      await pic.tick(1);
      const status = await call(source, member, 'workflow_status', id);
      if (status.tag === 'Failed') assert.fail(status.value);
      assert.ok(['Pending', 'Done'].includes(status.tag), `Unexpected workflow status ${status.tag}`);
      if (status.tag === 'Done') {
        const rows = await Promise.all([source, target].map(id => call(id, owner, 'stats')));
        const drained = rows.every(({pending, transport, scheduler}) => pending === 0n
          && ['incoming', 'outgoing', 'activeCalls', 'completions'].every(name => transport[name] === 0n)
          && scheduler.ready === 0n && scheduler.immediateArmed === 0n);
        if (drained) return status.value.sequence;
      }
    }
    throw new Error('Chat workflow did not finish and drain within 32 rounds');
  }

  const body = new TextEncoder().encode('Hello from the shared scheduler');
  const message = {sender: user, target: channel, nonce: 1n, body};
  const history = () => call(target, member, 'history', channel, 0n, 10n);
  assert.equal((await call(source, owner, 'send', message)).tag, 'err');
  const pause = (id, flag) => call(id, owner, 'set_dispatch_paused', flag);
  assert.equal((await pause(target, true)).paused, true);
  const first = ok(await call(source, member, 'send', message));
  await untilTick(pic, 'request accepted by paused target', async () => {
    const {transport} = await call(target, owner, 'stats');
    return transport.incoming === 1n;
  });
  assert.deepEqual(await history(), []);
  assert.equal((await pause(source, true)).paused, true);
  assert.equal((await pause(target, false)).paused, false);
  const heldReply = await untilTick(pic, 'business reply retained by paused source', async () => {
    const status = await pause(source, true);
    const {transport, pending} = await call(source, owner, 'stats');
    return status.paused && status.pending_call_callbacks === 0n && status.pending_timer_callbacks === 0
      && transport.incoming === 1n && {transport, pending, status};
  });
  assert.equal(heldReply.pending, 1n);
  assert.equal(heldReply.transport.completions, 1n);
  const pending = await call(source, member, 'workflow_status', first);
  assert.equal(pending.tag, 'Pending');
  const populated = await history();
  const beforeKeep = await canisterStatus(pic, source, owner);
  assert.deepEqual(beforeKeep.status, {running: null});
  await assert.rejects(keep(source), /KEEP requires full business and transport drain/);
  assert.deepEqual(await canisterStatus(pic, source, owner), beforeKeep);
  assert.deepEqual(await call(source, member, 'workflow_status', first), pending);
  assert.deepEqual(await history(), populated);
  assert.deepEqual(await pause(source, true), heldReply.status);
  assert.deepEqual((await call(source, owner, 'stats')).transport, heldReply.transport);
  assert.equal((await pause(source, false)).paused, false);
  assert.equal(await settle(first), 1n);
  assert.ok((await call(source, owner, 'stats')).metrics.sentBatches > 0n);
  assert.deepEqual(await history(), populated);
  assert.equal(populated.length, 1);
  assert.equal(populated[0].sender, user);
  assert.deepEqual(populated[0].body, body);
  report.checks.workflow = {remoteDelivery: true, senderGuard: true, pausedReplyKeepRejected: true,
    retainedReplyConsumed: true};

  await keep(target);
  await keep(source);
  assert.deepEqual(await history(), populated);
  const retained = await call(source, member, 'workflow_status', first);
  assert.equal(retained.tag, 'Done');
  assert.equal(retained.value.sequence, 1n);
  const second = ok(await call(source, member, 'send', {...message, nonce: 2n}));
  assert.equal(await settle(second), 2n);
  assert.deepEqual((await history()).map(row => row.nonce), [1n, 2n]);
  report.checks.keep = {retainedHistory: true, retainedResult: true, freshDelivery: true};
  report.status = 'PASS';
  console.log('Chat delivered across two canisters and resumed after drained KEEP.');
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, resultFile, report);
}
