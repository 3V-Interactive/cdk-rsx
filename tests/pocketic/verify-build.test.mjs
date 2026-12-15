import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, mkdtemp, rm, symlink, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {basename, dirname, join} from 'node:path';
import test from 'node:test';
import {gzipSync} from 'node:zlib';
import {loadGeneratedArtifact} from './generated-artifact.mjs';

async function put(path, contents) {
  await mkdir(dirname(path), {recursive: true});
  await writeFile(path, contents);
  const bytes = Buffer.from(contents);
  return {path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex')};
}

async function fixture(t, {legacyConstructor = false, rustCli = false} = {}) {
  const root = await mkdtemp(join(tmpdir(), 'rsx-frozen-build-'));
  t.after(() => rm(root, {recursive: true, force: true}));
  const appRoot = join(root, 'app'), frozenRoot = join(root, 'v1');
  const stem = join(appRoot, 'out', 'example');
  const appCargo = '[package]\nname = "example"\nversion = "0.1.0"\n';
  const v1 = 'fn example() {}';
  const appManifest = await put(join(appRoot, 'Cargo.toml'), appCargo);
  const appSource = await put(join(appRoot, 'src/lib.rs'), v1);
  const frozenSource = await put(join(frozenRoot, 'src/lib.rs'), v1);
  await put(join(frozenRoot, 'Cargo.toml'), appCargo);

  const sdkRoot = join(appRoot, 'sdk');
  const liveFiles = {
    'sdk/src/lib.rs': 'original SDK',
    'sdk-helper/src/lib.rs': 'original SDK dependency',
    'app-generator/src/lib.rs': 'original producer',
    'toolchain/bin/rustc': 'original compiler',
    'toolchain/rust-src/library/core/src/lib.rs': 'original standard library',
    'node': 'original runtime',
    'cache/config.toml': 'original registry configuration',
    'vendor/registry-lib/src/lib.rs': 'original registry dependency',
  };
  const liveRecords = new Map();
  for (const [name, contents] of Object.entries(liveFiles)) {
    liveRecords.set(name, await put(join(appRoot, name), contents));
    await put(join(frozenRoot, name), contents);
  }
  const app = {workspace_root: appRoot, packages: [{
    source: null, name: 'app-generator', version: '0.1.0',
    manifest_path: join(appRoot, 'app-generator/Cargo.toml'),
  }, {
    source: 'registry+https://github.com/rust-lang/crates.io-index', name: 'registry-lib', version: '0.1.0',
    manifest_path: join(appRoot, 'vendor/registry-lib/Cargo.toml'),
  }]};
  const sdk = {workspace_root: sdkRoot, packages: [{
    source: null, manifest_path: join(appRoot, 'sdk-helper/Cargo.toml'),
  }]};
  const producer = {source: null, name: 'app-generator', version: '0.1.0'};
  const tooling = rustCli
    ? {format: 'cdk-rsx-cli-tooling-v1', local_producers: [{package: producer}]}
    : {format: 'cdk-rsx-compat-tooling-v1', local_packages: [producer]};
  const wasm = await put(stem + '.wasm', Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]));
  const init = {request: {k: 'tuple', items: [{k: 'unit'}]}, requestBytes: 40,
    ...(legacyConstructor ? {requestNodes: 3, requestDepth: 2} : {})};
  const initContract = {schema: init.request, bytes: 40,
    ...(legacyConstructor ? {nodes: 3, depth: 2} : {})};
  const manifest = {
    format: 'cdk-rsx-typed-root-artifacts-v1',
    sourceUnchangedDuringBuild: true,
    wasmSha256: wasm.sha256,
    canonicalBuild: {
      target: 'wasm64-unknown-unknown',
      manifest_path: appManifest.path,
      compiler_path: liveRecords.get('toolchain/bin/rustc').path,
      wire_runtime_transform: liveRecords.get('node'),
      rustflags: [
        `--remap-path-prefix=${sdkRoot}=/icrustmem`,
        `--remap-path-prefix=${join(appRoot, 'cache')}=/cargo`,
        `--remap-path-prefix=${join(appRoot, 'toolchain/rust-src')}=/rust-src`,
      ],
      compatibility: {tooling: {inputs: tooling}},
    },
    sources: [appManifest, appSource, ...liveRecords.values()],
    outputs: [
      wasm,
      await put(stem + '.wire.json', JSON.stringify({constructor: init, types: {}})),
      await put(stem + '.wire.ts', 'export const clientVersion = 1;\n'),
      await put(stem + '.wire.runtime.mjs',
        'export {createPayloadCodec} from "./example.wire.codec.mjs";\n'),
      await put(stem + '.wire.codec.mjs', `import assert from 'node:assert/strict';
export const createPayloadCodec = contract => {
  assert.deepEqual(contract, ${JSON.stringify(initContract)});
  return contract;
};\n`),
      await put(stem + '.metadata.json.gz', gzipSync(JSON.stringify([app, sdk]))),
      await put(stem + '.source-archive.json.gz', gzipSync(JSON.stringify({files: [appSource]}))),
    ],
  };
  const marker = stem + '.SHA256SUMS';
  async function complete() {
    const record = await put(stem + '.manifest.json', JSON.stringify(manifest));
    const checksums = [...manifest.outputs, record].map(row => `${row.sha256}  ${basename(row.path)}\n`).join('');
    await put(marker, checksums);
    return record;
  }
  await complete();
  const live = await loadGeneratedArtifact(stem, {requireCompletion: true});
  const frozenApp = {sourceRoot: frozenRoot, manifestSha256: live.manifestSha256};
  await put(appSource.path, 'fn example_with_new_fields() {}');

  return {root, appRoot, stem, live, frozenApp, frozenSource, marker, manifest, liveFiles, complete, v1};
}

