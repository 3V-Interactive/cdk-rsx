// Collect installed observations for the native and independent model comparison.
import assert from 'node:assert/strict';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {canisterStatus, createSession, pocketIcSha256} from './session.mjs';

const [artifact, vectors, result, executable, target = 'wasm64-unknown-unknown'] = process.argv.slice(2);
assert.ok(artifact && vectors && result && executable && process.argv.length <= 7,
  'Expected artifact stem, vectors file, result file, PocketIC executable and optional target');
assert.ok(['wasm64-unknown-unknown', 'wasm32-unknown-unknown'].includes(target));
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'The recorded PocketIC executable must start a local server');
const binary = resolve(executable);
const pocketicSha256 = await pocketIcSha256(binary);
const sender = Principal.selfAuthenticating(Uint8Array.of(1));
const image = await loadGeneratedArtifact(artifact, {requireCompletion: true, target});
const {manifest: {wasmSha256, canonicalBuild, sources}, wire} = image;
const fixture = fileURLToPath(new URL('../canisters/rrt-typed-dispatch/Cargo.toml', import.meta.url));
const reducer = fileURLToPath(new URL('../../verification/proofs/typed-dispatch/accounts.rs', import.meta.url));
assert.equal(canonicalBuild.manifest_path, fixture);
assert.ok(sources.some(row => row.path === reducer), 'Shared reducer missing from build sources');
assert.equal(wire.snapshot.mode, 'query');
assert.equal(wire.move_units.mode, 'update');

function u64(value) {
  assert.match(value, /^(0|[1-9][0-9]{0,19})$/);
  const parsed = BigInt(value);
  assert.ok(parsed <= 0xffff_ffff_ffff_ffffn);
  return parsed;
}

function snapshot(values) {
  assert.equal(values.length, 4);
  for (const value of values) assert.equal(typeof value, 'bigint');
  const [from, to, fromTag, toTag] = values.map(String);
  return {from, to, fromTag, toTag};
}

const {cases} = JSON.parse(await readFile(vectors, 'utf8'));
assert.ok(Array.isArray(cases) && cases.length);
const observations = [];
const {pic, shutdown} = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
try {
  for (const [index, {initial, steps}] of cases.entries()) {
    assert.ok(Array.isArray(steps) && steps.length);
    const seed = [initial.from, initial.to, initial.fromTag, initial.toTag].map(u64);
    const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
    await pic.installCode({sender, canisterId, wasm: image.wasm, arg: image.constructor.encode([seed])});
    const installed = () => canisterStatus(pic, canisterId, sender);
    assert.deepEqual(await installed(), {status: {running: null}, moduleHash: wasmSha256});
    const read = async () => snapshot(await callGenerated(pic, canisterId, sender, wire.snapshot, []));
    let previous = initial;
    for (const [step, {amount, trap}] of steps.entries()) {
      assert.equal(typeof trap, 'boolean');
      const before = await read();
      assert.deepEqual(before, previous);
      const update = callGenerated(pic, canisterId, sender, wire.move_units, [u64(amount), trap]);
      let outcome, tentative;
      if (trap) {
        await assert.rejects(update, error => {
          // Accept only the explicit trap reached after successful dispatch.
          const match = /typed-dispatch-applied\[(\d+),(\d+),(\d+),(\d+)\]/.exec(error.message);
          if (!match) return false;
          tentative = snapshot(match.slice(1).map(u64));
          return true;
        });
        outcome = 'Trap';
      } else {
        outcome = (await update).tag;
        assert.ok(['Success', 'Zero', 'Insufficient', 'Overflow'].includes(outcome));
      }
      const after = await read();
      if (trap) {
        assert.notDeepEqual(tentative, before);
        assert.deepEqual(after, before);
      }
      observations.push({case: index, step, before, amount, trap, outcome, applied: tentative ?? after, after});
      previous = after;
    }
    assert.equal((await installed()).moduleHash, wasmSha256);
  }
} finally {
  await shutdown();
}
assert.equal(await pocketIcSha256(binary), pocketicSha256);
await mkdir(dirname(result), {recursive: true});
const report = {schema: 1, target, wasmSha256, pocketicSha256, observations};
await writeFile(result, JSON.stringify(report, null, 2) + '\n', {flag: 'wx'});
