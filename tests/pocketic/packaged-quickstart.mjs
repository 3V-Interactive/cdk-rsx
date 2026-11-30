// Exercise the canonical Quickstart Wasm and its generated client on a pinned local IC.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcHashes} from './session.mjs';

const {values} = parseArgs({options: {
  packaged: {type: 'string'},
  'packaged-frozen-app': {type: 'string'},
  'packaged-manifest-sha256': {type: 'string'},
  checkout: {type: 'string'},
  'expect-cross-keep': {type: 'string'},
  'pocket-ic': {type: 'string'},
  result: {type: 'string'},
}});
for (const name of ['packaged', 'pocket-ic', 'result']) {
  assert.ok(values[name], `Missing --${name}=...`);
}
const expectedCrossKeep = values['expect-cross-keep'];
const frozenApp = values['packaged-frozen-app'];
const frozenManifestSha256 = values['packaged-manifest-sha256'];
assert.equal(frozenApp === undefined, frozenManifestSha256 === undefined,
  'Use --packaged-frozen-app and --packaged-manifest-sha256 together');
assert.equal(values.checkout === undefined, expectedCrossKeep === undefined,
  'Use --checkout and --expect-cross-keep together');
if (values.checkout !== undefined) {
  assert.ok(values.checkout, 'Expected a checkout artifact stem');
  assert.ok(['admit', 'reject'].includes(expectedCrossKeep), 'Expected admit or reject');
  assert.notEqual(resolve(values.packaged), resolve(values.checkout), 'Expected two artifact stems');
}
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'The rehearsal must start its recorded local PocketIC binary');

const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const controller = Principal.selfAuthenticating(Uint8Array.of(1));
const outsider = Principal.selfAuthenticating(Uint8Array.of(2));
const methods = {count: 'query', get: 'query', put: 'update', remove: 'update'};
const initialScore = [1n, 23];
const rows = Array.from({length: 32}, (_, i) => [BigInt(i * 7 + 7), i * 8 + 3]);
rows.push([(1n << 64n) - 1n, (2 ** 32) - 1]);
const populatedRows = [initialScore, ...rows];
const fresh = 5000n;
const missing = 5001n;
const keepOptions = {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]};
const report = {status: 'FAIL', artifacts: {}, checks: {}};
let session;

async function loadArtifact(role, path, frozenApp) {
  const {stem, manifest, manifestSha256, filesChecked, hashes, wasm, descriptor, wire: client, constructor} =
    await loadGeneratedArtifact(path, {requireCompletion: true, frozenApp});

  for (const [name, mode] of Object.entries(methods)) {
    assert.equal(client[name]?.methodName, name, 'Expected generated Quickstart method');
    assert.equal(client[name].mode, mode, name);
  }

  const {wasmSha256} = manifest;
  report.artifacts[role] = {
    stem, commit: manifest.commit, package: manifest.package, filesChecked,
    manifestSha256, wasmSha256,
    schemaSha256: hashes['.wire.json'], clientSha256: hashes['.wire.ts'],
    runtimeSha256: hashes['.wire.runtime.mjs'], codecSha256: hashes['.wire.codec.mjs'],
  };
  // The constructor places its complete (u64, u32) tuple in one Wire slot.
  return {wasm, arg: constructor.encode([initialScore]), client, descriptor, wasmSha256};
}

function useClient(pic, canisterId, artifact, sender = controller) {
  return (name, ...args) => callGenerated(pic, canisterId, sender, artifact.client[name], args);
}

async function moduleHash(pic, id) {
  return (await canisterStatus(pic, id, controller)).moduleHash;
}

async function verifyRows(call, expected) {
  assert.equal(await call('count'), BigInt(expected.length));
  for (const [key, score] of expected) assert.equal((await call('get', key))?.some, score, `score ${key}`);
  assert.equal(await call('get', missing), null);
}

async function seed(pic, artifact) {
  const id = await pic.createCanister({
    sender: controller, controllers: [controller], cycles: 100_000_000_000_000n,
  });
  await pic.installCode({canisterId: id, sender: controller, wasm: artifact.wasm, arg: artifact.arg});
  const call = useClient(pic, id, artifact);
  await verifyRows(call, [initialScore]);
  for (const [key, score] of rows) assert.equal(await call('put', key, score), null);
  await verifyRows(call, populatedRows);
  return {id, call};
}

