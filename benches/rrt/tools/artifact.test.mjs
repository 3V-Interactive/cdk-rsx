import assert from 'node:assert/strict';
import test from 'node:test';
import {heavyArtifact, assertHeavyProfile, artifactOutputPath} from './artifact.mjs';
import {mkdtemp, mkdir, readFile, rm, unlink, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';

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


test('live audit reads the selected runtime pair outside the bundle without using ambient copies', async () => {
  const root = await mkdtemp(join(tmpdir(), 'rrt runtime output '));
  try {
    const buildDir = join(root, 'artifact'), runtimeDir = join(root, 'selected runtime');
    await mkdir(buildDir); await mkdir(runtimeDir);
    const runtime = {};
    for (const [kind, name] of [['module', 'wire-runtime.mjs'], ['codec', 'wire-codec.mjs']]) {
      const bytes = Buffer.from('selected ' + kind);
      const record = {path:join(runtimeDir, name), bytes:bytes.length,
        sha256:createHash('sha256').update(bytes).digest('hex')};
      runtime[kind] = record;
      await writeFile(record.path, bytes);
      await writeFile(join(buildDir, name), 'unrelated stale generated output');
    }
    const manifest = {wireRuntime:runtime};
    for (const record of Object.values(runtime)) {
      const bytes = await readFile(artifactOutputPath(buildDir, manifest, record));
      assert.equal(bytes.length, record.bytes);
      assert.equal(createHash('sha256').update(bytes).digest('hex'), record.sha256);
      await unlink(record.path);
      await assert.rejects(readFile(artifactOutputPath(buildDir, manifest, record)), {code:'ENOENT'});
    }
  } finally {await rm(root, {recursive:true, force:true})}
});

test('runtime locations require exact declared records; other outputs stay in the bundle', () => {
  const module = {path:'/run/private/wire-runtime.mjs', bytes:10, sha256:'a'.repeat(64)};
  const manifest = {wireRuntime:{module}};
  assert.throws(() => artifactOutputPath('/artifact', manifest, {...module, bytes:11}));
  assert.throws(() => artifactOutputPath('/artifact', {wireRuntime:{module:{...module,path:'relative.mjs'}}},
    {...module,path:'relative.mjs'}));
  assert.equal(artifactOutputPath('/artifact', manifest, {path:'/somewhere/ordinary.wasm'}), '/artifact/ordinary.wasm');
  assert.equal(artifactOutputPath('/artifact', manifest, {path:'/somewhere/wire-codec.mjs'}), '/artifact/wire-codec.mjs');
});

test('archived metadata explicitly retains copied-output resolution', () => {
  const module = {path:'/original/run/wire-runtime.mjs', bytes:10, sha256:'a'.repeat(64)};
  assert.equal(artifactOutputPath('/archive/artifact', {wireRuntime:{module}}, module, true),
    '/archive/artifact/wire-runtime.mjs');
});
