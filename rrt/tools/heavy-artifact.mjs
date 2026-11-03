import assert from 'node:assert/strict';
import {dirname, join, resolve} from 'node:path';

// Diagnostic stripping is recorded separately from the four execution-profile
// controls. Older canonical receipts omit it; explicit values must match mode.
export function assertHeavyProfile(build) {
  const {strip, ...execution} = build.profile;
  assert.deepEqual(execution, {lto: 'thin', codegen_units: 1, opt_level: 3, panic: 'abort'});
  if (Object.hasOwn(build.profile, 'strip')) {
    assert.equal(typeof build.debug_artifacts, 'boolean', 'Explicit strip requires canonical debug mode');
    assert.equal(strip, build.debug_artifacts ? 'none' : 'debuginfo');
  }
}

// These are the current persistent and heap implementations of one workload.
// Heap artifacts carry no Store catalog, KEEP preparation or upgrade contract.
export function heavyArtifact(manifest) {
  assert.equal(manifest.app, 'fourcans');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  let heap, family, manifestPath, wasmSha256, rawWasmSha256;
  if (manifest.format === 'rrt-typed-root-artifacts-v1') {
    assert.equal(manifest.implementation, 'cdk-rsx');
    assert.ok([[], ['tripwire'], ['tripwire', 'tripwire-workload']].some(features => JSON.stringify(features) === JSON.stringify(manifest.features)), 'Select one exact benchmark codec image');
    const families = {'rrt-fourcans-canister': 'rrt', 'rrts-fourcans-canister': 'rrts'};
    family = families[manifest.package];
    assert.ok(family, 'Unknown persistent workload family');
    assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
    manifestPath = manifest.canonicalBuild.manifest_path;
    wasmSha256 = manifest.wasmSha256;
    rawWasmSha256 = manifest.canonicalBuild.raw_wasm_sha256;
    heap = false;
  } else {
    assert.equal(manifest.format, 'hrrt-heap-artifacts-v1');
    assert.equal(manifest.implementation, 'hrrt-ordinary-heap');
    assert.equal(manifest.canonicalBuild, undefined, 'Heap artifacts have no Store contract');
    assert.equal(manifest.pageProfile, undefined, 'Ordinary Heavy16 excludes Wasm probes');
    assert.ok(manifest.stateLoss.includes('Upgrades are unsupported'));
    assert.ok(manifest.commands.every(args => !args.includes('--features') && !args.includes('--page-profile')));
    const build = manifest.commands.find(args => args[1] === 'build' && args.includes('--lib'));
    assert.ok(build, 'Heap artifact needs its actual Wasm build command');
    assert.equal(build[build.indexOf('-p') + 1], 'hrrt-fourcans-canister');
    assert.equal(build[build.indexOf('--target') + 1], 'wasm64-unknown-unknown');
    assert.ok(build.includes('--release') && build.includes('-Zbuild-std=std,panic_abort'));
    const manifests = manifest.sources.filter(row => row.path.endsWith('/hrrt/bench/fourcans/Cargo.toml'));
    assert.equal(manifests.length, 1);
    manifestPath = manifests[0].path;
    const outputHash = name => {
      const rows = manifest.outputs.filter(row => row.path.endsWith(`/${name}`));
      assert.equal(rows.length, 1);
      return rows[0].sha256;
    };
    wasmSha256 = outputHash('reactor_cell.wasm');
    rawWasmSha256 = outputHash('reactor_cell.raw.wasm');
    heap = true;
    family = 'hrrt';
  }
  assert.match(wasmSha256, /^[0-9a-f]{64}$/);
  assert.match(rawWasmSha256, /^[0-9a-f]{64}$/);
  const sourceRoot = resolve(dirname(manifestPath), '../../..');
  assert.equal(manifestPath, join(sourceRoot, family, 'bench/fourcans/Cargo.toml'));
  return {heap, family, sourceRoot, wasmSha256, rawWasmSha256};
}
