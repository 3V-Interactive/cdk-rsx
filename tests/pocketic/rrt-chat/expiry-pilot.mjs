// Fresh local shards. Evict the receipt while an acknowledged retry is still
// queued, so a duplicate lookup alone cannot protect the original delivery.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcSha256, untilTick} from '../session.mjs';

const options = Object.fromEntries(['artifact', 'pocket-ic', 'result'].map(k => [k, {type: 'string'}]));
const {values} = parseArgs({options});
for (const name in options) assert.ok(values[name], `Missing --${name}=...`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a local PocketIC server');
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const owner = Principal.selfAuthenticating(Uint8Array.of(1));
const member = Principal.selfAuthenticating(Uint8Array.of(2));
const ttl = 60_000_000_000n;
const hex = bytes => Buffer.from(bytes).toString('hex');
const report = {status: 'FAIL', observations: []};
let session;

// Numbered canister DCID with even object number 2 for a user on each shard.
function user(canister) {
  const bytes = canister.toUint8Array();
  assert.deepEqual(bytes.slice(8), Uint8Array.of(1, 1));
  const number = new DataView(bytes.buffer, bytes.byteOffset, 8).getBigUint64(0);
  const width = Math.ceil(number.toString(2).length / 8);
  return (((2n << BigInt(width * 8)) | number) << 3n) | BigInt(width - 1);
}

function ok(reply) {
  assert.equal(reply.tag, 'ok', String(reply.value));
  return reply.value;
}

await mkdir(dirname(result), {recursive: true});
const file = await open(result, 'wx');
try {
  report.serverSha256 = await pocketIcSha256(binary);
  report.runnerSha256 = createHash('sha256').update(await readFile(import.meta.filename)).digest('hex');
  const {manifest, manifestSha256, filesChecked, hashes, constructor, wire, wasm} =
    await loadGeneratedArtifact(values.artifact, {requireCompletion: true});
  assert.equal(manifest.package, 'rrt-chat-canister');
  assert.deepEqual(manifest.features, ['delivery-pilot', 'expiry-pilot']);
  report.artifact = {commit: manifest.commit, compiler: manifest.compiler, target: manifest.canonicalBuild.target,
    features: manifest.features, manifestSha256, filesChecked, hashes,
    sourceSha256: manifest.outputs.find(file => file.path.endsWith('.source-before.json')).sha256};

  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  const now = async () => BigInt(Math.floor(await pic.getTime())) * 1_000_000n;
  const arg = constructor.encode([[owner.toUint8Array(), 64n, 1_000_000_000n, 10n, 1_900_000n, 40n]]);
  async function install() {
    const canisterId = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId, sender: owner, wasm, arg});
    assert.deepEqual(await canisterStatus(pic, canisterId, owner),
      {status: {running: null}, moduleHash: manifest.wasmSha256});
    return canisterId;
  }
  const source = await install(), peer = await install();
  const call = (id, caller, name, ...args) => callGenerated(pic, id, caller, wire[name], args);
  const admin = (id, name, ...args) => call(id, owner, name, ...args);
  const stats = id => admin(id, 'stats');
  const sender = user(source), target = user(peer);
  for (const [id, partner, key] of [[source, peer, sender], [peer, source, target]]) {
    assert.equal(await admin(id, 'admin_configure', [partner.toUint8Array()]), true);
    assert.equal(ok(await admin(id, 'admin_populate_users', [{id: key, principal: member.toUint8Array()}])), 1n);
    assert.deepEqual(await admin(id, 'pilot_state'), [1, false, 0, 0]);
  }

  const send = async (input, id = source) => ok(await call(id, member, 'send', input));
  const status = (execution, id = source) => call(id, member, 'workflow_status', execution);
  const receipt = async input =>
    (await admin(peer, 'pilot_receipt', target, input.sender, input.nonce))?.some ?? null;
  const history = since => call(peer, member, 'history', target, since, 1n);
  const message = {sender, target, nonce: 1n, body: Uint8Array.of(0, 1, 127, 255), expires_at: await now() + ttl};
  const first = await send(message);
  const execution = async () => (await admin(source, 'pilot_execution', first)).some;
  const retry = () => admin(source, 'pilot_retry', first);
  async function drained(sourcePending = 1n) {
    for (const [id, pending] of [[source, sourcePending], [peer, 0n]]) {
      const s = await stats(id);
      if (s.pending !== pending || s.scheduler.ready || s.scheduler.immediateArmed ||
        s.scheduler.permits || s.scheduler.callbackUnits || s.transport.activeCalls ||
        s.transport.incoming || s.transport.outgoing || s.transport.completions) return false;
    }
    return true;
  }
  async function blocked(attempt) {
    return untilTick(pic, `attempt ${attempt} blocks on an unknown result`, async () => {
      const saved = await execution(), task = saved.request?.some;
      return task?.attempt === attempt && task.phase === 'Blocked(Unknown)' &&
        task.uncertain && !task.address && await drained() && saved;
    });
  }
  async function settled(id) {
    return untilTick(pic, `execution ${id} settles`, async () => {
      const s = await status(id);
      return s.tag !== 'Pending' && await drained() && s;
    });
  }
  function succeeded(state, sequence) {
    assert.equal(state.tag, 'Done', state.tag === 'Failed' ? state.value : undefined);
    assert.deepEqual({...state.value}, {target, sequence});
  }

  const original = await blocked(1), live = original.request.some;
  assert.deepEqual({...original.input}, message);
  assert.equal(original.timestamp, message.expires_at - ttl);
  assert.equal(live.expires.some, message.expires_at);
  assert.equal(live.key[1], first);
  assert.equal(live.route, 'chat.deliver.expiring');
  assert.ok(live.args.length);
  const [delivered] = await history(0n);
  assert.partialDeepStrictEqual(delivered, {sender, target, nonce: message.nonce, body: message.body,
    timestamp: original.timestamp, sequence: 1n});
  report.operation = {source: source.toText(), peer: peer.toText(), sender: String(sender), target: String(target),
    nonce: String(message.nonce), key: live.key.map(String), signatureHex: hex(original.signature),
    timestamp: String(original.timestamp), expiresAt: String(message.expires_at), requestHex: hex(live.args)};

  async function observe(step, extra = {}) {
    const saved = await execution(), task = saved.request.some;
    assert.equal((await status(first)).tag, 'Pending');
    assert.deepEqual({...saved, request: null}, {...original, request: null});
    assert.deepEqual({...task, address: null, wake: null, phase: null, attempt: null},
      {...live, address: null, wake: null, phase: null, attempt: null});
    const s = await stats(source), p = await stats(peer);
    const sequence = await receipt(message);
    const row = {step, phase: task.phase, attempts: task.attempt, uncertain: task.uncertain,
      awaiting: Boolean(task.address), requestHex: hex(task.args), expiresAt: String(task.expires.some),
      receipt: sequence === null ? null : Number(sequence), receiverMessages: Number(p.directMessages),
      retained: Number(p.retainedMessages), evictions: Number(p.evicted), peerIncoming: Number(p.transport.incoming),
      copies: Number(s.directCopies), sentRequests: Number(s.metrics.sentRequests),
      processedRequests: Number(p.metrics.processedRequests), ...extra};
    report.observations.push(row);
    return row;
  }
  const applied = await observe('malformed');
  assert.equal(applied.receipt, 1);
  assert.equal(applied.receiverMessages, 1);
  assert.equal(applied.copies, 0);

  // The expiry belongs to the transaction. Changing it while reusing the
  // sender and nonce must not extend the lifetime of the existing receipt.
  await pic.advanceTime(2_000);
  await pic.tick();
  const changed = await settled(await send({...message, expires_at: await now() + ttl}));
  assert.equal(changed.tag, 'Failed');
  assert.match(changed.value, /NonceConflict/);
  await observe('conflict', {error: changed.value});

  let last;
  for (let nonce = 2n; nonce <= 300n; nonce++) last = await send({...message, nonce});
  succeeded(await settled(last), 300n);
  const overflow = {...message, nonce: 301n};
  const failure = await settled(await send(overflow));
  assert.equal(failure.tag, 'Failed');
  assert.match(failure.value, /ReceiptCapacity/);
  assert.equal(await receipt(overflow), null);
  assert.deepEqual(await history(0n), [delivered]);
  const full = await observe('capacity', {error: failure.value});
  assert.equal(full.receipt, 1);
  assert.equal(full.receiverMessages, 300);
  assert.equal(full.retained, 300);
  assert.equal(full.evictions, 0);
  assert.equal(full.copies, 299);

  // An exact live retry can read its receipt even when the window is full.
  // The fixture damages every business reply for sequence one.
  assert.deepEqual(await retry(), {ok: null});
  await blocked(2);
  const duplicate = await observe('duplicate');
  assert.equal(duplicate.processedRequests, full.processedRequests + 1);
  assert.equal(duplicate.receiverMessages, 300);
  assert.equal(duplicate.receipt, 1);
  assert.deepEqual(await history(0n), [delivered]);

  assert.equal((await admin(peer, 'set_dispatch_paused', true)).paused, true);
  assert.deepEqual(await retry(), {ok: null});
  await untilTick(pic, 'retry acknowledged before expiry', async () =>
    (await stats(peer)).transport.incoming === 1n && (await stats(source)).transport.outgoing === 0n);
  const queued = await observe('queued', {now: String(await now())});
  assert.equal(queued.attempts, 3);
  assert.equal(queued.phase, 'Calling');
  assert.equal(queued.awaiting, true);
  assert.equal(queued.sentRequests, duplicate.sentRequests + 1);
  assert.ok(BigInt(queued.now) < message.expires_at);

  // Pass the transaction deadline while the later attempt's own timeout is
  // still in the future. A local self-send runs inline during the peer pause.
  await pic.advanceTime(59_000);
  await pic.tick();
  const current = await now();
  assert.ok(current > message.expires_at);
  assert.ok(current < (await execution()).request.some.wake.some);
  const fresh = {...overflow, sender: target, expires_at: current + ttl};
  succeeded(await status(await send(fresh, peer), peer), 301n);
  assert.equal(await receipt(fresh), 301n);
  assert.equal((await history(0n))[0].sequence, 2n);
  const evicted = await observe('evicted', {now: String(current)});
  assert.equal(evicted.peerIncoming, 1);
  assert.equal(evicted.receipt, null);
  assert.equal(evicted.retained, 300);
  assert.equal(evicted.evictions, 1);
  assert.equal(evicted.receiverMessages, 301);

  assert.equal((await admin(peer, 'set_dispatch_paused', false)).paused, false);
  const expired = await blocked(3);
  const dropped = await observe('expired');
  assert.equal(dropped.processedRequests, duplicate.processedRequests);
  assert.equal(dropped.receiverMessages, 301);
  assert.equal(dropped.receipt, null);
  const denied = await retry();
  assert.deepEqual(denied, {err: 'UnsafeRetry'});
  const replay = await call(source, member, 'send', message);
  assert.equal(replay.tag, 'err');
  assert.match(replay.value, /TransactionExpired/);
  await pic.tick(8);
  assert.deepEqual(await execution(), expired);
  const errors = {retryError: denied.err, submitError: replay.value};
  assert.deepEqual(await observe('denied', errors), {...dropped, step: 'denied', ...errors});
  assert.deepEqual(await history(301n), []);
  assert.deepEqual(await admin(source, 'pilot_state'), [1, false, 0, 0]);
  assert.ok(await drained());
  // Expiry rules out a future effect but cannot settle the earlier one.
  // The trusted controller saved the committed peer row before eviction.
  assert.deepEqual(await admin(source, 'pilot_reconcile', first, delivered), {ok: null});
  const final = await untilTick(pic, 'late reconciliation keeps original delivery', async () => {
    const s = await status(first);
    return s.tag !== 'Pending' && await drained(0n) && s;
  });
  assert.equal(final.tag, 'DeliveredWithoutCopy');
  assert.equal(final.value.target, target);
  assert.equal(final.value.sequence, 1n);
  assert.match(final.value.reason, /TransactionExpired/);
  assert.equal((await stats(source)).directCopies, 299n);
  assert.equal((await stats(peer)).directMessages, 301n);
  report.observations.push({step: 'reconciled', phase: final.tag, sequence: 1, reason: final.value.reason});
  report.status = 'PASS';
  console.log('Chat protected live receipts and discarded a queued retry after expiry and eviction.');
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, file, report);
}
