// Exercise an installed Hylix owner through its generated Wire client.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {pathToFileURL} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from '../session.mjs';
import {verifyBuild} from '../verify-build.mjs';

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
  const pin = JSON.parse(await readFile(new URL('../../../benches/ci/config.json', import.meta.url)));
  const digest = createHash('sha256');
  for await (const bytes of createReadStream(binary)) digest.update(bytes);
  report.pocketIcSha256 = digest.digest('hex');
  assert.equal(report.pocketIcSha256, pin.pocketIcSha256);

  const {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  report.artifact = {commit: manifest.commit, wasmSha256: manifest.wasmSha256, filesChecked};
  const wasm = await readFile(stem + '.wasm');
  const descriptor = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  const wire = await import(pathToFileURL(stem + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const init = descriptor.constructor;
  const arg = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth}, descriptor.types).encode([null]);

  const {pic, shutdown} = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  try {
    const controller = Principal.selfAuthenticating(Uint8Array.of(1));
    const outsider = Principal.selfAuthenticating(Uint8Array.of(2));
    const canisterId = await pic.createCanister({
      sender: controller, controllers: [controller], cycles: 100_000_000_000_000n,
    });
    async function call(method, args, sender = controller) {
      const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(args)};
      const reply = method.mode === 'query' ? await pic.queryCall(request) : await pic.updateCall(request);
      return method.decodeResponse(reply);
    }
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
