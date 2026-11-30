import assert from 'node:assert/strict';
import {mkdir, open} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {createSession, finishSessionReport, pocketIcHashes, untilTick} from './session.mjs';

const [example, artifact, binary, destination] = process.argv.slice(2);
assert.ok((example === 'ashroot-mixed' || example === 'reactor-peer') && artifact && binary && destination,
  'Pass ashroot-mixed or reactor-peer, the artifact stem, the PocketIC binary, and a fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC session');
const output = resolve(destination);
await mkdir(output);
const result = await open(join(output, 'result.json'), 'wx');
const report = {status: 'FAIL', example, checks: []};
let session;

async function mixedTables(pic, id, call, keep) {
  await call(id, 'seed', 32);
  const before = await call(id, 'snapshot');
  for (const table of ['people', 'cars', 'passes', 'locks']) assert.equal(before[table].length, 32);
  const stable = await pic.getStableMemory(id);
  assert.ok(stable.length > 0);
  await keep(id);
  assert.deepEqual(await call(id, 'snapshot'), before);
  assert.deepEqual(await pic.getStableMemory(id), stable);
  report.checks.push('Populated mixed tables and indexes survived same-image KEEP');

  const remove = (table, key) => call(id, 'remove', table, key, 10_000, 100_000, 4_000_000);
  assert.equal((await remove(0, 1n)).code, 5);
  assert.deepEqual(await call(id, 'snapshot'), before);
  assert.deepEqual(await pic.getStableMemory(id), stable);
  const unlock = await remove(3, 30_001n);
  assert.equal(unlock.code, 0);
  assert.equal(unlock.changed, 1n);
  const cascade = await remove(0, 1n);
  assert.equal(cascade.code, 0);
  assert.equal(cascade.changed, 3n);
  const after = await call(id, 'snapshot');
  for (const table of Object.keys(before).filter(name => name !== 'ages')) {
    assert.equal(after[table].length, 31);
  }
  report.checks.push('Restrict preserved the image and the unlocked diamond cascade removed each dependent row once');
}

async function reactorPeer(pic, sender, peer, call, keep) {
  await call(sender, 'add_peer', peer.toUint8Array());
  await call(peer, 'add_peer', sender.toUint8Array());
  const first = [11, 12, 13];
  const second = [21, 22];
  async function deliver(payload, count, expected) {
    await call(sender, 'send', payload);
    await untilTick(pic, `peer acknowledges and handles delivery ${count}`, async () => {
      const source = await call(sender, 'state');
      const target = await call(peer, 'state');
      return source.outgoing === 0n && source.active === 0 && source.permits === 0 && target.deliveries === count;
    });
    assert.equal((await call(sender, 'state')).decoded_acks, count);
    assert.deepEqual((await call(peer, 'state')).delivered, expected);
  }
  await deliver(first, 1n, first);
  report.checks.push('The peer handled the exact notification and the caller decoded its ACK and retired its permit');
  await keep(sender);
  await deliver(second, 2n, [...first, ...second]);
  report.checks.push('The drained sender restored its peer and delivered fresh work after KEEP');
}

try {
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  assert.equal(sha256, pin, 'PocketIC binary must match a supported pin');
  report.pocketIcSha256 = sha256;
  const {manifest, manifestSha256, filesChecked, wasm, wire, constructor} = await loadGeneratedArtifact(artifact);
  assert.deepEqual(manifest.features.filter(feature => feature !== 'default'),
    example === 'ashroot-mixed' ? ['mixed'] : []);
  report.artifact = {commit: manifest.commit, wasmSha256: manifest.wasmSha256, manifestSha256, filesChecked};
  const arg = constructor.encode([null]);
  session = await createSession({binary, subnets: 1, stateDirectory: output});
  const {pic} = session;
  const sender = Principal.selfAuthenticating(Uint8Array.of(1));
  const call = (id, name, ...args) => callGenerated(pic, id, sender, wire[name], args);
  async function install() {
    const id = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, sender, wasm, arg});
    return id;
  }
  const keep = id => pic.upgradeCanister({canisterId: id, sender, wasm, arg,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const id = await install();
  if (example === 'ashroot-mixed') await mixedTables(pic, id, call, keep);
  else await reactorPeer(pic, id, await install(), call, keep);
  report.status = 'PASS';
  for (const check of report.checks) console.log(check);
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, result, report);
}
