import assert from 'node:assert/strict';
import {mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {gzipSync} from 'node:zlib';
import {loadArtifact, loadPqArtifact, parseSourceArchive, sha} from './artifacts.mjs';

async function fixture(directory, extraEndpoints = [], extraOverrides = {}, pqBits) {
  const stem = 'fixture', source = Buffer.from('archived source, not live checkout');
  const sources = [{path: '/recorded/crypto/src/lib.rs', bytes: source.length, sha256: sha(source)}];
  const archive = {format: 'cdk-rsx-exact-source-v1', recorded_build_root: '/recorded/crypto', commit: 'fixture',
    files: [{path: 'src/lib.rs', bytes: source.length, sha256: sha(source), contents_base64: source.toString('base64')}]};
  const request = {k: 'extension-tuple', items: [], extensions: [], projected: true};
  const response = {k: 'extension-tuple', items: [{k: 'unit'}], extensions: [], projected: true};
  const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', constructor: null, types: {},
    methods: ['cases', 'setup', 'run', 'clear', 'noop', 'footprint', 'live_prepare_ecdsa', 'live_verify_ecdsa', 'live_prepare_ecdsa_keys', 'live_verify_ecdsa_bulk', 'fresh_verify_ecdsa', 'fresh_verify_schnorr', 'fresh_open_symmetric', 'fresh_open_symmetric_packed'].map(name => ({name,
      mode: ['cases', 'footprint'].includes(name) ? 'query' : 'update', request, response,
      requestBytes: name.startsWith('fresh_open_symmetric') ? 2 * 1024 * 1024 : ['fresh_verify_ecdsa', 'fresh_verify_schnorr'].includes(name) ? 131072 : name.startsWith('live_') ? 512 : 4096,
      requestAllocation: name.startsWith('fresh_open_symmetric') ? name.endsWith('_packed') ? 27181056 : 39428096 : 65536, requestNodes: name.startsWith('fresh_open_symmetric') ? name.endsWith('_packed') ? 4056 : 10036 : 1024, requestDepth: name.startsWith('fresh_open_symmetric') ? 16 : 12,
      responseBytes: name.startsWith('fresh_open_symmetric') ? 2 * 1024 * 1024 : ['fresh_verify_ecdsa', 'fresh_verify_schnorr'].includes(name) ? 65536 : name.startsWith('live_') ? 4096 : 262144,
      responseAllocation: name.startsWith('fresh_open_symmetric') ? 39428096 : 4194304, responseNodes: name === 'fresh_open_symmetric' ? 12217 : name === 'fresh_open_symmetric_packed' ? 10036 : 131072, responseDepth: 16}))};
  for (const name of extraEndpoints) iface.methods.push({name, mode: name.endsWith('_query') ? 'query' : 'update',
    request, response, requestBytes: 32768, responseBytes: 32768,
    requestAllocation: name.includes('_packed_') ? 262144 : 4194304,
    responseAllocation: name.includes('_packed_') ? name.endsWith('_query') ? 489088 : 262144 : 4194304,
    requestNodes: name.includes('_packed_') ? 512 : 4 * (105 * 200 + 8),
    responseNodes: name.includes('_packed_') ? 4096 : name.endsWith('_query') ? 170193 : 85096,
    requestDepth: name.includes('_packed_') ? 8 : 16, responseDepth: 16, ...extraOverrides});
  if (pqBits) {
    iface.methods = iface.methods.filter(m => m.name === 'noop' || m.name === 'fresh_verify_pq');
  }
  const canonicalBuild = {target: 'wasm' + (pqBits ?? 64) + '-unknown-unknown', runtime: 'typed-root', features: [], debug_artifacts: false};
  const texts = {'wasm': Buffer.from('test-only module bytes'), 'raw.wasm': Buffer.from('raw'),
    'wire.json': Buffer.from(JSON.stringify(iface)), 'wire.ts': Buffer.from('bindings'),
    'memory.json': Buffer.from(JSON.stringify({memory64: pqBits !== 32, pointer_width: pqBits ?? 64})),
    'inspect.json': Buffer.from('{}'), 'toolchain.txt': Buffer.from('pinned'),
    'build.json': Buffer.from(JSON.stringify(canonicalBuild)), 'metadata.json.gz': gzipSync('{}'),
    'source-before.json': Buffer.from(JSON.stringify(sources)), 'source-archive.json.gz': gzipSync(JSON.stringify(archive)),
    'wasm-tool': Buffer.from('tool'), 'wire.runtime.mts': Buffer.from('adapter'), 'wire.codec.mts': Buffer.from('codec'),
    'wire.runtime.mjs': Buffer.from('transformed adapter'), 'wire.codec.mjs': Buffer.from('transformed codec')};
  const outputs = [];
  for (const [suffix, bytes] of Object.entries(texts)) {
    const path = join(directory, `${stem}.${suffix}`); await writeFile(path, bytes);
    outputs.push({path, bytes: bytes.length, sha256: sha(bytes)});
  }
  const manifest = {format: 'cdk-rsx-typed-root-artifacts-v1', sourceUnchangedDuringBuild: true,
    canonicalBuild, features: [], commit: 'fixture', sources, outputs, wasmSha256: sha(texts.wasm)};
  const path = join(directory, `${stem}.manifest.json`); await writeFile(path, JSON.stringify(manifest));
  return {path, manifest};
}

