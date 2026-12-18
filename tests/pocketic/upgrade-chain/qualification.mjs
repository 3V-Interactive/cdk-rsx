// Actual installed lifecycle gate for the frozen release-chain starter apps.
import assert from 'node:assert/strict';
import {expectedDescriptor} from './shared.mjs';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from '../generated-artifact.mjs';
import {canisterStatus, createSession} from '../session.mjs';

const roles = ['baseline', 'candidate', 'layout', 'meaning', 'unqualified', 'trap'];
function option(name) {
  const flag = `--${name}`;
  const joined = process.argv.find(arg => arg.startsWith(flag + '='));
  if (joined !== undefined) return joined.slice(flag.length + 1);
  const index = process.argv.indexOf(flag);
  return index < 0 ? undefined : process.argv[index + 1];
}
function required(name) {
  const value = option(name);
  assert.ok(value, `missing --${name}=...`);
  return resolve(value);
}

const binary = required('pocket-ic');
const result = required('result');
const mutationProbe = 'qualification_write_then_trap';
const trapText = option('trap-text') ?? 'SDK release qualification mutation rollback';
const controller = Principal.selfAuthenticating(Uint8Array.of(1));
const keep = {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]};
const artifacts = {}, checks = {}, stages = [], entries = {};
const report = {format: 'cdk-rsx-compat-lifecycle-v1', status: 'failed', artifacts, checks, stages};
let session;
let failure;

function stem(role) {
  const path = required(role);
  assert.ok(path.endsWith('.wasm'), `expected a prepared .wasm for ${role}`);
  return path.slice(0, -5);
}

async function fileRecord(path) {
  const hash = createHash('sha256');
  let bytes = 0;
  for await (const chunk of createReadStream(path)) {
    hash.update(chunk);
    bytes += chunk.length;
  }
  return {path, sha256: hash.digest('hex'), bytes};
}

function pass(stage, detail) {
  checks[stage] = true;
  stages.push({stage, ...detail});
  console.log(stage);
}

function checkedProgress(check) {
  const counts = JSON.parse(check);
  for (const key of ['retained', 'added', 'total', 'clients']) {
    assert.ok(Number.isSafeInteger(counts[key]) && counts[key] > 0, `invalid ${key}: ${check}`);
  }
  assert.equal(counts.total, counts.retained + counts.added);
  assert.ok(counts.clients >= 2, 'must use original and successor generated clients');
  return counts;
}

