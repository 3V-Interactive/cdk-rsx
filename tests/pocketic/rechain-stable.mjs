// Installed direct history, listener trap, and populated KEEP.
import assert from 'node:assert/strict';
import {parseArgs} from 'node:util';
import {resolve} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {loadGeneratedArtifact, callGenerated} from './generated-artifact.mjs';
import {createSession, pocketIcSha256} from './session.mjs';

const {values} = parseArgs({options: {artifact: {type: 'string'}, 'pocket-ic': {type: 'string'}}});
assert.ok(values.artifact && values['pocket-ic'], 'Pass --artifact STEM and --pocket-ic EXECUTABLE');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use an isolated local PocketIC session');
const binary = resolve(values['pocket-ic']);
const {manifest, wasm, constructor, wire, descriptor, createPayloadCodec} =
  await loadGeneratedArtifact(values.artifact);
const arg = constructor.encode([null]);
const sender = Principal.selfAuthenticating(Uint8Array.of(17));
const {pic, shutdown} = await createSession({binary, subnets: 1, stateDirectory: '/tmp',
  idleTtlSeconds: 120, processingTimeoutMs: 60_000});
try {
  const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  const call = (method, ...args) => callGenerated(pic, canisterId, sender, method, args);
  const bytes = async () => Buffer.from(await pic.getStableMemory(canisterId));
  const read = async index => Buffer.from(await call(wire.payload, index));
  await pic.installCode({canisterId, sender, wasm, arg});
  const first = Buffer.from('unique direct stable record 268185');
  const second = Buffer.alloc(70_000, 0x59);
  assert.equal(await call(wire.append, first, false), 0n);
  assert.ok((await bytes()).includes(first), 'first dispatch stored payload in stable memory');
  assert.equal(await call(wire.append, second, false), 1n);
  const populated = await bytes();
  assert.ok(populated.includes(second), 'multi-page body present without an archive operation');
  assert.deepEqual(await read(0n), first);
  assert.deepEqual(await read(1n), second);
  async function checkRollback() {
    await assert.rejects(call(wire.append, Buffer.alloc(140_000, 0x33), true),
      /deliberate listener failure after stable writes/);
    assert.equal(await call(wire.count), 2n);
    assert.deepEqual(await bytes(), populated, 'trap rolls back the full stable image');
    assert.deepEqual(await read(0n), first);
    assert.deepEqual(await read(1n), second);
  }
  await checkRollback();
  await pic.upgradeCanister({canisterId, sender, wasm, arg,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  assert.equal(await call(wire.count), 2n);
  assert.deepEqual(await read(0n), first);
  assert.deepEqual(await read(1n), second);
  assert.deepEqual(await bytes(), populated, 'KEEP preserves the stable image');
  await checkRollback();
  assert.equal(await call(wire.append, first, false), 2n, 'no hole after rollback and KEEP');
  const full = await bytes();
  assert.equal(await call(wire.append, second, false), (1n << 64n) - 1n);
  assert.equal(await call(wire.count), 3n);
  assert.deepEqual(await bytes(), full, 'capacity refusal leaves stable bytes untouched');

  // The receiver's injected clock and the trap switch never enter the saved action.
  const record = createPayloadCodec({schema: {k: 'record', fields: [
    {name: 'caller', value: {k: 'principal'}},
    {name: 'transfer', value: {k: 'ref', name: 'Transfer'}},
  ]}, bytes: 256, nodes: 64, depth: 8}, descriptor.types);
  const payments = [];
  async function checkCredits(balance, receipts) {
    assert.deepEqual(await call(wire.credit_stats), [balance, BigInt(payments.length), receipts]);
    for (const [index, payment] of payments.entries()) {
      assert.deepEqual(await call(wire.payment_payload, BigInt(index)), payment);
    }
  }
  const submit = (transfer, now, trap = false, caller = sender) =>
    callGenerated(pic, canisterId, caller, wire.submit, [transfer, now, trap]);
  async function accept(transfer, now) {
    assert.deepEqual(await submit(transfer, now), {ok: BigInt(payments.length)});
    payments.push(record.encode({caller: sender.toUint8Array(), transfer}));
  }
  async function refuse(transfer, now, tag, value, caller = sender) {
    // Every refusal must skip the trap listener and leave the stable append untouched.
    const before = await bytes();
    const {err} = await submit(transfer, now, true, caller);
    assert.equal(err.tag, tag);
    // Wire decodes records without a prototype. Compare every field.
    if (value !== undefined) assert.deepEqual(typeof value === 'object' ? {...err.value} : err.value, value);
    assert.deepEqual(await bytes(), before);
  }
  const deadline = {amount: 7n, created: null, expires: 20n};
  const dated = {...deadline, created: {some: 10n}};
  await accept(deadline, 10n);
  await accept(deadline, 11n);
  await checkCredits(14n, 0n);
  const before = await bytes();
  await assert.rejects(submit(dated, 12n, true), /trap after receipt and balance commit/);
  assert.deepEqual(await bytes(), before);
  await checkCredits(14n, 0n);
  await accept(dated, 13n);
  await checkCredits(21n, 1n);
  await refuse(dated, 14n, 'DuplicateOf', 2n);
  const other = Principal.selfAuthenticating(Uint8Array.of(18));
  await refuse(dated, 15n, 'Capacity', {max_records: 1n}, other);
  await refuse({...dated, amount: 8n}, 16n, 'Capacity', {max_records: 1n});
  await refuse({...dated, expires: 21n}, 17n, 'Capacity', {max_records: 1n});
  const saved = await bytes();
  await pic.upgradeCanister({canisterId, sender, wasm, arg,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  assert.deepEqual(await bytes(), saved);
  await checkCredits(21n, 1n);
  await refuse(deadline, 20n, 'TransactionExpired', {ledger_time: 20n});
  await refuse(dated, 20n, 'DuplicateOf', 2n);
  const end = 10n + 86_400_000_000_000n;
  await refuse(dated, end, 'TooOld');
  await checkCredits(21n, 1n);
  // Only a new commit prunes the expired slot. A late retry still cannot run.
  const fresh = {...dated, created: {some: end}, expires: end + 10n};
  await accept(fresh, end);
  await refuse(dated, end + 1n, 'TooOld');
  await refuse(fresh, end + 1n, 'DuplicateOf', 3n);
  await checkCredits(28n, 1n);
  assert.equal(await call(wire.count), 3n);
  assert.deepEqual(await read(0n), first);
  assert.deepEqual(await read(1n), second);
  assert.deepEqual(await read(2n), first);
  console.log(JSON.stringify({status: 'PASS', wasmSha256: manifest.wasmSha256,
    pocketIcSha256: await pocketIcSha256(binary), populatedStableBytes: populated.byteLength,
    paymentBlocks: payments.length}));
} finally {
  await shutdown();
}
