import assert from 'node:assert/strict';
import test from 'node:test';
import {heavyArtifact, assertHeavyProfile} from './artifact.mjs';

const execution = {lto: 'thin', codegen_units: 1, opt_level: 3, panic: 'abort'};
test('ordinary and diagnostic artifacts require their exact execution profile', () => {
  for (const debug_artifacts of [false, true]) {
    const build = {profile: {...execution, strip: debug_artifacts ? 'none' : 'debuginfo'}, debug_artifacts};
    assert.doesNotThrow(() => assertHeavyProfile(build));
    for (const change of [{lto:'full'}, {codegen_units:2}, {opt_level:2}, {panic:'unwind'}, {unexpected:true},
      {strip:debug_artifacts ? 'debuginfo' : 'none'}]) {
      assert.throws(() => assertHeavyProfile({...build, profile:{...build.profile, ...change}}));
    }
    assert.throws(() => assertHeavyProfile({...build, debug_artifacts:undefined}));
    assert.throws(() => assertHeavyProfile({...build, profile:execution}));
  }
});

const wasm = 'a'.repeat(64), raw = 'b'.repeat(64);
const artifact = () => ({format:'rrt-typed-root-artifacts-v1', implementation:'cdk-rsx', app:'rrt',
  sourceUnchangedDuringBuild:true, package:'rrt-fourcans-canister', features:[], wasmSha256:wasm,
  canonicalBuild:{runtime:'typed-root', raw_wasm_sha256:raw,
    manifest_path:'/frozen/benches/rrt/canister/Cargo.toml'}});

test('Heavy16 binds the canonical SDK application and benchmark source tree', () => {
  assert.deepEqual(heavyArtifact(artifact()), {sourceRoot:'/frozen', wasmSha256:wasm, rawWasmSha256:raw});
  for (const change of [m=>{m.format='unknown'}, m=>{m.package='another-canister'},
    m=>{m.canonicalBuild.runtime='heap'}, m=>{m.canonicalBuild.manifest_path='/frozen/elsewhere/Cargo.toml'},
    m=>{m.wasmSha256='bad'}, m=>{m.sourceUnchangedDuringBuild=false}, m=>{m.features=['unknown']}]) {
    const manifest=artifact();change(manifest);assert.throws(()=>heavyArtifact(manifest));
  }
});
