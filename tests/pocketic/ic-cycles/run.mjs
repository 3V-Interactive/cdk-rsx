import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, createSession, pocketIcHashes} from '../session.mjs';

const [binary, output] = process.argv.slice(2);
assert.ok(binary && output, 'usage: run.mjs POCKET_IC RESULT.json');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'use a private local PocketIC');
const server = await pocketIcHashes(binary);
assert.equal(server.sha256, server.pin);
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const wat = await readFile(new URL('turns.wat', import.meta.url));
const wasm = execFileSync('wat2wasm', ['-', '--output=-'], {input: wat});
const wasmSha256 = sha256(wasm);
const attached = 10_000_000_000;
const portion = 4_000_000_000;
// The array index is the one-byte probe mode. Errors from the callee
// must arrive via the reject callback with the matching diagnostic.
const cases = [
  ['reply', 'reply', portion],
  ['reject', 'reject', portion, 'refused'],
  ['trapBefore', 'trap', 0, 'before-accept'],
  ['trapAfter', 'trap', 0, 'after-accept'],
  ['replyTrap', 'trap', 0, 'after-reply'],
  ['laterTrap', 'trap', portion, 'after-suspend'],
  ['callbackTrap', 'reply', portion],
  ['cleanupTrap', 'reply', portion],
];
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;
const observations = [];

async function install() {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg: new Uint8Array()});
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, wasmSha256);
  return canisterId;
}

async function state(canisterId) {
  const bytes = Buffer.from(await pic.queryCall({sender, canisterId, method: 'state', arg: new Uint8Array()}));
  assert.equal(bytes.length, 40);
  const amount = i => {
    assert.equal(bytes.readBigUInt64LE(i + 8), 0n);
    const n = Number(bytes.readBigUInt64LE(i));
    assert.ok(Number.isSafeInteger(n));
    return n;
  };
  return {value: amount(0), marker: bytes.readUInt32LE(16), cleanup: bytes.readUInt32LE(20), available: amount(24)};
}

async function balance(id) {
  const value = Number(await pic.getCyclesBalance(id));
  assert.ok(Number.isSafeInteger(value));
  return value;
}

async function observe(mode, [step, expected, retained, diagnostic]) {
  const caller = await install();
  const peer = await install();
  const callerBefore = await balance(caller);
  const peerBefore = await balance(peer);
  let kind, trappedRefund, rejectCode = null;
  let response;
  try {
    response = await pic.updateCall({sender, canisterId: caller, method: 'forward',
      arg: Uint8Array.of(mode, ...peer.toUint8Array())});
  } catch (error) {
    // This marker is emitted only from the reply callback. The callback
    // writes to Wasm memory are deliberately rolled back by the trap.
    const hex = /'refund=([a-f0-9]{16})'/.exec(error.message)?.[1];
    if (!hex) throw error;
    assert.match(error.message, /Reject code: CanisterError\. Error code: CanisterCalledTrap\. Certified: true$/);
    assert.equal(error.message.includes('cleanup-trap'), step === 'cleanupTrap', error.message);
    trappedRefund = Number.parseInt(hex, 16);
  }
  const callbackTrapped = trappedRefund !== undefined;
  if (callbackTrapped || response.byteLength === 0) kind = 'reply';
  else {
    const bytes = Buffer.from(response);
    rejectCode = bytes.readUInt32LE(0);
    assert.ok(rejectCode === 4 || rejectCode === 5);
    kind = rejectCode === 4 ? 'reject' : 'trap';
    const message = bytes.toString('utf8', 4);
    assert.ok(diagnostic && message.includes(diagnostic), message);
  }
  const callerAfter = await balance(caller);
  const peerAfter = await balance(peer);
  const a = await state(caller);
  const b = await state(peer);
  assert.equal(callbackTrapped, mode >= 6);
  assert.equal(kind, expected);
  assert.equal(a.marker, Number(!callbackTrapped));
  assert.equal(a.cleanup, Number(step === 'callbackTrap'));
  assert.equal(b.marker, Number(step === 'laterTrap'));
  assert.equal(b.available, retained ? attached : 0);
  assert.equal(b.value, retained);
  const refunded = trappedRefund ?? a.value;
  assert.equal(a.value, callbackTrapped ? 0 : refunded);
  assert.equal(refunded + b.value, attached);
  // Read balances independently. Keep the residual costs separate from
  // transferred principal and small enough to detect a missing transfer.
  const callerCost = callerBefore - callerAfter - (attached - refunded);
  const peerCost = peerBefore - peerAfter + b.value;
  for (const cost of [callerCost, peerCost]) assert.ok(cost > 0 && cost < portion, `${step} cost ${cost}`);
  const observation = {step, attached, accepted: b.value, refunded, kind, rejectCode, callbackTrapped,
    suspended: Boolean(b.marker), cleanup: Boolean(a.cleanup), callerBefore, callerAfter,
    peerBefore, peerAfter, callerCost, peerCost};
  console.log(JSON.stringify(observation));
  observations.push(observation);
}

try {
  for (const [mode, scenario] of cases.entries()) await observe(mode, scenario);
} finally {
  await session.shutdown();
}
const report = {status: 'PASS', serverSha256: server.sha256, watSha256: sha256(wat),
  wat2wasm: execFileSync('wat2wasm', ['--version'], {encoding: 'utf8'}).trim(), wasmSha256,
  runnerSha256: sha256(await readFile(import.meta.filename)), observations};
await mkdir(dirname(output), {recursive: true});
await writeFile(output, JSON.stringify(report, null, 2) + '\n', {flag: 'wx'});
