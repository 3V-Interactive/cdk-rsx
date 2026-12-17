import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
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
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 2});
const {pic} = session;
const observations = [];
const noCharge = {code: null, refund: null, marker: null, bumped: null, bounded: null};
const noScan = {parent: null, rootCert: null, child: null, childCert: null, callbackCert: null, rejected: null};

async function install(targetSubnetId) {
  const canisterId = await pic.createCanister({sender, targetSubnetId, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg: new Uint8Array()});
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, wasmSha256);
  return canisterId;
}

async function state(canisterId) {
  const bytes = Buffer.from(await pic.queryCall({sender, canisterId, method: 'state', arg: new Uint8Array()}));
  assert.equal(bytes.length, 9);
  return {marker: bytes[0], version: bytes.readBigUInt64LE(1)};
}

try {
  const [local, other] = await pic.getApplicationSubnets();
  const canisterId = await install(local.id);
  const peer = await install(local.id);
  const remote = await install(other.id);
  for (const [mode, step] of ['reply', 'reject', 'trap', 'bounded'].entries()) {
    const before = await state(peer);
    const arg = Uint8Array.of(mode, ...peer.toUint8Array());
    const bytes = Buffer.from(await pic.updateCall({sender, canisterId, method: 'charge', arg}));
    const {marker, version} = await state(peer);
    const code = bytes[0];
    assert.equal(code, [0, 4, 5, 0][mode]);
    assert.equal(bytes.readBigUInt64LE(9), 0n);
    const refund = Number(bytes.readBigUInt64LE(1));
    assert.equal(refund, step === 'trap' ? 10_000_000_000 : 6_000_000_000);
    if (code) assert.match(bytes.toString('utf8', 17), /marker/);
    else assert.deepEqual([...bytes.subarray(17)], [1, Number(step === 'bounded')]);
    assert.equal(before.marker, 0);
    assert.equal(marker, 0);
    assert.equal(version - before.version, step === 'trap' ? 0n : 1n);
    observations.push({step, ...noScan, code, refund, marker, bumped: version > before.version,
      bounded: !code && bytes[18] === 1});
  }

  // The direct call is a negative control for the nested ordinary query.
  await assert.rejects(pic.queryCall({sender, canisterId, method: 'via',
    arg: Uint8Array.of(0, ...peer.toUint8Array())}), /ic0_call_new.*non replicated query mode/);
  const routes = [['self', canisterId], ['peer', peer], ['remote', remote], ['sibling', peer], ['via', peer]];
  for (const [step, target] of routes) {
    const before = await state(canisterId);
    const targetBefore = await state(target);
    const arg = Uint8Array.of(step === 'via' ? 2 : Number(step === 'sibling'), ...target.toUint8Array());
    const result = await pic.queryCall({sender, canisterId, method: 'scan', arg});
    const [parent, rootCert, child, childCert, callbackCert, code] = result;
    assert.deepEqual([...result], [step === 'sibling' ? 3 : 1, 1, 0, Number(step === 'self'), 0,
      step === 'remote' ? 3 : 0]);
    assert.deepEqual(await state(canisterId), before);
    assert.deepEqual(await state(target), targetBefore);
    observations.push({step, ...noCharge, parent, rootCert: Boolean(rootCert), child, childCert: Boolean(childCert),
      callbackCert: Boolean(callbackCert), rejected: code !== 0});
  }
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat), wasmSha256,
  observations}, null, 2) + '\n', {flag: 'wx'});