test('a completed V1 loads against its frozen sources while ordinary verification rejects source edits', async t => {
  const f = await fixture(t);
  await assert.rejects(loadGeneratedArtifact(f.stem), /Build inputs or outputs changed/);
  const frozen = await loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp});
  assert.equal(frozen.manifestSha256, f.live.manifestSha256);
  assert.equal(frozen.filesChecked, f.live.filesChecked);
  assert.deepEqual(frozen.hashes, f.live.hashes);
  assert.equal(frozen.wire.clientVersion, 1);
  assert.deepEqual(frozen.constructor, {schema: frozen.descriptor.constructor.request, bytes: 40});
});

test('a frozen legacy constructor uses its recorded node and depth bounds', async t => {
  const f = await fixture(t, {legacyConstructor: true});
  const frozen = await loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp});
  assert.deepEqual(frozen.constructor, {schema: frozen.descriptor.constructor.request, bytes: 40, nodes: 3, depth: 2});
});

test('frozen verification requires a saved manifest and its complete original checksum marker', async t => {
  const f = await fixture(t);
  const load = frozenApp => loadGeneratedArtifact(f.stem, {frozenApp});
  await assert.rejects(load({sourceRoot: f.frozenApp.sourceRoot}), /saved manifestSha256/);
  await assert.rejects(load({...f.frozenApp, sourceRoot: f.appRoot}), /separate directory/);
  await assert.rejects(load({...f.frozenApp, sourceRoot: f.frozenSource.path}), /separate directory/);
  f.manifest.note = 'Rewritten receipt, including a new matching checksum marker';
  await f.complete();
  await assert.rejects(load(f.frozenApp), /differs from the saved manifestSha256/);
  delete f.manifest.note;
  await f.complete();
  await put(f.marker, `${f.live.manifestSha256}  ${basename(f.stem)}.manifest.json\n`);
  await assert.rejects(load(f.frozenApp), /completion checksum must cover/);
});

test('frozen verification refuses changed inputs and source symlinks outside the snapshot', async t => {
  const f = await fixture(t);
  const load = () => loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp});
  await put(f.frozenSource.path, 'fn incorrect() {}');
  await assert.rejects(load(), /Build inputs or outputs changed/);
  await rm(f.frozenSource.path);
  const outside = await put(join(f.root, 'outside.rs'), f.v1);
  await symlink(outside.path, f.frozenSource.path);
  await assert.rejects(load(), /Frozen source escapes sourceRoot/);
});

test('all supplied SDK, compiler, producer, runtime, and registry inputs keep their original paths', async t => {
  for (const [name, rustCli] of [['Python', false], ['Rust CLI', true]]) {
    await t.test(name, async t => {
      const f = await fixture(t, {rustCli});
      await loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp});
      for (const [file, contents] of Object.entries(f.liveFiles)) {
        const live = join(f.appRoot, file);
        await put(live, 'changed');
        await assert.rejects(loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp}), error => {
          assert.ok(error.message.endsWith(live));
          return true;
        });
        await put(live, contents);
      }
    });
  }
});

test('frozen verification refuses unknown or malformed producer inventories', async t => {
  for (const tooling of [
    {format: 'unknown', local_packages: []},
    {format: 'cdk-rsx-cli-tooling-v1', local_producers: [{}]},
    {format: 'cdk-rsx-cli-tooling-v1', local_producers: [{package: {name: 'app-generator'}}]},
  ]) {
    const f = await fixture(t, {rustCli: true});
    f.manifest.canonicalBuild.compatibility.tooling.inputs = tooling;
    const {sha256} = await f.complete();
    const frozenApp = {...f.frozenApp, manifestSha256: sha256};
    await assert.rejects(loadGeneratedArtifact(f.stem, {frozenApp}), /Invalid local producer inventory/);
  }
});

test('outputs, including the source archive and metadata, keep their original paths and hashes', async t => {
  for (const suffix of ['.wire.ts', '.source-archive.json.gz', '.metadata.json.gz']) {
    await t.test(suffix, async t => {
      const f = await fixture(t);
      const output = f.stem + suffix;
      await put(output, 'tampered');
      await assert.rejects(loadGeneratedArtifact(f.stem, {frozenApp: f.frozenApp}),
        {message: `Build inputs or outputs changed; rebuild the selected artifacts:\n${output}`});
    });
  }
});
