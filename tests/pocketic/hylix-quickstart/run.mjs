// Exercise an installed Hylix owner through its generated Wire client.
import assert from 'node:assert/strict';
import {mkdir, open} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {createSession, pocketIcHashes} from '../session.mjs';

const {values} = parseArgs({options: {
  artifact: {type: 'string'},
  'pocket-ic': {type: 'string'},
  result: {type: 'string'},
}});
for (const name of ['artifact', 'pocket-ic', 'result']) {
  assert.ok(values[name], `Missing --${name}=...`);
}
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use the pinned local PocketIC server');
const stem = resolve(values.artifact);
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);

await mkdir(dirname(result), {recursive: true});
const output = await open(result, 'wx');
const report = {status: 'FAIL'};
try {
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  report.pocketIcSha256 = sha256;
  assert.equal(sha256, pin);

  const {manifest, filesChecked, wasm, wire, constructor} = await loadGeneratedArtifact(stem);
  report.artifact = {commit: manifest.commit, wasmSha256: manifest.wasmSha256, filesChecked};
  const arg = constructor.encode([null]);

  const {pic, shutdown} = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  try {
    const controller = Principal.selfAuthenticating(Uint8Array.of(1));
    const outsider = Principal.selfAuthenticating(Uint8Array.of(2));
    const canisterId = await pic.createCanister({
      sender: controller, controllers: [controller], cycles: 100_000_000_000_000n,
    });
    const call = (method, args, sender = controller) => callGenerated(pic, canisterId, sender, method, args);
    await pic.installCode({canisterId, sender: controller, wasm, arg});
    assert.equal(await call(wire.get, []), 0n);
    const empty = await pic.getStableMemory(canisterId);
    await call(wire.set, [17n]);
    const populated = await pic.getStableMemory(canisterId);
    assert.notDeepEqual(populated, empty, 'Counter writes reach stable memory');
    await assert.rejects(call(wire.set, [99n], outsider), /controller required/);
    assert.equal(await call(wire.get, []), 17n);
    assert.deepEqual(await pic.getStableMemory(canisterId), populated);

    await pic.upgradeCanister({
      canisterId, sender: controller, wasm, arg,
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
    });
    assert.equal(await call(wire.get, []), 17n);
    assert.deepEqual(await pic.getStableMemory(canisterId), populated);
    await call(wire.set, [42n]);
    assert.equal(await call(wire.get, []), 42n);
    assert.notDeepEqual(await pic.getStableMemory(canisterId), populated);
  } finally {
    await shutdown();
  }
  report.status = 'PASS';
  report.checks = {stableWrite: true, controllerGuard: true, populatedKeep: true, freshWrite: true};
  console.log('Hylix preserved its populated stable image across KEEP and accepted a fresh write.');
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await output.writeFile(JSON.stringify(report, null, 2) + '\n');
  await output.close();
}
