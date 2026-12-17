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
const sender = Principal.selfAuthenticating(Uint8Array.of(59));
const id = IDL.Vec(IDL.Nat8);
const snapshot = IDL.Record({id});
const target = {canister_id: IDL.Principal};
const withId = {...target, snapshot_id: id};
const observations = [];
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;

async function exercise(dedup) {
  const create = () => pic.createCanister({sender, cycles: 100_000_000_000_000n});
  const a = await create(), b = await create();
  for (const [canisterId, role, other] of [[a, 0, b], [b, dedup ? 1 : 2, a]]) {
    await pic.installCode({sender, canisterId, wasm, arg: Uint8Array.of(role, ...other.toUint8Array())});
    assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, sha256(wasm));
  }
  async function manage(method, fields, data, result, who = sender) {
    const payload = IDL.encode([IDL.Record(fields)], [{canister_id: a, ...data}]);
    const reply = await pic.client.updateCall({canisterId: Principal.managementCanister(),
      effectivePrincipal: {canisterId: a}, sender: who, method, payload: new Uint8Array(payload)});
    return IDL.decode(result, reply.body)[0];
  }
  const update = method => pic.updateCall({canisterId: a, sender, method});
  async function observe(step) {
    const reply = Buffer.from(await update('observe'));
    assert.equal(reply.length, 18);
    const raw = reply.readBigUInt64LE(2);
    assert.ok(raw === 3000000000000000000n || raw === 4000000000000000000n);
    const counts = new Uint8Array(await pic.queryCall({canisterId: b, sender, method: 'counts'}));
    assert.equal(counts.length, 2);
    const [calls, effects] = counts;
    const row = {step, heap: reply[0], stable: reply[1], timer: Number(raw / 1000000000000000000n), calls, effects};
    if (dedup) observations.push(row);
    return {version: reply.readBigUInt64LE(10), row};
  }
  await observe('pending');
  await pic.stopCanister({canisterId: a, sender});
  const {id: snapshot_id} = await manage('take_canister_snapshot', target, {}, [snapshot]);
  const list = () => manage('list_canister_snapshots', target, {}, [IDL.Vec(snapshot)]);
  assert.deepEqual(await list(), [{id: snapshot_id}]);
  await pic.startCanister({canisterId: a, sender});
  await update('send');
  const first = await observe('paid');
  assert.equal(first.row.effects, 1);
  await pic.stopCanister({canisterId: a, sender});
  const load = who => manage('load_canister_snapshot', withId, {snapshot_id}, [], who);
  await assert.rejects(load(Principal.anonymous()), /InvalidController/);
  await load(sender);
  const loaded = await canisterStatus(pic, a, sender);
  assert.ok('stopped' in loaded.status);
  assert.equal(loaded.moduleHash, sha256(wasm));
  await pic.startCanister({canisterId: a, sender});
  const restored = await observe('restored');
  assert.ok(restored.version > first.version);
  assert.deepEqual(restored.row, {step: 'restored', heap: 0, stable: 0, timer: 4, calls: 1, effects: 1});
  await update('send');
  const replay = await observe('replayed');
  assert.equal(replay.row.calls, 2);
  assert.equal(replay.row.effects, dedup ? 1 : 2);
  await manage('delete_canister_snapshot', withId, {snapshot_id}, []);
  assert.deepEqual(await list(), []);
  return replay.row;
}

let control;
try {
  await exercise(true);
  control = await exercise(false);
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat),
  wasmSha256: sha256(wasm), observations, control}, null, 2) + '\n', {flag: 'wx'});
