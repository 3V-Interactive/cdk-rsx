import assert from 'node:assert/strict';
import test from 'node:test';
import {heavyArtifact} from './heavy-artifact.mjs';

const wasm = 'a'.repeat(64), raw = 'b'.repeat(64);
const heap = () => ({
  format: 'hrrt-heap-artifacts-v1', app: 'fourcans', implementation: 'hrrt-ordinary-heap',
  sourceUnchangedDuringBuild: true, stateLoss: 'Upgrades are unsupported and discard heap state.',
  commands: [['cargo', 'build', '--locked', '--offline', '-p', 'hrrt-fourcans-canister', '--lib',
    '--release', '--target', 'wasm64-unknown-unknown', '-Zbuild-std=std,panic_abort']],
  sources: [{path: '/frozen/hrrt/bench/fourcans/Cargo.toml'}],
  outputs: [{path: '/artifacts/reactor_cell.wasm', sha256: wasm},
    {path: '/artifacts/reactor_cell.raw.wasm', sha256: raw}],
});

test('heap qualification keeps its real artifact and source contracts', () => {
  assert.deepEqual(heavyArtifact(heap()), {heap: true, family: 'hrrt', sourceRoot: '/frozen',
    wasmSha256: wasm, rawWasmSha256: raw});
});

test('heap metadata cannot claim Store persistence or omit the actual Wasm build', () => {
  for (const change of [
    m => {m.canonicalBuild = {runtime: 'typed-root'}},
    m => {m.commands[0][m.commands[0].indexOf('--target') + 1] = 'wasm32-unknown-unknown'},
    m => {m.commands[0].push('--features', 'instruction-profile')},
    m => {m.pageProfile = {}},
    m => {m.outputs.pop()},
  ]) {
    const manifest = heap();
    change(manifest);
    assert.throws(() => heavyArtifact(manifest));
  }
});

test('Nyxus and Hylix retain separate persistent source families', () => {
  for (const family of ['rrt', 'rrts']) {
    const manifest = {format: 'rrt-typed-root-artifacts-v1', implementation: 'cdk-rsx',
      app: 'fourcans', sourceUnchangedDuringBuild: true, features: [],
      package: `${family}-fourcans-canister`, wasmSha256: wasm,
      canonicalBuild: {runtime: 'typed-root', raw_wasm_sha256: raw,
        manifest_path: `/frozen/${family}/bench/fourcans/Cargo.toml`}};
    assert.equal(heavyArtifact(manifest).family, family);
    manifest.package = 'hrrt-fourcans-canister';
    assert.throws(() => heavyArtifact(manifest));
  }
});