test('generic crypto artifact proof verifies archived sources without requiring a collection package', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-test-'));
  try {
    const {path} = await fixture(directory);
    const artifact = await loadArtifact(path);
    assert.equal(artifact.receipt.archivedSourceFiles, 1);
    assert.equal(artifact.init.length, 0);
    assert.equal(artifact.iface.methods.length, 14);
    await writeFile(join(directory, 'fixture.raw.wasm'), 'tampered');
    await assert.rejects(() => loadArtifact(path));
  } finally {await rm(directory, {recursive: true, force: true});}
});

test('current and candidate radix endpoints retain explicit paired bounds and modes', async () => {
  const current = ['fresh_schnorr_radix_query', 'fresh_schnorr_radix_verify'];
  const fast = ['fresh_schnorr_radix_fast_query', 'fresh_schnorr_radix_fast_verify'];
  for (const extra of [current, [...current, ...fast]]) {
    const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-radix-test-'));
    try {
      const {path} = await fixture(directory, [...extra, 'set_dispatch_paused']), artifact = await loadArtifact(path);
      assert.equal(artifact.iface.methods.length, 15 + extra.length);
      for (const name of extra) assert.equal(artifact.iface.methods.find(method => method.name === name).mode,
        name.endsWith('_query') ? 'query' : 'update');
    } finally {await rm(directory, {recursive: true, force: true});}
  }
  const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-radix-half-test-'));
  try {
    const {path} = await fixture(directory, [...current, fast[0]]);
    await assert.rejects(() => loadArtifact(path), /Fast radix experiment endpoints must appear together/);
  } finally {await rm(directory, {recursive: true, force: true});}
});
test('packed radix endpoints require their complete pair and exact byte-buffer budgets', async () => {
  const packed = ['fresh_schnorr_radix_packed_query', 'fresh_schnorr_radix_packed_verify'];
  for (const extra of [packed, ['fresh_schnorr_radix_fast_query', 'fresh_schnorr_radix_fast_verify', ...packed]]) {
    const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-radix-packed-test-'));
    try {
      const {path} = await fixture(directory, extra), artifact = await loadArtifact(path);
      assert.equal(artifact.iface.methods.length, 14 + extra.length);
    } finally {await rm(directory, {recursive: true, force: true});}
  }
  for (const override of [{requestBytes: 32767}, {requestAllocation: 262143}, {requestNodes: 513},
    {requestDepth: 16}, {responseBytes: 32767}, {responseAllocation: 262143}, {responseNodes: 4097}, {responseDepth: 15}]) {
    const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-radix-packed-bounds-'));
    try {
      const {path} = await fixture(directory, packed, override);
      await assert.rejects(() => loadArtifact(path));
    } finally {await rm(directory, {recursive: true, force: true});}
  }
  const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-radix-packed-half-'));
  try {
    const {path} = await fixture(directory, [packed[0]]);
    await assert.rejects(() => loadArtifact(path), /Packed radix experiment endpoints must appear together/);
  } finally {await rm(directory, {recursive: true, force: true});}
});

test('omitted canonical artifacts and a different memory profile cannot qualify', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'crypto-artifact-test-'));
  try {
    const {path, manifest} = await fixture(directory);
    const complete = await readFile(path);
    for (const suffix of ['wire.runtime.mts', 'wire.codec.mts', 'wire.runtime.mjs', 'wire.codec.mjs']) {
      const missing = JSON.parse(complete);
      missing.outputs = missing.outputs.filter(row => !row.path.endsWith(`.${suffix}`));
      await writeFile(path, JSON.stringify(missing));
      await assert.rejects(() => loadArtifact(path), error => error.message.includes(`Missing ${suffix}`));
    }
    manifest.outputs = manifest.outputs.filter(row => !row.path.endsWith('.raw.wasm'));
    await writeFile(path, JSON.stringify(manifest));
    await assert.rejects(() => loadArtifact(path), /Missing raw.wasm/);
    await writeFile(path, complete);
    const changed = JSON.parse(complete); changed.canonicalBuild.target = 'wasm32-unknown-unknown';
    await writeFile(path, JSON.stringify(changed));
    await assert.rejects(() => loadArtifact(path));
  } finally {await rm(directory, {recursive: true, force: true});}
});

test('source archive parsing keeps every canonical file and escaped path byte', () => {
  const files = ['first', 'path with },{"path": punctuation', 'λ/last'].map(path =>
    ({path, bytes: 1, contents_base64: 'Zg==', sha256: sha('f')}));
  for (const archive of [{files: []}, {commit: 'fixture', files}]) {
    assert.deepEqual(parseSourceArchive(Buffer.from(JSON.stringify(archive))), archive);
  }
  for (const bad of ['{}', '{"files":[{},]}', '{"files":[{"path":"broken"}']) {
    assert.throws(() => parseSourceArchive(Buffer.from(bad)));
  }
});

test('direct signature artifacts enforce the chosen pointer width and bounded Wire contract', async () => {
  for (const bits of [32, 64]) {
    const directory = await mkdtemp(join(tmpdir(), 'pq-artifact-test-'));
    try {
      const limits = {requestBytes: 2 * 1024 * 1024, responseBytes: 4096};
      const {path} = await fixture(directory, ['fresh_verify_pq'], limits, bits);
      await loadPqArtifact(path, bits);
      await assert.rejects(() => loadPqArtifact(path, bits === 32 ? 64 : 32));
      await assert.rejects(() => loadArtifact(path));
      await fixture(directory, ['fresh_verify_pq'], {...limits, requestBytes: 48}, bits);
      await assert.rejects(() => loadPqArtifact(path, bits));
    } finally {await rm(directory, {recursive: true, force: true});}
  }
});
