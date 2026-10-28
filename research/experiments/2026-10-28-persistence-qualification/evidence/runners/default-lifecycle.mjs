// Qualify exact old/new SDK implementations against populated, mixed-engine state.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {dirname, resolve} from 'node:path';
import {verifyBuild} from 'file:///srv/shared/code/newstack/tests/pocketic/verify-build.mjs';
import {createSession} from 'file:///srv/shared/code/newstack/tests/pocketic/session.mjs';
import {createWireActor, encodeWireInit} from 'file:///srv/shared/code/newstack/tests/pocketic/wire-client.mjs';

const option = name => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value);};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const result = required('result'), binary = required('pocket-ic');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Qualification must start its recorded local PocketIC binary');
const checks = {}, stages = [], artifacts = {};
let session;

async function artifact(role) {
  const path = required(role), stem = path.replace(/\.wasm$/, '');
  const {manifest} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.package, 'engine-composition-probe-canister');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  const wasm = await readFile(stem + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256);
  artifacts[role] = {path: stem + '.wasm', sha256: sha(wasm), bytes: wasm.length,
    manifest: stem + '.manifest.json', manifest_sha256: sha(await readFile(stem + '.manifest.json'))};
  return {wasm, iface: JSON.parse(await readFile(stem + '.wire.json', 'utf8')), manifest};
}
function values(state, salt) {
  assert.deepEqual(state.minima.values, Array.from({length: 256}, (_, index) => BigInt(index * 17 + salt * 1009 + 3)));
  assert.deepEqual(state.hylix.keys, Array.from({length: 256}, (_, index) => BigInt(index)));
  assert.deepEqual(state.hylix.values, Array.from({length: 256}, (_, index) => BigInt(index * 31 + salt * 1013 + 7)));
  assert.equal(state.minima.revision, BigInt(salt));
  assert.equal(state.hylix.revision, BigInt(salt));
  assert.equal(state.minima.previous_valid, false);
  const length = salt % 2 === 0 ? 100_000 : 6000;
  assert.deepEqual(state.hylix.blob, Uint8Array.from({length}, (_, index) => (index + salt) % 251));
}
function pass(name, detail) {checks[name] = true; stages.push({stage: name, ...detail}); console.log(name);}

await mkdir(dirname(result), {recursive: true});
try {
  const entries = {};
  for (const role of ['baseline', 'candidate', 'layout', 'meaning', 'unqualified', 'trap']) entries[role] = await artifact(role);
  assert.notEqual(artifacts.baseline.sha256, artifacts.candidate.sha256, 'Must test distinct compiled implementations');
  const target = entries.baseline.manifest.canonicalBuild.target;
  for (const entry of Object.values(entries)) {
    assert.equal(entry.manifest.canonicalBuild.target, target);
    assert.deepEqual(entry.iface, entries.baseline.iface, 'Identical public schema for all implementations');
  }
  assert.equal(entries.candidate.manifest.canonicalBuild.compatibility.status, 'approved');
  assert.equal(entries.unqualified.manifest.canonicalBuild.compatibility.status, 'approved');
  session = await createSession({binary, subnets: 1});
  const {pic} = session;
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  const actor = entry => createWireActor({pic, canisterId: id, interface: entry.iface});
  const stableImage = async () => Buffer.from(await pic.getStableMemory(id));
  const upgrade = entry => pic.upgradeCanister({canisterId: id, wasm: gzipSync(entry.wasm),
    arg: encodeWireInit(entry.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  await pic.installCode({canisterId: id, wasm: gzipSync(entries.baseline.wasm), arg: encodeWireInit(entries.baseline.iface, [])});
  let app = actor(entries.baseline);
  await app.seed(256);
  let expected = await app.snapshot();
  values(expected, 0);
  let stable = await stableImage();
  pass('old_state_populated', {sha256: artifacts.baseline.sha256, entries_per_collection: 256, stable_bytes: stable.length});

  async function rejected(role, pattern) {
    let error;
    try {await upgrade(entries[role]);} catch (caught) {error = String(caught);}
    assert.ok(error, `${role} unexpectedly admitted`);
    assert.match(error, pattern);
    assert.deepEqual(await app.snapshot(), expected, `${role}: retained state rollback`);
    assert.deepEqual(await stableImage(), stable, `${role}: stable bytes rollback`);
    return {artifact: artifacts[role].sha256, error};
  }
  pass('unqualified_rejected', await rejected('unqualified', /root catalog rejected/));
  pass('layout_rejected', await rejected('layout', /root catalog rejected/));
  pass('meaning_rejected', await rejected('meaning', /root catalog rejected/));

  await upgrade(entries.candidate);
  app = actor(entries.candidate);
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await stableImage(), stable);
  pass('forward_keep', {sha256: artifacts.candidate.sha256, from: artifacts.baseline.sha256});
  await app.mutate(1n);
  expected = await app.snapshot();
  values(expected, 1);
  stable = await stableImage();
  pass('fresh_writes', {sha256: artifacts.candidate.sha256, stable_bytes: stable.length});
  let trap;
  try {await app.trap_after_change();} catch (error) {trap = String(error);}
  assert.match(trap ?? '', /intentional composed update rollback/);
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await stableImage(), stable);
  const restore = await rejected('trap', /intentional composed restoration rollback/);
  pass('trap_rollback', {update: trap, restore});

  await upgrade(entries.baseline);
  app = actor(entries.baseline);
  assert.deepEqual(await app.snapshot(), expected);
  assert.deepEqual(await stableImage(), stable);
  await app.mutate(2n);
  expected = await app.snapshot();
  values(expected, 2);
  await upgrade(entries.candidate);
  app = actor(entries.candidate);
  assert.deepEqual(await app.snapshot(), expected);
  pass('reverse_keep', {sha256: artifacts.baseline.sha256, from: artifacts.candidate.sha256,
    old_writes_after_restore: true, forward_again: true});

  await writeFile(result, JSON.stringify({format: 'cdk-rsx-compat-lifecycle-v1', status: 'passed', target,
    baseline_sha256: artifacts.baseline.sha256, candidate_sha256: artifacts.candidate.sha256,
    artifacts, checks, stages, server: {path: binary, sha256: sha(await readFile(binary)), bytes: (await readFile(binary)).length}}, null, 2) + '\n');
} catch (error) {
  await writeFile(result, JSON.stringify({format: 'cdk-rsx-compat-lifecycle-v1', status: 'failed',
    artifacts, checks, stages, error: String(error.stack ?? error)}, null, 2) + '\n');
  throw error;
} finally {
  if (session) await session.shutdown();
}
