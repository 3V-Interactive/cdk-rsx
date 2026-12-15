#!/usr/bin/env node
// Compare two frozen Wire-only tripwire-20 manifests on one pinned server.
// Set CDK_RSX_WIRE_RUNTIME for the shared verifier's wire-client import.
// Actual method and constructor codecs always come from the corresponding image.
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, join, relative, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {gunzipSync} from 'node:zlib';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession, inspectCanister, traceCall, PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {METHODS, describe, normalizeRecordPrototypes, scenario, sha256, validateResponse} from './oracles.mjs';
import {measurementSchedule} from './run.mjs';

const arms = ['before', 'after'];
const digest = bytes => ({bytes: bytes.length, sha256: sha256(bytes)});
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const hashRows = rows => sha256(JSON.stringify(rows, json));

async function sources() {
  const paths = ['./compare-wire.mjs', './CONTRACT.md', './oracles.mjs', './run.mjs', './codecs.mjs',
    '../tripwire-codec.mjs', '../../nyxus-graph/artifacts.mjs', '../../minima-graph/measurement.mjs',
    '../../minima/measurement.mjs', '../../minima/pic-http.mjs', '../../minima-writes/executions.mjs',
    '../../../tests/pocketic/binary.mjs', '../../../tests/pocketic/wire-client.mjs',
    '../../../tests/pocketic/wire-runtime.mjs', '../../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(paths.map(async path =>
    [path, sha256(await readFile(new URL(path, import.meta.url)))])));
}

async function load(path, host) {
  const {manifest, outputs, sourceFiles} = await verifyFrozenArtifact(path);
  const build = manifest.canonicalBuild, root = dirname(build.manifest_path);
  assert.equal(manifest.package, 'tripwire-20');
  assert.deepEqual(manifest.features.toSorted(), ['default', 'wire']);
  assert.equal(build.target, 'wasm64-unknown-unknown');
  for (const file of ['./CONTRACT.md', './oracles.mjs', './codecs.mjs']) {
    assert.equal(manifest.sources.find(row => row.path === resolve(root, file))?.sha256, host[file], file);
  }
  const stem = path.slice(0, -'.manifest.json'.length);
  const get = suffix => outputs.get(stem + suffix);
  const [app, sdk] = JSON.parse(gunzipSync(get('.metadata.json.gz')));
  const versions = [app, sdk].flatMap(doc => ['ic-wire', 'ic-wire-derive'].map(name => {
    const matches = doc.packages.filter(pkg => pkg.name === name);
    assert.equal(matches.length, 1, name);
    return matches[0].version;
  }));
  assert.equal(new Set(versions).size, 1);
  const sdkFiles = manifest.sources.filter(row => row.path.startsWith(sdk.workspace_root + '/'))
    .map(row => [relative(sdk.workspace_root, row.path), row.bytes, row.sha256]);
  assert.ok(sdkFiles.length);
  const iface = JSON.parse(get('.wire.json')), inspected = JSON.parse(get('.inspect.json'));
  assert.equal(inspected.memory64, true);
  assert.deepEqual(Object.keys(inspected.raw_methods).filter(name => !name.startsWith('<cdk-rsx internal>')), []);
  const runtime = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const methods = new Map();
  for (const method of iface.methods.filter(item => item.name !== 'set_dispatch_paused')) {
    assert.equal(method.mode, 'update');
    assert.equal(method.requestBytes, 2 ** 21);
    assert.equal(method.responseBytes, 2 ** 21);
    assert.ok(!methods.has(method.name));
    methods.set(method.name, runtime.createMethodCodec(method, iface.types));
  }
  assert.deepEqual([...methods.keys()].sort(), METHODS);
  const ctor = iface.constructor;
  const limits = Object.hasOwn(ctor, 'requestNodes') ? {nodes: ctor.requestNodes, depth: ctor.requestDepth} : {};
  const init = runtime.createPayloadCodec({schema: ctor.request, bytes: ctor.requestBytes, ...limits}, iface.types).encode([null]);
  const wasm = get('.wasm');
  return {methods, init, wasm, receipt: {
    path, commit: manifest.commit, wire: versions[0], compiler: manifest.compiler, profile: build.profile,
    sourceFiles, sdkFiles: sdkFiles.length, sdkSha256: hashRows(sdkFiles), manifest: digest(await readFile(path)),
    outputs: Object.fromEntries(manifest.outputs.map(row => [row.path.slice(stem.length), digest(outputs.get(row.path))])),
  }};
}

