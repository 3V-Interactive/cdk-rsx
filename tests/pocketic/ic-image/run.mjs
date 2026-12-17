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
const blob = IDL.Vec(IDL.Nat8);
const id = IDL.Record({snapshot_id: blob});
const target = {canister_id: IDL.Principal};
const withId = {...target, snapshot_id: blob};
const sizes = {wasm_module_size: IDL.Nat64, wasm_memory_size: IDL.Nat64, stable_memory_size: IDL.Nat64};
const origin = IDL.Variant({taken_from_canister: IDL.Reserved, metadata_upload: IDL.Reserved});
const timer = IDL.Opt(IDL.Variant({inactive: IDL.Null, active: IDL.Nat64}));
const globals = IDL.Vec(IDL.Variant({i32: IDL.Int32, i64: IDL.Int64, f32: IDL.Float32,
  f64: IDL.Float64, v128: IDL.Nat}));
const metadata = {...target, ...sizes, globals, certified_data: blob, global_timer: timer};
const info = IDL.Record({...sizes, source: origin, global_timer: timer});
const kinds = fields => IDL.Variant(Object.fromEntries(
  ['wasm_module', 'wasm_memory', 'stable_memory'].map(k => [k, IDL.Record(fields)])));
const offsetType = {offset: IDL.Nat64};
const put = {...withId, kind: kinds(offsetType), chunk: blob};
const get = {...withId, kind: kinds({...offsetType, size: IDL.Nat64})};
const unit = 1_000_000_000_000_000_000n;
const observations = [];
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;

async function exercise(step) {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg: new Uint8Array()});
  const observe = async () => {
    assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, sha256(wasm));
    const reply = Buffer.from(await pic.updateCall({sender, canisterId, method: 'observe'}));
    assert.equal(reply.length, 10);
    const raw = reply.readBigUInt64LE(2);
    assert.ok(raw === 3n * unit || raw === 4n * unit);
    return {heap: reply[0], stable: reply[1], timer: Number(raw / unit)};
  };
  assert.deepEqual(await observe(), {heap: 1, stable: 1, timer: 3});
  await pic.stopCanister({sender, canisterId});
  async function manage(method, fields, data, result, who = sender) {
    const payload = IDL.encode([IDL.Record(fields)], [{canister_id: canisterId, ...data}]);
    const reply = await pic.client.updateCall({canisterId: Principal.managementCanister(),
      effectivePrincipal: {canisterId}, sender: who, method, payload: new Uint8Array(payload)});
    return IDL.decode(result, reply.body)[0];
  }
  const image = {wasm_module_size: BigInt(wasm.length), wasm_memory_size: 65536n,
    stable_memory_size: 65536n, global_timer: step === 'omitted' ? [] : [{active: 4n * unit}]};
  const {snapshot_id} = await manage('upload_canister_snapshot_metadata', metadata,
    {...image, globals: [], certified_data: new Uint8Array()}, [id]);
  const view = who => manage('read_canister_snapshot_metadata', withId, {snapshot_id}, [info], who);
  await assert.rejects(view(Principal.anonymous()), /not allowed to call read_canister_snapshot_metadata/);
  const {source, ...reported} = await view(sender);
  assert.ok('metadata_upload' in source);
  assert.deepEqual(reported, image);
  const write = (region, offset, chunk) => manage('upload_canister_snapshot_data', put,
    {snapshot_id, kind: {[region]: {offset}}, chunk}, []);
  async function read(region, offset, size) {
    const {chunk} = await manage('read_canister_snapshot_data', get,
      {snapshot_id, kind: {[region]: {offset, size}}}, [IDL.Record({chunk: blob})]);
    return Buffer.from(chunk);
  }
  const one = Buffer.of(1);
  assert.deepEqual(await read('stable_memory', 16n, 1n), Buffer.of(0));
  await write('wasm_module', 0n, wasm);
  await write('wasm_memory', 16n, one);
  if (step !== 'partial') await write('stable_memory', 16n, one);
  assert.deepEqual(await read('wasm_module', 0n, BigInt(wasm.length)), wasm);
  assert.deepEqual(await read('wasm_memory', 16n, 1n), one);
  assert.deepEqual(await read('stable_memory', 16n, 1n), step === 'partial' ? Buffer.of(0) : one);
  await manage('load_canister_snapshot', withId, {snapshot_id}, []);
  await assert.rejects(write('stable_memory', 16n, one), /immutable|cannot be modified/i);
  await pic.startCanister({sender, canisterId});
  observations.push({step, ...await observe()});
}

try {
  for (const step of ['partial', 'complete', 'omitted']) await exercise(step);
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat),
  wasmSha256: sha256(wasm), observations}, null, 2) + '\n', {flag: 'wx'});
