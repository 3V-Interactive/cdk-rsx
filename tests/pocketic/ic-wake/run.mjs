import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, createSession, pocketIcHashes} from '../session.mjs';

const [binary, output] = process.argv.slice(2);
assert.ok(binary && output && !process.env.RRT_PIC_SERVER_URL, 'expected a private PocketIC and output file');
const server = await pocketIcHashes(binary);
assert.equal(server.sha256, server.pin);
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const wat = await readFile(new URL('desk.wat', import.meta.url));
const wasm = execFileSync('wat2wasm', ['-', '--output=-'], {input: wat});
const wasmSha256 = sha256(wasm);
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;
const observations = [];

async function timers(canisterId) {
  const update = (method, arg = new Uint8Array()) => pic.updateCall({canisterId, sender, method, arg});
  const modes = ['settle', 'cancel', 'lost', 'repair', 'trap', 'reply', 'paid'];
  for (const [index, step] of modes.entries()) {
    await update('arm', Uint8Array.of(index + 1));
    for (let i = 0; i < 4; i++) {
      await pic.advanceTime(1000);
      await pic.tick();
    }
    const bytes = Buffer.from(await update('probe'));
    const aborted = step === 'trap' || step === 'reply';
    // Match the exact schedule. The heartbeat must see a due timer, then
    // the timer handler must observe that heartbeat unless its writes trap.
    assert.equal(bytes.length, 24);
    assert.deepEqual([...bytes.subarray(0, 4)], [index + 1, 1, 1, Number(!aborted)]);
    assert.equal(bytes.readBigUInt64LE(16), 1n);
    const previous = bytes.readBigUInt64LE(8);
    assert.equal(previous, step === 'repair' ? 9_000_000_000_000_000_000n : 0n);
    const [due, runs, effects] = bytes.subarray(4, 7);
    assert.equal(due, aborted ? 1 : step === 'repair' || step === 'lost' ? 9 : 0);
    assert.equal(runs, aborted ? 1 : 2);
    assert.equal(effects, Number(step === 'settle' || step === 'paid'));
    observations.push({step, due, runs, effects, hooks: null, armed: previous === 0n ? 0 : 9});
  }
}

async function memory(canisterId) {
  const settings = IDL.Record({wasm_memory_limit: IDL.Opt(IDL.Nat), wasm_memory_threshold: IDL.Opt(IDL.Nat)});
  const request = IDL.Record({canister_id: IDL.Principal, settings});
  const steps = [['equal', 65536n, 0], ['low', 65537n, 1], ['still', 65538n, 1],
    ['clear', 65536n, 1], ['again', 65537n, 2], ['reset', 0n, 2], ['zero', 0n, 3]];
  for (const [step, threshold, expected] of steps) {
    const sent = await pic.client.submitCall({canisterId: Principal.managementCanister(), sender,
      effectivePrincipal: {canisterId}, method: 'update_settings',
      payload: IDL.encode([request], [{canister_id: canisterId,
        settings: {wasm_memory_limit: [step === 'zero' ? 0n : 131072n], wasm_memory_threshold: [threshold]}}])});
    await pic.client.awaitCall(sent);
    await pic.tick(2);
    const bytes = Buffer.from(await pic.queryCall({canisterId, sender, method: 'hooks', arg: new Uint8Array()}));
    assert.equal(bytes.length, 4);
    const hooks = bytes.readUInt32LE(0);
    assert.equal(hooks, expected);
    observations.push({step, due: null, runs: null, effects: null, hooks, armed: null});
  }
}

try {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg: new Uint8Array()});
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, wasmSha256);
  await timers(canisterId);
  await memory(canisterId);
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat), wasmSha256,
  observations}, null, 2) + '\n', {flag: 'wx'});
