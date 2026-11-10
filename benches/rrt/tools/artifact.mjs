import assert from 'node:assert/strict';
import {dirname, join, resolve} from 'node:path';

export function assertHeavyProfile(build) {
  const {strip, ...execution} = build.profile;
  assert.deepEqual(execution, {lto: 'thin', codegen_units: 1, opt_level: 3, panic: 'abort'});
  assert.equal(typeof build.debug_artifacts, 'boolean', 'Canonical debug mode is required');
  assert.equal(strip, build.debug_artifacts ? 'none' : 'debuginfo');
}

export function heavyArtifact(manifest) {
  assert.equal(manifest.app, 'rrt');
  assert.equal(manifest.format, 'rrt-typed-root-artifacts-v1');
  assert.equal(manifest.implementation, 'cdk-rsx');
  assert.equal(manifest.package, 'rrt-fourcans-canister');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.ok([[], ['tripwire'], ['tripwire', 'tripwire-workload']].some(
    features => JSON.stringify(features) === JSON.stringify(manifest.features)),
    'Select one exact benchmark codec image');
  assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
  const manifestPath = manifest.canonicalBuild.manifest_path;
  const sourceRoot = resolve(dirname(manifestPath), '../../..');
  assert.equal(manifestPath, join(sourceRoot, 'benches/rrt/canister/Cargo.toml'));
  const wasmSha256 = manifest.wasmSha256;
  const rawWasmSha256 = manifest.canonicalBuild.raw_wasm_sha256;
  assert.match(wasmSha256, /^[0-9a-f]{64}$/);
  assert.match(rawWasmSha256, /^[0-9a-f]{64}$/);
  return {sourceRoot, wasmSha256, rawWasmSha256};
}