// Keep management calls outside all business traces and steady blocks.
async function checkInstalled(session, image, label) {
  const {status} = await inspectCanister(session, image.canisterId, {label});
  assert.equal(status.module_hash.length, 1);
  assert.equal(Buffer.from(status.module_hash[0]).toString('hex'), image.receipt.outputs['.wasm'].sha256);
}

async function call(session, arm, image, test, phase) {
  const {method, repetition, input} = test;
  const codec = image.methods.get(method);
  // Same [u8; 32] projection as codecs.mjs. Byte-adapted blobs stay Uint8Array.
  const args = [method === 'case03' ? {...input, digest: Array.from(input.digest)} : input];
  const request = codec.encodeRequest(args);
  assert.ok(request.length <= 2 ** 21);
  assert.deepEqual(normalizeRecordPrototypes(codec.decodeRequest(request)), args);
  const canisterId = image.canisterId;
  const invoke = async () => new Uint8Array(await session.pic.updateCall({canisterId, method, arg: request}));
  if (phase === 'startup') {
    const reply = await invoke();
    validateResponse(test, codec.decodeResponse(reply));
    return {request, reply};
  }
  const label = [phase, method, repetition, arm].join('-');
  const capture = await traceCall(session, {canisterId, label, expectedCalls: 1, invoke});
  const reply = capture.value;
  validateResponse(test, codec.decodeResponse(reply));
  const measured = logicalExecutions(capture, {method, calls: 1, moduleHash: image.receipt.outputs['.wasm'].sha256});
  assert.equal(measured.attemptAccounting.physicalAttempts, 1);
  const {instructions, heapPageFees, accessedHeapRegions, dirtyHeapRegions} = measured.perCall[0];
  const accessFees = 80_000n * accessedHeapRegions, dirtyFees = 80_000n * dirtyHeapRegions;
  assert.equal(heapPageFees, accessFees + dirtyFees);
  return {request, reply, metrics: {instructions, heapPageFees, accessFees, dirtyFees,
    accessedHeapRegions, dirtyHeapRegions, cycleDebit: capture.metadata.cycleDebit,
    trace: label, traceSha256: capture.metadata.rawSha256}};
}

function summary(rows) {
  const sum = values => values.reduce((a, b) => a + b, 0n);
  function stats(values) {
    const sorted = values.map(BigInt).sort((a, b) => a < b ? -1 : a > b ? 1 : 0);
    const total = sum(sorted);
    return {total, min: sorted[0], max: sorted.at(-1), mean: Number(total) / values.length};
  }
  const fields = ['instructions', 'heapPageFees', 'accessFees', 'dirtyFees',
    'accessedHeapRegions', 'dirtyHeapRegions', 'cycleDebit'];
  const result = {calls: rows.length, requestBytes: stats(rows.map(row => row.request.bytes)),
    replyBytes: stats(rows.map(row => row.reply.bytes))};
  for (const arm of arms) {
    result[arm] = Object.fromEntries(fields.map(field => [field, stats(rows.map(row => row[arm][field]))]));
  }
  result.delta = Object.fromEntries(fields.map(field => [field, result.after[field].total - result.before[field].total]));
  return result;
}

