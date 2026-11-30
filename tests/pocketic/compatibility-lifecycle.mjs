// Qualify exact old/new SDK implementations against populated, mixed-engine state.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {dirname, resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {canisterStatus, createSession} from './session.mjs';

const option = name => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value);};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const result = required('result'), binary = required('pocket-ic');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Qualification must start its recorded local PocketIC binary');
const checks = {}, stages = [], artifacts = {};
const controller = Principal.fromUint8Array(Uint8Array.of(1));
const controlsPath = option('frozen-controls');
const frozenControls = controlsPath ? JSON.parse(await readFile(controlsPath, 'utf8')) : {};
let session;

async function artifact(role, target) {
  const path = required(role), stem = path.replace(/\.wasm$/, '');
  const entry = await loadGeneratedArtifact(stem, {requireCompletion: true, target, frozenApp: frozenControls[role]});
  const {manifest, manifestSha256, wasm} = entry;
  assert.equal(manifest.package, 'engine-composition-probe-canister');
  artifacts[role] = {path: stem + '.wasm', sha256: manifest.wasmSha256, bytes: wasm.length,
    manifest: stem + '.manifest.json', manifest_sha256: manifestSha256};
  return entry;
}
function values(state, salt) {
  assert.deepEqual(state.minima.values, Array.from({length: 256}, (_, index) => BigInt(index * 17 + salt * 1009 + 3)));
  assert.deepEqual(state.hylix.keys, Array.from({length: 256}, (_, index) => BigInt(index)));
  assert.deepEqual(state.hylix.values, Array.from({length: 256}, (_, index) => BigInt(index * 31 + salt * 1013 + 7)));
  assert.equal(state.minima.revision, BigInt(salt));
  assert.equal(state.hylix.revision, BigInt(salt));
  assert.equal(state.minima.previous_valid, false);
  const length = salt % 2 === 0 ? 100_000 : 6000;
  assert.deepEqual(Array.from(state.hylix.blob), Array.from({length}, (_, index) => (index + salt) % 251));
}
function pass(name, detail) {checks[name] = true; stages.push({stage: name, ...detail}); console.log(name);}

