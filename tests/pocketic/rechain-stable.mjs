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
const {manifest, wasm, constructor, wire} = await loadGeneratedArtifact(values.artifact);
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
  console.log(JSON.stringify({status: 'PASS', wasmSha256: manifest.wasmSha256,
    pocketIcSha256: await pocketIcSha256(binary), populatedStableBytes: populated.byteLength}));
} finally {
  await shutdown();
}