try {
  assert.ok(!process.env.RRT_PIC_SERVER_URL, 'qualification must start the pinned local PocketIC');
  const scenario = await import(pathToFileURL(required('scenario')));
  for (const name of ['seed', 'check', 'verify', 'rollback']) assert.equal(typeof scenario[name], 'function');
  const frozenPath = option('frozen-controls');
  const frozen = frozenPath ? JSON.parse(await readFile(frozenPath, 'utf8')) : {};
  assert.ok(Object.keys(frozen).every(role => roles.slice(2).includes(role)), 'unknown frozen control role');
  const baselineManifest = JSON.parse(await readFile(stem('baseline') + '.manifest.json', 'utf8'));
  const {target} = baselineManifest.canonicalBuild;
  assert.ok(['wasm32-unknown-unknown', 'wasm64-unknown-unknown'].includes(target));
  report.target = target;
  report.server = await fileRecord(binary);
  for (const role of roles) {
    const path = stem(role);
    const image = await loadGeneratedArtifact(path, {requireCompletion: true, target, frozenApp: frozen[role]});
    entries[role] = image;
    assert.equal(image.manifest.package, baselineManifest.package, `different app for ${role}`);
    const descriptor = image.descriptor;
    const expected = expectedDescriptor(entries.baseline, image);
    if (role === 'trap') {
      const probes = descriptor.methods.filter(method => method.name === mutationProbe);
      assert.equal(probes.length, 1, 'trap companion needs its dedicated mutation probe');
      assert.equal(probes[0].mode, 'update');
      const methods = descriptor.methods.filter(method => method.name !== mutationProbe);
      assert.deepEqual({...descriptor, methods}, expected, 'trap companion changed an existing method');
    } else {
      assert.deepEqual(descriptor, expected, `${role} changed the public schema`);
    }
    artifacts[role] = {path: path + '.wasm', sha256: image.hashes['.wasm'], bytes: image.wasm.length,
      manifest: path + '.manifest.json', manifest_sha256: image.manifestSha256};
  }
  assert.equal(new Set(roles.map(role => artifacts[role].sha256)).size, roles.length,
    'qualification needs distinct old, successor and control executables');
  assert.equal(entries.candidate.manifest.canonicalBuild.compatibility.status, 'candidate');
  assert.equal(entries.unqualified.manifest.canonicalBuild.compatibility.status, 'approved');
  report.baseline_sha256 = artifacts.baseline.sha256;
  report.candidate_sha256 = artifacts.candidate.sha256;
  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  const stable = async id => Buffer.from(await pic.getStableMemory(id));
  async function expectModule(id, image) {
    assert.equal((await canisterStatus(pic, id, controller)).moduleHash, image.hashes['.wasm']);
  }
  function context(test, current, previous, phase) {
    const {id: canisterId, baseline, state} = test;
    const callAs = (actor, image, name, ...args) => {
      assert.ok(image.wire[name]?.encodeRequest, `missing generated method ${name}`);
      return callGenerated(pic, canisterId, actor, image.wire[name], args);
    };
    return {pic, canisterId, sender: controller, baseline, current, previous, state,
      callAs, call: (...args) => callAs(controller, ...args), phase};
  }
  async function args(ctx, image, step) {
    const values = scenario.args ? await scenario.args({...ctx, image, step}) : [null];
    return image.constructor.encode(values);
  }
  async function populate(image) {
    const id = await pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000n});
    const test = {id, baseline: image};
    const ctx = context(test, image, null, 'seed');
    await pic.installCode({canisterId: id, sender: controller, wasm: image.wasm, arg: await args(ctx, image, 0)});
    await expectModule(id, image);
    test.state = await scenario.seed(ctx);
    await scenario.check(context(test, image, null, 'check'));
    return test;
  }
  async function upgrade(test, from, image, step) {
    const ctx = context(test, image, from, 'verify');
    return pic.upgradeCanister({canisterId: test.id, sender: controller, wasm: image.wasm,
      arg: await args(ctx, image, step), upgradeModeOptions: keep});
  }
  async function rejected(test, from, role, text) {
    const saved = await stable(test.id);
    const status = await canisterStatus(pic, test.id, controller);
    assert.equal(status.moduleHash, from.hashes['.wasm']);
    let error;
    await assert.rejects(upgrade(test, from, entries[role], 1), reason => {
      error = String(reason);
      assert.ok(error.includes(text), `${role} did not reach expected guard: ${error}`);
      return true;
    });
    assert.deepEqual(await canisterStatus(pic, test.id, controller), status, `${role} replaced the running module`);
    assert.deepEqual(await stable(test.id), saved, `${role} changed retained stable bytes`);
    const ctx = context(test, from, null, 'rollback');
    await scenario.check(ctx);
    const check = await scenario.rollback({...ctx, candidate: entries[role], expectedRejection: text});
    assert.equal(typeof check, 'string');
    assert.ok(check.length > 0, `${role} lacks state and post-rejection write evidence`);
    return {artifact: artifacts[role].sha256, error, check};
  }

  const test = await populate(entries.baseline);
  pass('old_state_populated', {sha256: artifacts.baseline.sha256});
  for (const role of ['unqualified', 'layout', 'meaning']) {
    // Prove the deliberately incompatible probe itself works on a fresh install.
    await populate(entries[role]);
    const rejection = await rejected(await populate(entries.baseline), entries.baseline, role, 'root catalog rejected');
    pass(`${role}_rejected`, {...rejection, fresh_install: true});
  }
  await upgrade(test, entries.baseline, entries.candidate, 1);
  await expectModule(test.id, entries.candidate);
  const forward = context(test, entries.candidate, entries.baseline, 'verify');
  await scenario.check({...forward, step: 1});
  pass('forward_keep', {sha256: artifacts.candidate.sha256, from: artifacts.baseline.sha256});
  const added = checkedProgress(await scenario.verify({...forward, step: 1}));
  pass('fresh_writes', {sha256: artifacts.candidate.sha256, ...added});

  // Both paths must reach the deliberate post-write trap. Do not mix the
  // control's mutations and recovery writes into the positive chain.
  const trapping = await populate(entries.trap);
  const trapContext = context(trapping, entries.trap, null, 'check');
  if (entries.trap.wire.set_dispatch_paused) {
    const dispatch = await trapContext.call(entries.trap, 'set_dispatch_paused', false);
    assert.equal(dispatch.paused, false);
  }
  const before = await stable(trapping.id);
  const trapStatus = await canisterStatus(pic, trapping.id, controller);
  let update;
  await assert.rejects(trapContext.call(entries.trap, mutationProbe), reason => {
    update = String(reason);
    assert.ok(update.includes(trapText), `did not reach the post-write update trap: ${update}`);
    return true;
  });
  assert.deepEqual(await canisterStatus(pic, trapping.id, controller), trapStatus);
  assert.deepEqual(await stable(trapping.id), before);
  await scenario.check(trapContext);
  const restore = await rejected(await populate(entries.candidate), entries.candidate, 'trap', trapText);
  pass('trap_rollback', {update, restore, stable_unchanged: true});

  await upgrade(test, entries.candidate, entries.baseline, 2);
  await expectModule(test.id, entries.baseline);
  const reverse = context(test, entries.baseline, entries.candidate, 'verify');
  await scenario.check({...reverse, step: 2});
  const cumulative = checkedProgress(await scenario.verify({...reverse, step: 2}));
  assert.equal(cumulative.retained, added.total, 'reverse must check the forward hop writes');
  pass('reverse_keep', {sha256: artifacts.baseline.sha256, from: artifacts.candidate.sha256, ...cumulative});
} catch (error) {
  failure = error;
} finally {
  try {
    await session?.shutdown();
  } catch (error) {
    failure ??= error;
  }
  if (failure) report.error = String(failure.stack ?? failure);
  else report.status = 'passed';
  await writeFile(result, JSON.stringify(report, null, 2) + '\n', {flag: 'wx'});
}
if (failure) throw failure;
