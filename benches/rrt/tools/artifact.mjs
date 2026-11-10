import assert from 'node:assert/strict';
import {basename, dirname, isAbsolute, join, resolve} from 'node:path';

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

// Runtime generation may use a run-owned directory outside the artifact bundle.
// Only the exact selected pair may use those locations in a live qualification.
export function artifactOutputPath(buildDir, manifest, row, archivedMetadata = false) {
  if (!archivedMetadata) {
    for (const record of [manifest.wireRuntime?.module, manifest.wireRuntime?.codec]) {
      if (record && row.path === record.path) {
        assert.deepEqual(row, record, 'Selected runtime output must match its manifest record');
        assert.ok(isAbsolute(record.path), 'Selected runtime output must have an absolute path');
        return record.path;
      }
    }
  }
  return join(buildDir, basename(row.path));
}
