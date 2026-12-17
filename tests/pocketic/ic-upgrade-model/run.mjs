import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {Certificate, lookupResultToBuffer} from '@icp-sdk/core/agent';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, createSession, pocketIcHashes, untilTick} from '../session.mjs';

const [binary, output] = process.argv.slice(2);
assert.ok(binary && output && !process.env.RRT_PIC_SERVER_URL, 'expected a private PocketIC and output file');
const server = await pocketIcHashes(binary);
assert.equal(server.sha256, server.pin);
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const wat = await readFile(new URL('desk.wat', import.meta.url), 'utf8');
const candidate = wat.replace('(global $generation (mut i32) (i32.const 10))',
  '(global $generation (mut i32) (i32.const 20))');
const sources = {
  old: wat,
  next: candidate,
  noMarker: candidate.replace('(@custom "icp:private enhanced-orthogonal-persistence" "")', ''),
  public: candidate.replace('icp:private', 'icp:public'),
  startTrap: candidate.replace('(func $start', '(func $start unreachable'),
  larger: candidate.replace('(memory (export "memory") 1)', '(memory (export "memory") 2)'),
};
const wasm = Object.fromEntries(Object.entries(sources).map(([id, input]) => [id,
  execFileSync('wat2wasm', ['--enable-annotations', '-', '--output=-'], {input})]));
const hashes = Object.fromEntries(Object.entries(wasm).map(([id, bytes]) => [id, sha256(bytes)]));
assert.equal(new Set(Object.values(hashes)).size, Object.keys(wasm).length);
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;
const observations = [];

async function suspend(canisterId) {
  const url = 'https://example.invalid/';
  const request = IDL.Record({url: IDL.Text, max_response_bytes: IDL.Opt(IDL.Nat64),
    method: IDL.Variant({get: IDL.Null}), headers: IDL.Vec(IDL.Record({name: IDL.Text, value: IDL.Text}))});
  const payload = IDL.encode([request], [{url, max_response_bytes: [1024n], method: {get: null}, headers: []}]);
  const sent = await pic.client.submitCall({canisterId, sender, method: 'send', payload});
  const pending = await untilTick(pic, 'pending HTTPS request', async () => {
    const calls = await pic.getPendingHttpsOutcalls();
    assert.ok(calls.length <= 1);
    return calls[0];
  });
  assert.equal(pending.url, url);
  return async () => {
    await pic.mockPendingHttpsOutcall({requestId: pending.requestId, subnetId: pending.subnetId,
      response: {type: 'success', statusCode: 200, headers: [], body: new Uint8Array()}});
    return (await pic.client.awaitCall(sent)).body;
  };
}

async function certifiedByte(canisterId) {
  const blob = await pic.queryCall({sender, canisterId, method: 'certificate', arg: new Uint8Array()});
  const subnet = await pic.getCanisterSubnetId(canisterId);
  const rootKey = new Uint8Array(await pic.getPubKey(subnet));
  const now = await pic.getTime();
  const certificate = await Certificate.create({certificate: blob, rootKey, principal: {canisterId}, agent: {
    getTimeDiffMsecs: () => now - Date.now(), hasSyncedTime: () => true,
    async syncTime() { throw new Error('PocketIC replica time already supplied'); },
  }});
  const value = lookupResultToBuffer(certificate.lookup_path(['canister', canisterId.toUint8Array(), 'certified_data']));
  assert.equal(value.length, 1);
  return value[0];
}

async function run(step, error) {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  const mode = step === 'lateGuard' ? 2 : step === 'preTrap' ? 1 : 0;
  await pic.installCode({sender, canisterId, wasm: wasm.old, arg: Uint8Array.of(mode)});
  const resume = step.startsWith('late') ? await suspend(canisterId) : null;
  const variant = Object.hasOwn(wasm, step) ? step : 'next';
  const arg = Uint8Array.of(step === 'postTrap' ? 1 : step === 'publish' ? 2 : 0);
  const options = {sender, canisterId, wasm: wasm[variant], arg};
  const upgradeModeOptions = {skip_pre_upgrade: [step === 'skipped'],
    wasm_memory_persistence: step === 'omitted' ? [] : [step === 'replace' ? {replace: null} : {keep: null}]};
  const attempt = step === 'reinstall' || step === 'lateReinstall'
    ? pic.reinstallCode(options) : pic.upgradeCanister({...options, upgradeModeOptions});
  if (error) await assert.rejects(attempt, error);
  else await attempt;
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, error ? hashes.old : hashes[variant]);
  if (resume) assert.deepEqual([...await resume()], [error ? 11 : 21]);
  const certified = await certifiedByte(canisterId);
  const bytes = Buffer.from(await pic.updateCall({sender, canisterId, method: 'observe', arg: new Uint8Array()}));
  assert.equal(bytes.length, 35);
  const previous = bytes.readBigUInt64LE(26);
  const timer = [0n, 9000000000000000001n, 9000000000000000002n, 9000000000000000003n].indexOf(previous);
  assert.ok(timer >= 0);
  observations.push({step, ok: !error, heap: bytes[0], stable: bytes[1], pre: Number(bytes.readBigUInt64LE(2)),
    post: Number(bytes.readBigUInt64LE(10)), version: Number(bytes.readBigUInt64LE(18)), timer, certified,
    generation: bytes[34]});
}

try {
  for (const step of ['keep', 'replace', 'skipped', 'publish', 'reinstall', 'public']) await run(step);
  await run('preTrap', /pre-trap/);
  await run('postTrap', /post-trap/);
  await run('startTrap', /unreachable/);
  await run('omitted', /Missing upgrade option/);
  await run('noMarker', /Invalid upgrade option/);
  await run('larger', /smaller than/);
  await run('lateKeep');
  await run('lateReinstall');
  await run('lateGuard', /still-busy/);
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat),
  wasmSha256: hashes.old, candidateSha256: hashes, observations}, null, 2) + '\n', {flag: 'wx'});