await mkdir(dirname(result), {recursive: true});
try {
  const target = JSON.parse(await readFile(required('baseline').replace(/\.wasm$/, '.manifest.json'), 'utf8'))
    .canonicalBuild.target;
  assert.ok(['wasm32-unknown-unknown', 'wasm64-unknown-unknown'].includes(target));
  const entries = {};
  for (const role of ['baseline', 'candidate', 'layout', 'meaning', 'unqualified', 'trap']) entries[role] = await artifact(role, target);
  assert.notEqual(artifacts.baseline.sha256, artifacts.candidate.sha256, 'Must test distinct compiled implementations');
  for (const entry of Object.values(entries)) {
    assert.deepEqual(entry.descriptor, entries.baseline.descriptor, 'Identical public schema for all implementations');
  }
  assert.equal(entries.candidate.manifest.canonicalBuild.compatibility.status, 'candidate');
  assert.equal(entries.unqualified.manifest.canonicalBuild.compatibility.status, 'approved');
  session = await createSession({binary, subnets: 1, stateDirectory: tmpdir()});
  const {pic} = session;
  const call = (id, entry, name, ...args) => callGenerated(pic, id, controller, entry.wire[name], args);
  const stableImage = async id => Buffer.from(await pic.getStableMemory(id));
  const upgrade = (id, entry) => pic.upgradeCanister({canisterId: id, sender: controller, wasm: gzipSync(entry.wasm),
    arg: entry.constructor.encode([null]),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  async function populate(entry) {
    const id = await pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, sender: controller, wasm: gzipSync(entry.wasm), arg: entry.constructor.encode([null])});
    await call(id, entry, 'seed', 256);
    return id;
  }
  const id = await populate(entries.baseline);
  let expected = await call(id, entries.baseline, 'snapshot');
  values(expected, 0);
  let stable = await stableImage(id);
  pass('old_state_populated', {sha256: artifacts.baseline.sha256, entries_per_collection: 256, stable_bytes: stable.length});

  async function rejected(role, source, pattern) {
    const fresh = await populate(entries[role]);
    await call(fresh, entries[role], 'mutate', 1n);
    values(await call(fresh, entries[role], 'snapshot'), 1);
    const id = await populate(source);
    await call(id, source, 'mutate', 1n);
    const snapshot = await call(id, source, 'snapshot');
    values(snapshot, 1);
    const stable = await stableImage(id);
    const status = await canisterStatus(pic, id, controller);
    let error;
    await assert.rejects(upgrade(id, entries[role]), reject => {
      error = String(reject);
      assert.match(error, pattern);
      return true;
    });
    assert.deepEqual(await canisterStatus(pic, id, controller), status, `${role}: original module and status`);
    assert.deepEqual(await call(id, source, 'snapshot'), snapshot, `${role}: retained state rollback`);
    assert.deepEqual(await stableImage(id), stable, `${role}: stable bytes rollback`);
    await call(id, source, 'mutate', 2n);
    values(await call(id, source, 'snapshot'), 2);
    return {artifact: artifacts[role].sha256, fresh_install: true, error};
  }
  pass('unqualified_rejected', await rejected('unqualified', entries.baseline, /root catalog rejected/));
  pass('layout_rejected', await rejected('layout', entries.baseline, /root catalog rejected/));
  pass('meaning_rejected', await rejected('meaning', entries.baseline, /root catalog rejected/));

  await upgrade(id, entries.candidate);
  assert.equal((await canisterStatus(pic, id, controller)).moduleHash, artifacts.candidate.sha256);
  assert.deepEqual(await call(id, entries.baseline, 'snapshot'), expected);
  assert.deepEqual(await stableImage(id), stable);
  pass('forward_keep', {sha256: artifacts.candidate.sha256, from: artifacts.baseline.sha256});
  await call(id, entries.baseline, 'mutate', 1n);
  expected = await call(id, entries.candidate, 'snapshot');
  values(expected, 1);
  stable = await stableImage(id);
  pass('fresh_writes', {sha256: artifacts.candidate.sha256, stable_bytes: stable.length});
  let trap;
  try {await call(id, entries.candidate, 'trap_after_change');} catch (error) {trap = String(error);}
  assert.match(trap ?? '', /intentional composed update rollback/);
  assert.deepEqual(await call(id, entries.candidate, 'snapshot'), expected);
  assert.deepEqual(await stableImage(id), stable);
  const restore = await rejected('trap', entries.candidate, /intentional composed restoration rollback/);
  pass('trap_rollback', {update: trap, restore});

  await upgrade(id, entries.baseline);
  assert.equal((await canisterStatus(pic, id, controller)).moduleHash, artifacts.baseline.sha256);
  assert.deepEqual(await call(id, entries.candidate, 'snapshot'), expected);
  assert.deepEqual(await stableImage(id), stable);
  await call(id, entries.candidate, 'mutate', 2n);
  expected = await call(id, entries.baseline, 'snapshot');
  values(expected, 2);
  pass('reverse_keep', {sha256: artifacts.baseline.sha256, from: artifacts.candidate.sha256,
    old_writes_after_restore: true});

  const server = await readFile(binary);
  await writeFile(result, JSON.stringify({format: 'cdk-rsx-compat-lifecycle-v1', status: 'passed', target,
    baseline_sha256: artifacts.baseline.sha256, candidate_sha256: artifacts.candidate.sha256,
    artifacts, checks, stages, server: {path: binary, sha256: sha(server), bytes: server.length}}, null, 2) + '\n');
} catch (error) {
  await writeFile(result, JSON.stringify({format: 'cdk-rsx-compat-lifecycle-v1', status: 'failed',
    artifacts, checks, stages, error: String(error.stack ?? error)}, null, 2) + '\n');
  throw error;
} finally {
  if (session) await session.shutdown();
}
