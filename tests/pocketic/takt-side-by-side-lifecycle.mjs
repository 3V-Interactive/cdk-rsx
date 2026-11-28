import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from './session.mjs';
import {verifyBuild} from './verify-build.mjs';

const [sourceStem, successorStem, binary, output] = process.argv.slice(2);
assert.ok(sourceStem && successorStem && binary && output,
  'Pass V1 and side-by-side artifact stems, the PocketIC binary and a fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'This lifecycle uses its own PocketIC server');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';

async function loadArtifact(stem, features) {
  stem = resolve(stem);
  const {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.ok(manifest.sourceUnchangedDuringBuild);
  assert.deepEqual([...manifest.canonicalBuild.features].sort(), features);
  const descriptor = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  const schema = descriptor.constructor;
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const init = createPayloadCodec({schema: schema.request, bytes: schema.requestBytes,
    nodes: schema.requestNodes, depth: schema.requestDepth, allocation: schema.requestAllocation}, descriptor.types);
  return {
    arg: init.encode([null]), wasm: await readFile(stem + '.wasm'),
    wire: await import(pathToFileURL(stem + '.wire.ts')),
    receipt: {commit: manifest.commit, filesChecked, wasmSha256: manifest.wasmSha256},
  };
}

const v1 = await loadArtifact(sourceStem, []);
const successor = await loadArtifact(successorStem, ['revision2', 'side-by-side']);
const controller = Principal.selfAuthenticating(Uint8Array.of(1, 42));
const checks = [];
const snapshots = {};
await mkdir(output);
const session = await createSession({binary, subnets: 1});
const {pic} = session;
const pass = name => { checks.push(name); console.log(name); };

function client(artifact, canisterId) {
  return async (method, ...args) => {
    const spec = artifact.wire[method];
    const request = {canisterId, sender: controller, method: spec.methodName, arg: spec.encodeRequest(args)};
    const reply = spec.mode === 'query' ? await pic.queryCall(request) : await pic.updateCall(request);
    return spec.decodeResponse(reply);
  };
}

async function until(label, read) {
  for (let round = 0; round < 100; round++) {
    const value = await read();
    if (value) return value;
    await pic.tick();
  }
  throw new Error(`Did not settle: ${label}`);
}

async function status(id) {
  const request = IDL.Record({canister_id: IDL.Principal});
  const response = IDL.Record({status: IDL.Variant({running: IDL.Null, stopping: IDL.Null, stopped: IDL.Null}),
    module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), sender: controller,
    effectivePrincipal: {canisterId: id}, method: 'canister_status',
    payload: new Uint8Array(IDL.encode([request], [{canister_id: id}])),
  });
  const [{status, module_hash: [module]}] = IDL.decode([response], reply.body);
  assert.deepEqual(status, {running: null});
  return Buffer.from(module).toString('hex');
}

async function keep(canisterId, image) {
  for (let round = 0; round < 16; round++) await pic.tick();
  await pic.upgradeCanister({canisterId, sender: controller, wasm: image.wasm, arg: image.arg,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}

async function waiting(call, method, id) {
  return until(method + ' waits', async () => {
    const value = (await call(method, id))?.some;
    return value?.phase === 'Waiting' ? value : undefined;
  });
}

async function completed(call, method, id, result) {
  return until(method + ' completes', async () => {
    const value = (await call(method, id))?.some;
    return value?.result?.some === String(result) ? value : undefined;
  });
}

async function cross(deadline, clock) {
  const remaining = deadline - await clock('now');
  if (remaining > 0n) await pic.advanceTime(Number(remaining / 1_000_000n) + 1);
  await pic.tick();
}

try {
  const id = await pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, sender: controller, wasm: v1.wasm, arg: v1.arg});
  const old = client(v1, id), current = client(successor, id);
  const baseline = await old('contracts');
  const terminalId = await old('launch', 0n);
  const terminal = await completed(old, 'workflow', terminalId, 0n);
  const firstDeadline = await old('now') + 600_000_000_000n;
  const oldId = await old('launch', firstDeadline);
  const oldWait = snapshots.v1 = await waiting(old, 'workflow', oldId);
  assert.equal(oldWait.version, 1);
  assert.equal(oldWait.wake.some, firstDeadline);
  assert.equal(oldWait.key[0], 41n);
  assert.deepEqual({...await old('state')}, {revision: 1, carrier_bits: 64, pending: 1,
    logical: 0, physical: 0, callback_units: 0, permits: 0});
  assert.equal(await status(id), v1.receipt.wasmSha256);

  await keep(id, successor);
  assert.equal(await status(id), successor.receipt.wasmSha256);
  const target = await old('contracts');
  assert.deepEqual(target.previous_catalog, baseline.catalog);
  assert.deepEqual(target.previous_root, baseline.root);
  assert.deepEqual(target.definition, baseline.definition);
  assert.notDeepEqual(target.catalog, baseline.catalog);
  assert.deepEqual((await old('workflow', terminalId)).some, terminal);
  assert.deepEqual((await old('workflow', oldId)).some, oldWait);
  pass('Running KEEP admits the exact predecessor and preserves the old flow and result under its original client.');

  const secondDeadline = firstDeadline + 600_000_000_000n;
  const newTerminal = await current('launch_v2', 0n);
  assert.equal(newTerminal, terminalId);
  const terminalV2 = await completed(current, 'workflow_v2', newTerminal, 14n);
  assert.equal(terminalV2.version, 2);
  const newId = await current('launch_v2', secondDeadline);
  const newWait = snapshots.v2 = await waiting(current, 'workflow_v2', newId);
  assert.equal(newId, oldId);
  assert.equal(newWait.version, 2);
  assert.equal(newWait.key[0], 42n);
  assert.notDeepEqual(newWait.signature, oldWait.signature);
  assert.equal(newWait.wake.some, secondDeadline);
  assert.deepEqual({...await current('state')}, {revision: 3, carrier_bits: 64, pending: 2,
    logical: 0, physical: 0, callback_units: 0, permits: 0});
  pass('Fresh V2 work shares scheduler admission with V1 and keeps separate namespaced identities.');

  const verifyWaits = async () => {
    assert.deepEqual((await old('workflow', oldId)).some, oldWait);
    assert.deepEqual((await current('workflow_v2', newId)).some, newWait);
  };
  await keep(id, successor);
  await verifyWaits();
  await assert.rejects(keep(id, v1), /root catalog rejected|Canister trapped: unreachable[\s\S]*CanisterTrapped/);
  assert.equal(await status(id), successor.receipt.wasmSha256);
  await verifyWaits();
  pass('Both pending definitions survive a same-image KEEP and rollback of an undeclared downgrade.');

  await cross(firstDeadline, old);
  const first = snapshots.v1Result = await completed(old, 'workflow', oldId, firstDeadline);
  assert.equal(first.created, oldWait.created);
  assert.equal(first.version, 1);
  assert.ok(first.finished.some >= firstDeadline);
  assert.deepEqual((await current('workflow_v2', newId)).some, newWait);
  await cross(secondDeadline, old);
  const second = snapshots.v2Result = await completed(current, 'workflow_v2', newId, (secondDeadline + 7n) * 2n);
  assert.equal(second.created, newWait.created);
  assert.equal(second.version, 2);
  assert.ok(second.finished.some >= secondDeadline);
  assert.equal((await current('state')).pending, 0);
  pass('Each pending workflow resumes at its original deadline and finishes under its own definition.');

  await writeFile(join(output, 'result.json'), json({status: 'PASS', checks, snapshots,
    source: v1.receipt, successor: successor.receipt, serverSha256: sha(await readFile(binary)),
    runnerSha256: sha(await readFile(new URL(import.meta.url))), ownedInstance: pic.client.instancePath}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({status: 'FAIL', checks, snapshots, error: String(error)}));
  throw error;
} finally {
  await session.shutdown();
}
