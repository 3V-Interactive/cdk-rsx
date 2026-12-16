// Local, drained KEEP rehearsal for the generated Send workflow. All calls,
// including queries and fresh writes on V2, use the original V1 Wire client.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcSha256, untilTick} from '../session.mjs';

const options = Object.fromEntries(['artifact', 'candidate', 'pocket-ic', 'result'].map(k => [k, {type: 'string'}]));
const {values} = parseArgs({options});
for (const name in options) assert.ok(values[name], `Missing --${name}=...`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a local PocketIC server');
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const owner = Principal.selfAuthenticating(Uint8Array.of(1));
const member = Principal.selfAuthenticating(Uint8Array.of(2));
const hex = bytes => Buffer.from(bytes).toString('hex');
const report = {status: 'FAIL', observations: []};
let session;

// Numbered canisters with even Chat user object IDs, as in the packaged runner.
function user(canister, object) {
  const bytes = canister.toUint8Array();
  assert.deepEqual(bytes.slice(8), Uint8Array.of(1, 1));
  const number = new DataView(bytes.buffer, bytes.byteOffset, 8).getBigUint64(0);
  const width = Math.ceil(number.toString(2).length / 8);
  return (((object << BigInt(width * 8)) | number) << 3n) | BigInt(width - 1);
}

function ok(reply) {
  assert.equal(reply.tag, 'ok', String(reply.value));
  return reply.value;
}

function identity({manifest, manifestSha256, filesChecked, hashes}) {
  assert.equal(manifest.package, 'rrt-chat-canister');
  return {commit: manifest.commit, compiler: manifest.compiler, target: manifest.canonicalBuild.target,
    features: manifest.features, manifestSha256, filesChecked, hashes,
    sourceSha256: manifest.outputs.find(file => file.path.endsWith('.source-before.json')).sha256};
}

await mkdir(dirname(result), {recursive: true});
const file = await open(result, 'wx');
try {
  report.serverSha256 = await pocketIcSha256(binary);
  report.runnerSha256 = createHash('sha256').update(await readFile(import.meta.filename)).digest('hex');
  const v1 = await loadGeneratedArtifact(values.artifact, {requireCompletion: true});
  const v2 = await loadGeneratedArtifact(values.candidate, {requireCompletion: true});
  report.baseline = identity(v1);
  report.candidate = identity(v2);
  assert.deepEqual(v1.manifest.features, ['delivery-pilot']);
  assert.deepEqual(v2.manifest.features, ['delivery-pilot', 'delivery-pilot-v2']);
  assert.equal(report.candidate.sourceSha256, report.baseline.sourceSha256);
  assert.equal(v2.manifest.compiler, v1.manifest.compiler);
  assert.equal(v2.hashes['.wire.json'], v1.hashes['.wire.json']);
  assert.notEqual(v2.manifest.wasmSha256, v1.manifest.wasmSha256);

  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  const arg = v1.constructor.encode([[owner.toUint8Array(), 64n, 1_000_000_000n, 10n, 1_900_000n, 40n]]);
  async function install() {
    const canisterId = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId, sender: owner, wasm: v1.wasm, arg});
    return canisterId;
  }
  const source = await install(), peer = await install();
  const call = (id, caller, name, ...args) => callGenerated(pic, id, caller, v1.wire[name], args);
  const admin = (id, name, ...args) => call(id, owner, name, ...args);
  const keep = canisterId => pic.upgradeCanister({canisterId, sender: owner, wasm: v2.wasm,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  async function pause(id, flag) {
    const status = await admin(id, 'set_dispatch_paused', flag);
    assert.equal(status.paused, flag);
    if (flag) await untilTick(pic, 'retire SDK callbacks', async () => {
      const current = await admin(id, 'set_dispatch_paused', true);
      return current.pending_call_callbacks === 0n && current.pending_timer_callbacks === 0;
    });
  }

  const sender = user(source, 2n), other = user(source, 4n), target = user(peer, 2n);
  for (const [id, partner, users] of [[source, peer, [sender, other]], [peer, source, [target]]]) {
    assert.equal(await admin(id, 'admin_configure', [partner.toUint8Array()]), true);
    assert.equal(ok(await admin(id, 'admin_populate_users',
      users.map(id => ({id, principal: member.toUint8Array()})))), BigInt(users.length));
    assert.deepEqual(await admin(id, 'pilot_state'), [1, false, 0, 0]);
    assert.deepEqual(await canisterStatus(pic, id, owner),
      {status: {running: null}, moduleHash: v1.manifest.wasmSha256});
  }
  const message = {sender, target, nonce: 1n, body: Uint8Array.of(0, 1, 127, 255)};
  const send = async input => ok(await call(source, member, 'send', input));
  const history = (id = peer, key = target, since = 0n, limit = 10n) =>
    call(id, member, 'history', key, since, limit);
  const receipt = async (key = sender) => (await admin(peer, 'pilot_receipt', target, key, message.nonce))?.some ?? null;
  const status = id => call(source, member, 'workflow_status', id);
  function succeeded(state, sequence) {
    assert.equal(state.tag, 'Done');
    assert.deepEqual({...state.value}, {target, sequence});
  }
  const execution = async id => (await admin(source, 'pilot_execution', id)).some;
  const stats = id => admin(id, 'stats');
  async function drained(pending) {
    for (const [id, expected] of [[source, pending], [peer, 0n]]) {
      const s = await stats(id);
      if (s.pending !== expected || s.scheduler.ready || s.scheduler.immediateArmed ||
        s.scheduler.permits || s.scheduler.callbackUnits || s.transport.activeCalls ||
        s.transport.incoming || s.transport.outgoing || s.transport.completions) return false;
    }
    return true;
  }
  async function done(id, sequence, pending = 0n) {
    await untilTick(pic, `execution ${id} completes and transport drains`, async () => {
      const state = await status(id);
      if (state.tag === 'Pending') return false;
      succeeded(state, sequence);
      return drained(pending);
    });
  }

  await pause(peer, true);
  const first = await send(message);
  await untilTick(pic, 'peer accepts request and sender receives ACK', async () =>
    (await stats(peer)).transport.incoming === 1n && (await stats(source)).transport.outgoing === 0n);
  await pause(source, true);
  const original = await execution(first);
  const live = original.request.some;
  assert.equal(original.id, first);
  assert.deepEqual({...original.input}, message);
  assert.equal(original.signature.length, 32);
  assert.equal(live.key[1], first);
  assert.equal(live.key[4], original.version);
  assert.equal(live.step, 2); // /States/DeliverRemote
  assert.equal(live.phase, 'Calling');
  assert.equal(live.attempt, 1);
  assert.equal(live.uncertain, false);
  assert.ok(live.address && live.wake && live.args.length);
  assert.equal(live.wake.some - original.timestamp, 60_000_000_000n);
  assert.equal(live.route, 'chat.deliver');
  assert.deepEqual(live.destination, peer.toUint8Array());
  assert.deepEqual(live.caller, member.toUint8Array());
  report.operation = {source: source.toText(), peer: peer.toText(), workflow: 'fkinchat.send',
    version: original.version, signatureHex: hex(original.signature), state: '/States/DeliverRemote',
    binding: 'ops.remote', contract: 'chat.deliver.v1', step: live.step, key: live.key.map(String),
    sender: String(sender), target: String(target), nonce: String(message.nonce), bodyHex: hex(message.body),
    caller: member.toText(), address: [Principal.fromUint8Array(live.address.some[0]).toText(), String(live.address.some[1])],
    route: live.route, readerVersion: live.reader_version, timestamp: String(original.timestamp),
    deadline: String(live.wake.some), requestHex: hex(live.args)};

  // Each observation uses fresh reads. A terminal execution no longer owns
  // a task. Keep the last observed attempt count separate from its live bytes.
  const observedSequences = new Set();
  async function observe(step, extra = {}) {
    const saved = await execution(first), result = await status(first);
    const task = saved.request?.some;
    assert.deepEqual({...saved, request: null}, {...original, request: null});
    if (task) {
      assert.equal(result.tag, 'Pending');
      assert.ok(['Calling', 'Blocked(Unknown)'].includes(task.phase));
      assert.deepEqual({...task, address: null, wake: null, phase: null, uncertain: null},
        {...live, address: null, wake: null, phase: null, uncertain: null});
    } else {
      succeeded(result, 1n);
    }
    const [revision, paused, logical, physical] = await admin(source, 'pilot_state');
    const s = await stats(source), p = await stats(peer);
    const sequence = await receipt();
    if (sequence !== null) {
      const [row] = await history(peer, target, sequence - 1n, 1n);
      assert.partialDeepStrictEqual(row, {...message, sequence});
      observedSequences.add(sequence);
    }
    const phase = task ? (task.phase === 'Calling' ? 'calling' : 'blocked') : 'done';
    const row = {step, revision, paused, phase,
      attempts: task?.attempt ?? live.attempt, awaiting: Boolean(task?.address), uncertain: task?.uncertain ?? false,
      requestHex: task ? hex(task.args) : null, effects: observedSequences.size,
      receipt: sequence === null ? null : Number(sequence), pending: Number(s.pending), logical, physical,
      outgoing: Number(s.transport.outgoing), incoming: Number(s.transport.incoming), active: Number(s.transport.activeCalls),
      completions: Number(s.transport.completions), permits: Number(s.scheduler.permits),
      sentRequests: Number(s.metrics.sentRequests), processedRequests: Number(p.metrics.processedRequests),
      peerIncoming: Number(p.transport.incoming), receiverMessages: Number(p.directMessages),
      copies: Number(s.directCopies), retained: Number(p.retainedMessages), evictions: Number(p.evicted), ...extra};
    report.observations.push(row);
    return row;
  }

  assert.deepEqual(await history(), []);
  assert.equal((await stats(source)).metrics.acknowledgements, 1n);
  const ack = await observe('ack');
  assert.equal(ack.effects, 0);
  assert.equal(ack.logical, 1);
  assert.equal(ack.copies, 0);
  await pause(peer, false);
  await untilTick(pic, 'committed delivery and queued business reply', async () =>
    (await stats(source)).transport.incoming === 1n && (await stats(peer)).transport.outgoing === 0n);
  assert.deepEqual(await execution(first), original);
  const [delivered] = await history();
  assert.equal(delivered.timestamp, original.timestamp);
  assert.equal((await observe('applied')).effects, 1);

  await pause(source, false);
  await untilTick(pic, 'malformed business reply blocks the live operation', async () =>
    (await execution(first)).request?.some.phase === 'Blocked(Unknown)' && await drained(1n));
  const blocked = await execution(first);
  const malformed = await observe('malformed');
  assert.equal(malformed.uncertain, true);
  assert.equal(malformed.awaiting, false);
  assert.equal(malformed.logical, 0);
  assert.equal(malformed.physical, 0);
  assert.equal(malformed.copies, 0);
  await assert.rejects(call(source, member, 'pilot_reconcile', first, delivered), /controller required/);
  const retry = await admin(source, 'pilot_retry', first);
  assert.deepEqual(retry, {err: 'UnsafeRetry'});
  await pic.tick(8);
  assert.deepEqual(await execution(first), blocked);
  assert.deepEqual(await history(), [delivered]);
  const denied = await observe('retryDenied', {error: retry.err});
  assert.equal(denied.sentRequests, 1);
  assert.equal(denied.processedRequests, 1);

  await pause(source, true);
  const before = await canisterStatus(pic, source, owner);
  await assert.rejects(keep(source), /KEEP requires full business and transport drain/);
  assert.deepEqual(await canisterStatus(pic, source, owner), before);
  assert.deepEqual(await execution(first), blocked);
  assert.deepEqual(await history(), [delivered]);
  assert.deepEqual(await admin(source, 'pilot_state'), [1, true, 0, 0]);
  await observe('keepDenied');
  await pause(source, false);

  // A distinct sender can use the same nonce while the first operation waits.
  const normalMessage = {...message, sender: other, body: Uint8Array.of(42)};
  const second = await send(normalMessage);
  assert.notEqual(second, first);
  await done(second, 2n, 1n);
  const rows = await history();
  assert.equal(rows.length, 2);
  assert.deepEqual(rows[0], delivered);
  assert.partialDeepStrictEqual(rows[1], {...normalMessage, sequence: 2n});
  assert.equal(await receipt(other), 2n);
  assert.deepEqual(await admin(source, 'pilot_reconcile', first, rows[1]), {err: 'Mismatched receipt'});
  assert.deepEqual(await execution(first), blocked);
  const interleaved = await observe('interleaved', {execution: String(second), sender: String(other),
    nonce: String(rows[1].nonce), sequence: Number(rows[1].sequence)});
  assert.equal(interleaved.processedRequests, 2);
  assert.equal(interleaved.copies, 1);

  assert.deepEqual(await admin(source, 'pilot_reconcile', first, delivered), {ok: null});
  await done(first, 1n);
  const settled = await observe('reconciled');
  assert.equal(settled.sentRequests, 2);
  assert.equal(settled.processedRequests, 2);
  assert.equal(settled.copies, 2);
  assert.equal(settled.effects, 1);
  assert.deepEqual(await history(), rows);
  const copies = await history(source, sender);
  assert.equal(copies.length, 1);
  assert.deepEqual(copies[0].body, message.body);
  const finished = await execution(first), normal = await execution(second);
  assert.deepEqual(normal.signature, original.signature);
  for (const id of [source, peer]) {
    await pause(id, true);
    await keep(id);
    assert.deepEqual(await admin(id, 'pilot_state'), [2, false, 0, 0]);
    const upgraded = await canisterStatus(pic, id, owner);
    assert.deepEqual(upgraded.status, {running: null});
    assert.equal(upgraded.moduleHash, v2.manifest.wasmSha256);
  }
  assert.deepEqual(await execution(first), finished);
  assert.deepEqual(await execution(second), normal);
  assert.deepEqual(await history(), rows);
  assert.deepEqual(await history(source, sender), copies);
  assert.equal(await receipt(other), 2n);
  await done(second, 2n);
  const kept = await observe('kept');
  assert.deepEqual(kept, {...settled, step: 'kept', revision: 2});
  await done(await send({...message, nonce: 2n}), 3n);
  assert.equal((await observe('fresh')).receiverMessages, 3);

  // Fill the real 300-message direct window using ordinary new workflows.
  // Reusing the business key creates a separate execution, never a Takt retry.
  let last;
  for (let nonce = 3n; nonce <= 299n; nonce++) last = await send({...message, nonce});
  await done(last, 300n);
  const full = await observe('retained');
  assert.equal(full.retained, 300);
  assert.equal(full.evictions, 0);
  assert.equal(full.receipt, 1);
  const duplicate = await send(message);
  assert.notEqual(duplicate, first);
  await done(duplicate, 1n);
  assert.equal((await observe('duplicate', {execution: String(duplicate)})).receiverMessages, 300);
  assert.deepEqual((await history())[0], delivered);
  await done(await send({...message, nonce: 300n}), 301n);
  const evicted = await observe('evicted');
  assert.equal(evicted.retained, 300);
  assert.equal(evicted.evictions, 1);
  assert.equal(evicted.receipt, null);
  assert.equal(await receipt(other), 2n);
  assert.deepEqual((await history())[0], rows[1]);
  const redelivery = await send(message);
  assert.notEqual(redelivery, first);
  assert.notEqual(redelivery, duplicate);
  await done(redelivery, 302n);
  const final = await observe('redelivered', {execution: String(redelivery)});
  assert.equal(final.receipt, 302);
  assert.equal(final.effects, 2);
  assert.equal(final.retained, 300);
  assert.equal(final.evictions, 2);
  assert.equal(await receipt(other), null);
  report.status = 'PASS';
  console.log('Chat refused blind retry, reconciled, reopened both shards and exercised direct receipt eviction.');
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, file, report);
}
