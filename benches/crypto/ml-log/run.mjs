import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {createSession, inspectCanister, json} from '../../minima-graph/measurement.mjs';
import {decodeWireResponse, encodeWireArgs} from '../../../tests/pocketic/wire-client.mjs';
import {loadVerified, sha} from '../artifacts.mjs';
import {traceDeltaCall} from '../delta-capture.mjs';
import {committedDelta, execution, profile} from '../profile.mjs';
import {snapshots} from './pages.mjs';
import {buffers, checkReport, corpus, loads, modes, sequence} from './workload.mjs';

const path = {type: 'string'};
const {values: opts} = parseArgs({options: {artifact: path, fixtures: path, out: path, profiles: {type: 'boolean'}}});
assert.ok(opts.artifact && opts.fixtures && opts.out && process.env.POCKET_IC_BIN,
  'Set POCKET_IC_BIN and pass --artifact DIR --fixtures DIR --out NEW_DIR');
const output = resolve(opts.out);
await mkdir(output);
const save = (name, value) => writeFile(join(output, name + '.json'), JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const artifact = await loadVerified(opts.artifact, 32, iface => {
  const methods = iface.methods.filter(m => m.name !== 'set_dispatch_paused');
  assert.deepEqual(methods.map(m => m.mode + ' ' + m.name).sort(),
    ['query replay', 'update configure', 'update owned']);
  assert.equal(methods.find(m => m.name === 'owned').requestBytes, 262144);
});
assert.equal(artifact.manifest.package, 'ml-log');
assert.equal(artifact.receipt.debugArtifacts, true);
assert.equal(process.env.CDK_RSX_WIRE_RUNTIME, artifact.manifestPath.replace(/\.manifest\.json$/, '.wire.runtime.mjs'));
const memory = JSON.parse(await readFile(artifact.manifestPath.replace(/\.manifest\.json$/, '.memory.json')));
assert.equal(memory.stack_bytes, 1081344);
assert.equal(memory.raw_methods.copied, 'update');
assert.equal(memory.raw_methods.scoped, 'update');
const files = ['run.mjs','pages.mjs','workload.mjs','../profile.mjs','../delta-capture.mjs','../artifacts.mjs',
  '../../minima-graph/measurement.mjs','../../minima-graph/artifacts.mjs','../../minima-papers/profile.mjs','../../minima/measurement.mjs',
  '../../minima/pic-http.mjs','../../../tests/pocketic/wire-client.mjs','../../../tests/pocketic/wire-runtime.mjs',
  '../../../tests/pocketic/package-lock.json','../../../tests/pocketic/binary.mjs'];
const sources = {};
for (const file of files) sources[file] = sha(await readFile(new URL(file, import.meta.url)));
const data = {};
for (const load of loads) data[load] = await corpus(opts.fixtures, load);
await save('inputs', {sources, argv: process.argv, node: process.version, artifact: artifact.receipt,
  keys: Object.fromEntries(loads.map(load => [load, sha(data[load].table)]))});

const session = await createSession({outputDir: output, binaryPath: process.env.POCKET_IC_BIN, deltaProfiler: true});
const {pic} = session;
const {wasm, iface, init} = artifact;
const encode = (name, args) => encodeWireArgs(iface, name, args);
const decode = (name, bytes) => decodeWireResponse(iface, name, bytes);
const hex = bytes => Buffer.from(bytes).toString('hex');
const regions = ranges => ranges.reduce((n, [a,b]) => n + Number(b) - Number(a), 0);
const reference = new Map(), hashes = [];
let completed = 0, installs = 0;

async function read(id) {
  const reply = await pic.queryCall({canisterId: id, method: 'replay', arg: encode('replay', [])});
  const [end, count, digest, physical] = decode('replay', reply);
  return {end, count, digest: hex(digest), physical: hex(physical)};
}

async function series(load, {method, reuse}, traced) {
  const {table, cases} = data[load];
  const id = await pic.createCanister({cycles: 10_000_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm, arg: init});
  const {status} = await inspectCanister(session, id, {label: 'install' + installs++});
  assert.equal(hex(status.module_hash[0]), artifact.receipt.wasmSha256);
  const arg = encode('configure', [table, reuse]);
  decode('configure', await pic.updateCall({canisterId: id, method: 'configure', arg}));
  const images = traced && await snapshots(session, id);
  const reservations = new Map();
  let previous = await read(id);
  assert.equal(previous.end, 0n);
  for (const [index, name] of sequence.entries()) {
    const input = cases[name], label = 'u' + String(completed).padStart(4, '0');
    const arg = encode('owned', [input.envelopes, input.signatures]);
    const invoke = () => pic.updateCall({canisterId: id, method, arg});
    const before = traced && await images.take();
    let reply, hostMillis, after, turn, delta, capture, charges;
    if (traced) {
      const detailed = opts.profiles && (index === 11 || index === 12);
      const measured = await traceDeltaCall(session, {canisterId: id, label, expectedCalls: 1, invoke, profile: detailed});
      after = await images.take();
      turn = execution(measured, method);
      assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      assert.ok(measured.summary.memoryDetailsComplete && turn.dirty_pages_tracked && turn.stable_pages_tracked);
      assert.ok(turn.executionAccounting.allAttemptMemoryDetailsAvailable);
      delta = committedDelta(measured, turn);
      assert.ok(delta.available && delta.crossChecked, delta.reason ?? 'Missing OS page counters');
      if (detailed) {
        const {ledger, apiCalls, stackDetailsTruncated, moduleOriginMapTruncated} = profile(measured);
        charges = {ledger, apiCalls, stackDetailsTruncated, moduleOriginMapTruncated};
      }
      ({value: reply, hostMillis} = measured);
    } else {
      const start = performance.now();
      reply = await invoke();
      hostMillis = performance.now() - start;
    }
    const report = decode('owned', reply);
    const replay = await read(id);
    checkReport(report, input, previous, replay);
    const ledger = buffers(method, reuse, arg.length, report, reservations);
    if (traced) {
      const pages = await images.compare(before, after, turn, report, method, reuse, delta);
      await images.remove(before);
      await images.remove(after);
      const expected = [];
      for (let i = Math.floor(Number(previous.end) / 4096); report.stored && i * 4096 < Number(replay.end); i++) {
        expected.push(i);
      }
      assert.deepEqual(pages.stable, expected);
      capture = {delta, pages, charges, instructions: Number(turn.instructions),
        pageInstructions: Number(turn.page_access_instructions), accounting: turn.executionAccounting,
        heapAccessed: regions(turn.accessed_pages), heapDirty: regions(turn.dirty_pages),
        stableAccessed: regions(turn.stable_accessed_pages), stableDirty: regions(turn.stable_dirty_pages),
        heapSize: Number(turn.wasm_memory_size) * 65536, stableSize: Number(turn.stable_memory_size) * 65536};
    }
    const request = sha(arg);
    const key = load + '/' + index;
    const match = {request, replay, raw: report.raw, stored: report.stored, checked: report.checked};
    if (!reference.has(key)) reference.set(key, match);
    assert.deepEqual(match, reference.get(key), 'Matched work, log position, digest and physical block required');
    const row = {label, load, method, reuse, traced, index, name, request, hostMillis, replay, report, ledger, ...capture};
    await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
    previous = replay;
    hashes.push(request);
    completed++;
  }
  console.log(load, method, reuse ? 'workspace' : 'vec', traced ? 'captured' : 'ordinary', completed);
}

try {
  for (const traced of [true, false]) for (const load of loads) {
    for (const mode of modes) await series(load, mode, traced);
  }
  await save('results', {status: 'PASS', completed, installs, corpusSha256: sha(hashes.join('\n'))});
} catch (error) {
  await save('failure', {completed, installs, error: error.stack});
  throw error;
} finally {
  await session.shutdown();
}