async function verifyRefusals(pic, id, artifact, call) {
  const unprivileged = useClient(pic, id, artifact, outsider);
  await assert.rejects(unprivileged('put', fresh, 37), /controller required/);
  await assert.rejects(unprivileged('remove', rows[0][0]), /controller required/);
  assert.equal((await unprivileged('get', rows[0][0]))?.some, rows[0][1]);
  const {methodName, encodeRequest} = artifact.client.put;
  await assert.rejects(pic.updateCall({
    canisterId: id, sender: controller, method: methodName,
    arg: encodeRequest([fresh, 37]).slice(0, -1),
  }), /invalid or excessive evolving Wire arguments/);
  assert.equal(await call('remove', missing), false);
  assert.equal(await call('get', fresh), null);
  await verifyRows(call, populatedRows);
  report.checks.packagedRefusals = {controllerGuard: true, malformedWire: true, missingKey: true};
}

async function verifyFreshWrites(call) {
  const [[firstKey], [secondKey]] = rows;
  assert.equal(await call('put', firstKey, 997), null);
  assert.equal(await call('put', fresh, 998), null);
  assert.equal(await call('remove', secondKey), true);
  assert.equal(await call('get', secondKey), null);
  const changedRows = [initialScore, [firstKey, 997], ...rows.slice(2), [fresh, 998]];
  await verifyRows(call, changedRows);
  return changedRows;
}

async function exerciseKeep(pic, name, from, to, expected, checkRefusals = false) {
  const {id, call} = await seed(pic, from);
  assert.equal(await moduleHash(pic, id), from.wasmSha256);
  if (checkRefusals) await verifyRefusals(pic, id, from, call);

  const upgrade = pic.upgradeCanister({
    canisterId: id, sender: controller, wasm: to.wasm, arg: to.arg, upgradeModeOptions: keepOptions,
  });
  let retainedCall;
  let rejection;
  if (expected === 'reject') {
    await assert.rejects(upgrade, error => {
      rejection = String(error);
      return /root catalog rejected/.test(rejection);
    });
    assert.equal(await moduleHash(pic, id), from.wasmSha256, 'Rejection must preserve running Wasm');
    retainedCall = call;
  } else {
    await upgrade;
    assert.equal(await moduleHash(pic, id), to.wasmSha256);
    retainedCall = useClient(pic, id, to);
    if (from !== to) await verifyRows(call, populatedRows);
  }
  await verifyRows(retainedCall, populatedRows);
  const changedRows = await verifyFreshWrites(call);
  if (retainedCall !== call) await verifyRows(retainedCall, changedRows);
  report.checks[name] = {expected, rows: populatedRows.length, statePreserved: true, freshWrites: true, rejection};
  console.log(`${name}: ${expected}, ${populatedRows.length} scores preserved, fresh writes passed`);
}

await mkdir(dirname(result), {recursive: true});
const resultFile = await open(result, 'wx');
try {
  report.runnerSha256 = sha(await readFile(new URL(import.meta.url)));
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  report.server = {path: binary, sha256};
  assert.equal(sha256, pin, 'PocketIC differs from its repository pin');

  const packaged = await loadArtifact('packaged', values.packaged, frozenApp === undefined ? undefined : {
    sourceRoot: resolve(frozenApp), manifestSha256: frozenManifestSha256,
  });
  const checkout = values.checkout ? await loadArtifact('checkout', values.checkout) : null;
  if (checkout) assert.deepEqual(checkout.descriptor, packaged.descriptor, 'Public Quickstart interface changed');
  // Release bundles can be deeply nested. PocketIC creates Unix sockets
  // under the unique session directory, so use a short default parent.
  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  await exerciseKeep(pic, 'packagedKeep', packaged, packaged, 'admit', true);
  if (checkout) {
    await exerciseKeep(pic, 'checkoutToPackaged', checkout, packaged, expectedCrossKeep);
    await exerciseKeep(pic, 'packagedToCheckout', packaged, checkout, expectedCrossKeep);
  }
  report.status = 'PASS';
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, resultFile, report);
}