async function main() {
  const options = Object.fromEntries([...arms, 'out', 'pocket-ic'].map(key => [key, {type: 'string'}]));
  const {values} = parseArgs({options});
  for (const key of Object.keys(options)) assert.ok(values[key], 'Missing --' + key);
  const output = resolve(values.out);
  await mkdir(output);
  const save = (name, value) => writeFile(join(output, name), JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
  const host = await sources();
  const images = {}, artifacts = {};
  for (const arm of arms) {
    images[arm] = await load(resolve(values[arm]), host);
    artifacts[arm] = images[arm].receipt;
  }
  assert.equal(artifacts.before.compiler, artifacts.after.compiler);
  assert.deepEqual(artifacts.before.profile, artifacts.after.profile);
  assert.deepEqual(images.before.init, images.after.init);
  await save('inputs.json', {host, artifacts, serverSha256: PINNED_POCKET_IC_SHA256});
  process.env.CDK_RSX_BENCH_TMPDIR ??= '/dev/shm/tw20';
  const session = await createSession({outputDir: output, binaryPath: values['pocket-ic']});
  const rows = [];
  try {
    const startup = {...scenario('case01', 4), input: 73n, expected: 74n};
    const starts = {};
    for (const arm of arms) {
      const image = images[arm];
      image.canisterId = await session.pic.createCanister({cycles: 100_000_000_000_000_000n});
      await session.pic.installCode({canisterId: image.canisterId, wasm: image.wasm, arg: image.init});
      await checkInstalled(session, image, arm + '-installed');
      starts[arm] = await call(session, arm, image, startup, 'startup');
    }
    assert.notEqual(images.before.canisterId.toText(), images.after.canisterId.toText());
    assert.deepEqual(starts.before, starts.after);
    await save('startup.json', {excluded: true, method: startup.method, input: 73, expected: 74,
      request: digest(starts.before.request), reply: digest(starts.before.reply)});
    for (const {phase, repetition, caseIndex} of measurementSchedule()) {
      const method = METHODS[caseIndex], test = scenario(method, repetition);
      const order = (caseIndex + repetition) % 2 ? arms.toReversed() : arms;
      const samples = {};
      for (const arm of order) samples[arm] = await call(session, arm, images[arm], test, phase);
      for (const key of ['request', 'reply']) assert.deepEqual(samples.before[key], samples.after[key], method + ' ' + key);
      const row = {phase, method, repetition, order, seed: test.seed, seeds: test.seeds, boundary: test.numericBoundary,
        input: describe(test.input), expected: describe(test.expected),
        request: digest(samples.before.request), reply: digest(samples.before.reply),
        before: samples.before.metrics, after: samples.after.metrics};
      rows.push(row);
      await appendFile(join(output, 'rows.ndjson'), JSON.stringify(row, json) + '\n');
    }
    for (const arm of arms) await checkInstalled(session, images[arm], arm + '-final');
    assert.deepEqual(await sources(), host);
    for (const arm of arms) assert.deepEqual((await load(artifacts[arm].path, host)).receipt, artifacts[arm]);
    function cohorts(selection) {
      const first = selection.filter(row => row.phase === 'initial-suite');
      const steady = selection.filter(row => row.phase === 'steady');
      assert.equal(first.length, selection.length / 9);
      assert.equal(steady.length, 8 * first.length);
      return {first: summary(first), steady: summary(steady), all: summary(selection)};
    }
    assert.equal(rows.length, 180);
    const cases = Object.fromEntries(METHODS.map(method => {
      const selected = rows.filter(row => row.method === method);
      assert.deepEqual(selected.map(row => row.repetition), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
      return [method, cohorts(selected)];
    }));
    const digests = Object.fromEntries(['input', 'expected', 'request', 'reply'].map(key =>
      [key, hashRows(rows.map(row => [row.phase, row.method, row.repetition, row[key]]))]));
    const suite = cohorts(rows);
    await save('result.json', {status: 'PASS', digests, suite, cases});
    console.log(JSON.stringify({status: 'PASS', digests, suite}, json, 2));
  } catch (error) {
    await save('failure.json', {completedPairs: rows.length, error: error.stack});
    throw error;
  } finally {
    await session.shutdown();
  }
}

await main();
