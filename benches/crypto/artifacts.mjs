import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile, readdir, stat} from 'node:fs/promises';
import {basename, dirname, isAbsolute, join, resolve} from 'node:path';
import {gunzipSync} from 'node:zlib';
import {verifyArchivedSources} from '../minima-graph/artifacts.mjs';
import {encodeWireInit} from '../../tests/pocketic/wire-client.mjs';

export const sha = bytes => createHash('sha256').update(bytes).digest('hex');
// The SDK's compact source archive can exceed V8's single-string limit.
// Each file is a flat JSON object starting with "path". Quotes inside a
// path are escaped and base64 cannot contain a record delimiter. Parse
// each record separately, then apply the usual complete source verification.
export function parseSourceArchive(bytes) {
  const marker = Buffer.from('"files":[');
  const offset = bytes.indexOf(marker);
  const end = bytes.lastIndexOf(']');
  assert.ok(offset >= 0 && end >= offset + marker.length, 'Missing canonical source array');
  let start = offset + marker.length;
  const archive = JSON.parse(bytes.toString('utf8', 0, start) + bytes.toString('utf8', end));
  assert.deepEqual(archive.files, []);
  const delimiter = Buffer.from('},{"path":');
  while (start < end) {
    const split = bytes.indexOf(delimiter, start);
    const stop = split < 0 || split >= end ? end : split + 1;
    archive.files.push(JSON.parse(bytes.toString('utf8', start, stop)));
    start = stop + 1;
  }
  return archive;
}

export async function loadArtifact(path) {
  return loadVerified(path, 64, checkBenchmarkInterface);
}

export async function loadPqArtifact(path, bits, scratch = false) {
  assert.ok(bits === 32 || bits === 64);
  return loadVerified(path, bits, iface => {
    const methods = iface.methods.filter(m => m.name !== 'set_dispatch_paused');
    const expected = ['fresh_verify_pq', 'noop'];
    if (scratch) expected.push('configure_scratch', 'scratch_stats');
    assert.deepEqual(methods.map(m => m.name).sort(), expected.sort());
    for (const method of methods) assert.equal(method.mode, method.name === 'scratch_stats' ? 'query' : 'update');
    const verify = methods.find(m => m.name === 'fresh_verify_pq');
    assert.equal(verify.requestBytes, 2 * 1024 * 1024);
    assert.equal(verify.responseBytes, 4096);
  });
}

export async function loadVerified(path, bits, validate) {
  path = resolve(path);
  if ((await stat(path)).isDirectory()) {
    const names = (await readdir(path)).filter(name => name.endsWith('.manifest.json'));
    assert.equal(names.length, 1, 'Artifact directory requires exactly one canonical manifest');
    path = join(path, names[0]);
  }
  assert.ok(path.endsWith('.manifest.json'));
  const raw = await readFile(path), manifest = JSON.parse(raw);
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.target, `wasm${bits}-unknown-unknown`);
  assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
  assert.deepEqual(manifest.features, manifest.canonicalBuild.features);
  const outputs = new Map();
  for (const record of manifest.outputs) {
    assert.ok(isAbsolute(record.path));
    assert.equal(dirname(record.path), dirname(path));
    assert.ok(!outputs.has(basename(record.path)), 'Duplicate canonical artifact output');
    const bytes = await readFile(record.path);
    assert.equal(bytes.length, record.bytes, record.path);
    assert.equal(sha(bytes), record.sha256, record.path);
    outputs.set(basename(record.path), bytes);
  }
  const stem = basename(path).slice(0, -'.manifest.json'.length);
  const required = suffix => {const value = outputs.get(`${stem}.${suffix}`); assert.ok(value, `Missing ${suffix}`); return value;};
  for (const suffix of ['wasm', 'raw.wasm', 'wire.json', 'wire.ts', 'memory.json', 'inspect.json',
    'toolchain.txt', 'build.json', 'metadata.json.gz', 'source-before.json', 'source-archive.json.gz',
    'wasm-tool', 'wire.runtime.mts', 'wire.codec.mts', 'wire.runtime.mjs', 'wire.codec.mjs']) required(suffix);
  if (manifest.canonicalBuild.debug_artifacts) {
    for (const suffix of ['stripped.raw.wasm', 'origin.json', 'debug-sources.json.gz']) required(suffix);
  }
  const wasm = required('wasm'), iface = JSON.parse(required('wire.json'));
  assert.equal(sha(wasm), manifest.wasmSha256);
  assert.deepEqual(JSON.parse(required('source-before.json')), manifest.sources);
  const archive = parseSourceArchive(gunzipSync(required('source-archive.json.gz')));
  assert.equal(archive.commit, manifest.commit);
  const sources = verifyArchivedSources(manifest.sources, archive);
  assert.deepEqual(JSON.parse(required('build.json')), manifest.canonicalBuild);
  const memory = JSON.parse(required('memory.json'));
  assert.equal(memory.memory64, bits === 64); assert.equal(memory.pointer_width, bits);
  validate(iface);
  return {wasm, iface, init: encodeWireInit(iface, []), manifest, manifestPath: path,
    receipt: {manifestPath: path, manifestSha256: sha(raw), wasmSha256: sha(wasm),
      interfaceSha256: sha(required('wire.json')), archivedSourceFiles: sources.files.size,
      canonicalBuild: manifest.canonicalBuild, factoryCommit: manifest.commit,
      sourceVerification: 'Every canonical output and archived source matched its original hash; no live source reinterpretation.',
      debugArtifacts: manifest.canonicalBuild.debug_artifacts === true}};
}

