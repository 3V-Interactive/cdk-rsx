// Adapt a manual-retry counterexample to two fresh shards of the built Chat
// image. Run via cdk-rsx prove --replay-scenario with feature delivery-pilot.
import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {dirname, join} from 'node:path';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';

export const args = ({sender}) => [[sender.toUint8Array(), 64n, 1_000_000_000n, 10n, 1_900_000n, 40n]];
const hex = data => Buffer.from(data).toString('hex');

function user(canister) {
  const num = new DataView(canister.toUint8Array().buffer, 0, 8).getBigUint64(0);
  const width = Math.ceil(num.toString(2).length / 8);
  return (((2n << BigInt(width * 8)) | num) << 3n) | BigInt(width - 1);
}

async function until(pic, label, read) {
  for (let i = 0; i < 100; ++i) {
    const value = await read();
    if (value) return value;
    await pic.tick();
  }
  throw new Error(`Did not settle: ${label}`);
}

async function installPeer(pic, sender, image) {
  const peer = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: peer, sender, wasm: image.wasm, arg: image.constructor.encode(args({sender}))});
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), effectivePrincipal: {canisterId: peer}, sender,
    method: 'canister_status',
    payload: new Uint8Array(IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: peer}])),
  });
  const [{module_hash: [hash]}] = IDL.decode([IDL.Record({module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))})], reply.body);
  assert.equal(hex(hash), image.wasmSha256);
  return peer;
}

function ok(result) {
  assert.equal(result.tag, 'ok', String(result.value));
  return result.value;
}

export async function seed({pic, canisterId: source, sender: owner, baseline}) {
  const output = process.env.CDK_RSX_OBSERVATIONS;
  const plan = JSON.parse(await readFile(join(dirname(output), 'schedule.json'), 'utf8'));
  assert.equal(plan.source.workflow, 'fkinchat.send');
  assert.equal(plan.source.pointer, '/States/DeliverRemote');
  assert.equal(plan.source.operation, 'ops.remote');
  const peer = await installPeer(pic, owner, baseline);
  const member = Principal.selfAuthenticating(Uint8Array.of(2));
  const sender = user(source), target = user(peer);
  const call = async (canisterId, sender, name, ...values) => {
    const method = baseline.wire[name];
    const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(values)};
    return method.decodeResponse(await (method.mode === 'update' ? pic.updateCall(request) : pic.queryCall(request)));
  };
  const admin = (id, method, ...values) => call(id, owner, method, ...values);
  for (const [id, partner, uid] of [[source, peer, sender], [peer, source, target]]) {
    assert.equal(await admin(id, 'admin_configure', [partner.toUint8Array()]), true);
    assert.equal(ok(await admin(id, 'admin_populate_users', [{id: uid, principal: member.toUint8Array()}])), 1n);
  }
  const msg = {sender, target, body: Uint8Array.of(5, 42, 255), nonce: 1n};
  const send = async nonce => ok(await call(source, member, 'send', {...msg, nonce}));
  const receipt = async () => (await admin(peer, 'pilot_receipt', target, sender, msg.nonce))?.some ?? null;
  const row = async seq => (await call(peer, member, 'history', target, seq - 1n, 1n))[0];
  const first = await send(msg.nonce);
  const execution = async () => (await admin(source, 'pilot_execution', first)).some;
  const request = async () => (await execution()).request?.some;
  const done = (id, sequence) => until(pic, 'business result', async () => {
    const s = await call(source, member, 'workflow_status', id);
    if (s.tag === 'Pending') return false;
    assert.equal(s.tag, 'Done');
    assert.equal(s.value.sequence, sequence);
    return true;
  });
  const blocked = await until(pic, 'original blocked request', async () => {
    const q = await request();
    return q?.phase === 'Blocked(Unknown)' && q;
  });
  const initial = await execution();
  assert.equal(blocked.uncertain, true);
  assert.deepEqual(blocked.destination, peer.toUint8Array());
  assert.deepEqual({...initial.input}, msg);
  assert.equal(await receipt(), 1n);
  const original = await row(1n);
  assert.partialDeepStrictEqual(original, {...msg, sequence: 1n});
  const operation = {canister: source.toText(), peer: peer.toText(), execution: String(first),
    workflow: 'fkinchat.send', contract: 'chat.deliver.v1', signatureHex: hex(initial.signature),
    pointer: '/States/DeliverRemote', step: blocked.step, key: blocked.key.map(String),
    requestHex: hex(blocked.args), sender: String(sender), target: String(target), nonce: String(msg.nonce)};
  const sequences = new Set([String(original.sequence)]);
  const observations = [];
  let attempt;
  const observe = async (step, reply = null) => {
    const saved = await execution();
    assert.equal(saved.id, first);
    assert.deepEqual({...saved.input}, msg);
    assert.deepEqual(saved.signature, initial.signature);
    const task = saved.request?.some;
    if (task) attempt = task.attempt;
    const seq = await receipt();
    if (seq !== null) sequences.add(String(seq));
    observations.push({modelStep: step.modelStep, execution: String(saved.id), key: task?.key.map(String) ?? null,
      requestHex: task ? hex(task.args) : null, phase: task?.phase ?? 'Done', attempt,
      pending: Boolean(task?.address), effects: sequences.size, receipt: seq === null ? null : String(seq), reply});
  };
  const retention = [];
  for (const step of plan.steps) {
    switch (step.action) {
      case 'ResolveUnknown':
        await observe(step);
        break;
      case 'Wake': {
        // Advance the peer's real bounded history. The caller has no saved
        // expiry and remains blocked on the same execution throughout.
        let last;
        for (let n = 2n; n <= 300n; n++) last = await send(n);
        await done(last, 300n);
        assert.equal(await receipt(), 1n);
        retention.push({messages: 300, receipt: '1'});
        await done(await send(301n), 301n);
        assert.equal(await receipt(), null);
        assert.equal((await row(1n)).sequence, 2n);
        retention.push({messages: 301, receipt: null});
        assert.deepEqual(await request(), blocked);
        await observe(step);
        break;
      }
      case 'Retry': {
        await admin(peer, 'set_dispatch_paused', true);
        const retry = await admin(source, 'pilot_retry', first);
        if ('err' in retry) {
          assert.deepEqual(retry, {err: 'UnsafeRetry'});
          await pic.tick(8);
          assert.deepEqual(await request(), blocked);
        } else {
          assert.deepEqual(retry, {ok: null});
          await until(pic, 'queued second attempt', async () => {
            const q = await request();
            return q?.attempt === 2 && q.phase === 'Calling';
          });
        }
        assert.equal(await receipt(), null);
        assert.equal((await admin(peer, 'stats')).directMessages, 301n);
        await observe(step, retry.err ?? 'Ok');
        await admin(peer, 'set_dispatch_paused', false);
        break;
      }
      case 'Deliver': {
        await done(first, 302n);
        assert.equal(await receipt(), 302n);
        const duplicate = await row(302n);
        assert.ok(duplicate.committedAt > original.committedAt);
        assert.deepEqual({...duplicate}, {...original, sequence: 302n, committedAt: duplicate.committedAt});
        assert.equal((await admin(peer, 'stats')).directMessages, 302n);
        await observe(step);
        break;
      }
      default: assert.fail(`Unmapped model action ${step.action}`);
    }
  }
  await writeFile(output, JSON.stringify({operation, observations, retention}), {flag: 'wx'});
}