function checkBenchmarkInterface(iface) {
  const applicationMethods = iface.methods.filter(method => method.name !== 'set_dispatch_paused');
  const names = ['cases', 'setup', 'run', 'clear', 'noop', 'footprint', 'live_prepare_ecdsa', 'live_verify_ecdsa', 'live_prepare_ecdsa_keys', 'live_verify_ecdsa_bulk', 'fresh_verify_ecdsa', 'fresh_verify_schnorr', 'fresh_open_symmetric', 'fresh_open_symmetric_packed'];
  const interop = ['interop_signatures', 'interop_x25519'];
  const present = iface.methods.filter(method => interop.includes(method.name)).map(method => method.name);
  assert.ok(present.length === 0 || present.length === interop.length, 'Interop fixture endpoints must appear together');
  const radix = ['fresh_schnorr_radix_query', 'fresh_schnorr_radix_verify'];
  const radixPresent = iface.methods.filter(method => radix.includes(method.name)).map(method => method.name);
  assert.ok(radixPresent.length === 0 || radixPresent.length === radix.length,
    'Radix experiment endpoints must appear together');
  const radixFast = ['fresh_schnorr_radix_fast_query', 'fresh_schnorr_radix_fast_verify'];
  const radixFastPresent = iface.methods.filter(method => radixFast.includes(method.name)).map(method => method.name);
  assert.ok(radixFastPresent.length === 0 || radixFastPresent.length === radixFast.length,
    'Fast radix experiment endpoints must appear together');
  const radixPacked = ['fresh_schnorr_radix_packed_query', 'fresh_schnorr_radix_packed_verify'];
  const radixPackedPresent = iface.methods.filter(method => radixPacked.includes(method.name)).map(method => method.name);
  assert.ok(radixPackedPresent.length === 0 || radixPackedPresent.length === radixPacked.length,
    'Packed radix experiment endpoints must appear together');
  assert.deepEqual(applicationMethods.map(method => method.name).sort(), [...names, ...present, ...radixPresent,
    ...radixFastPresent, ...radixPackedPresent].sort());
  for (const method of applicationMethods) {
    assert.equal(method.mode, ['cases', 'footprint', radix[0], radixFast[0], radixPacked[0]].includes(method.name) ? 'query' : 'update');
    if (radixPacked.includes(method.name)) {
      for (const [field, value] of Object.entries({requestBytes: 32768, requestAllocation: 262144,
        requestNodes: 512, requestDepth: 8, responseBytes: 32768,
        responseAllocation: method.name === radixPacked[0] ? 489088 : 262144,
        responseNodes: 4096, responseDepth: 16})) assert.equal(method[field], value, `${method.name}.${field}`);
    } else if (radix.includes(method.name) || radixFast.includes(method.name)) {
      assert.equal(method.requestBytes, 32768);
      assert.equal(method.responseBytes, 32768);
      assert.equal(method.requestDepth, 16);
      assert.equal(method.requestNodes, 4 * (105 * 200 + 8));
    } else if (interop.includes(method.name)) {
      assert.equal(method.requestBytes, 2 * 1024 * 1024);
      assert.equal(method.responseBytes, 2 * 1024 * 1024);
      assert.equal(method.requestDepth, 16);
    } else if (['fresh_open_symmetric', 'fresh_open_symmetric_packed'].includes(method.name)) {
      assert.equal(method.requestBytes, 2 * 1024 * 1024);
      assert.equal(method.responseBytes, 2 * 1024 * 1024);
      assert.equal(method.requestNodes, method.name.endsWith('_packed') ? 4056 : 10036);
      assert.equal(method.requestDepth, 16);
    } else if (['live_prepare_ecdsa_keys', 'live_verify_ecdsa_bulk', 'fresh_verify_ecdsa', 'fresh_verify_schnorr'].includes(method.name)) {
      assert.ok(method.requestBytes <= 131072 && method.responseBytes <= 65536);
    } else {
      assert.ok(method.requestBytes <= 4096 && method.responseBytes <= 262144);
      if (method.name.startsWith('live_')) assert.ok(method.requestBytes <= 512 && method.responseBytes <= 4096);
    }
  }
}
