#!/usr/bin/env node
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {createSession, inspectCanister, json} from '../../minima-graph/measurement.mjs';
import {decodeWireResponse, encodeWireArgs} from '../../../tests/pocketic/wire-client.mjs';
import {loadVerified, sha} from '../artifacts.mjs';
import {traceDeltaCall} from '../delta-capture.mjs';
import {committedDelta, execution, profile} from '../profile.mjs';
import {MiB, page, region, changedPages, controls, controlImage, controlReport,
  checkIslands, historyImage, modes, modesFor, sampleImage, sampleReport, shapes, shortSizes, sizes} from './corpus.mjs';

const string = {type: 'string'};
const {values: opt} = parseArgs({options: {artifact: string, bits: string, out: string,
  warm: string, suite: string, profiles: {type: 'boolean'}}});
const bits = Number(opt.bits), warm = Number(opt.warm ?? 3), suite = opt.suite ?? 'all';
assert.ok(opt.artifact && opt.out && process.env.POCKET_IC_BIN && [32, 64].includes(bits),
  'Set POCKET_IC_BIN and pass --artifact DIR --bits 64 --out NEW_DIR [--warm 3] [--profiles]');
assert.ok(['all', 'controls', 'sweep', 'short', 'ranges'].includes(suite));
assert.ok(Number.isInteger(warm) && warm >= 1 && warm <= 32);
const output = resolve(opt.out);
await mkdir(output);
const save = (name, value) => writeFile(join(output, name), JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const tag = tag => ({tag, value: null});
const regions = ranges => ranges.reduce((n, [a, b]) => n + Number(b) - Number(a), 0);
const bytesEqual = (actual, expected) => assert.ok(Buffer.from(actual).equals(expected), 'Committed bytes differ');

const artifact = await loadVerified(opt.artifact, bits, iface => {
  const methods = iface.methods.filter(m => m.name !== 'set_dispatch_paused');
  assert.deepEqual(methods.map(m => m.mode + ' ' + m.name).sort(), [
    'query check_sample', 'query read_control', 'query read_history', 'update control', 'update prepare', 'update sample']);
});
assert.equal(artifact.receipt.debugArtifacts, true);
const transport = artifact.wasm;
const sources = {};
for (const file of ['run.mjs', 'corpus.mjs', '../artifacts.mjs', '../profile.mjs', '../delta-capture.mjs',
  '../../minima-graph/measurement.mjs', '../../minima-graph/artifacts.mjs', '../../minima-papers/profile.mjs',
  '../../minima/measurement.mjs', '../../minima/pic-http.mjs', '../../../tests/pocketic/wire-client.mjs',
  '../../../tests/pocketic/wire-runtime.mjs', '../../../tests/pocketic/binary.mjs', '../../../tests/pocketic/package-lock.json']) {
  sources[file] = sha(await readFile(new URL(file, import.meta.url)));
}
const stem = artifact.manifestPath.slice(0, -'.manifest.json'.length);
assert.equal(process.env.CDK_RSX_WIRE_RUNTIME, stem + '.wire.runtime.mjs', 'Use the artifact Wire runtime');
await save('inputs.json', {argv: process.argv, node: process.version, sources, bits, warm, suite,
  artifact: artifact.receipt, transportSha256: sha(transport)});
const session = await createSession({outputDir: output, binaryPath: process.env.POCKET_IC_BIN, deltaProfiler: true});
let id, completed = 0, installs = 0;
const requests = [];

async function fresh() {
  const {pic} = session;
  const arg = artifact.init, wasm = transport;
  if (!id) {
    id = await pic.createCanister({cycles: 10_000_000_000_000_000n});
    await pic.installCode({canisterId: id, wasm, arg});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
  } else {
    await pic.reinstallCode({canisterId: id, wasm, arg});
  }
  installs++;
}

async function invoke(method, args, query = false) {
  const arg = encodeWireArgs(artifact.iface, method, args);
  const bytes = await session.pic[query ? 'queryCall' : 'updateCall']({canisterId: id, method, arg});
  return decodeWireResponse(artifact.iface, method, bytes);
}

async function measure(method, args, data, expected, postcommit) {
  const label = 'r' + String(completed).padStart(4, '0');
  const arg = encodeWireArgs(artifact.iface, method, args);
  const measured = await traceDeltaCall(session, {canisterId: id, label, expectedCalls: 1,
    profile: data.diagnostic, invoke: () => session.pic.updateCall({canisterId: id, method, arg})});
  const turn = execution(measured, method);
  assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
  assert.ok(measured.summary.memoryDetailsComplete && turn.dirty_pages_tracked && turn.stable_pages_tracked);
  const delta = committedDelta(measured, turn);
  assert.ok(delta.available && delta.crossChecked, delta.reason ?? 'Missing OS page counters');
  const {address, cleanup_instructions, ...work} = decodeWireResponse(artifact.iface, method, measured.value);
  assert.deepEqual(work, expected);
  const checked = await postcommit(address, delta);
  if (data.mode === 'Ranges') {
    checked.payloadRegions = checkIslands(address, data.cap, turn.accessed_pages);
    checkIslands(address, data.cap, turn.dirty_pages);
  }
  const row = {label, method, bits, install: installs, ...data, ...work, ...checked, address,
    requestSha256: sha(arg), replySha256: sha(measured.value), delta, cleanup: Number(cleanup_instructions),
    instructions: Number(turn.instructions), pageInstructions: Number(turn.page_access_instructions),
    heapAccessed: regions(turn.accessed_pages), heapDirty: regions(turn.dirty_pages),
    stableAccessed: regions(turn.stable_accessed_pages), stableDirty: regions(turn.stable_dirty_pages),
    heapSize: Number(turn.wasm_memory_size) * region, stableSize: Number(turn.stable_memory_size) * region,
    accounting: turn.executionAccounting, hostMillis: measured.hostMillis, cycleDebit: measured.metadata.cycleDebit};
  if (data.diagnostic) {
    const details = profile(measured);
    row.profile = {ledger: details.ledger, stackDetailsTruncated: details.stackDetailsTruncated,
      moduleOriginMapTruncated: details.moduleOriginMapTruncated};
  }
  requests.push(row.requestSha256);
  await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
  completed++;
  return row;
}

async function firstTests() {
  let base, empty;
  for (const name of controls) {
    await fresh();
    const address = await invoke('prepare', [name === 'Seeded']);
    base ??= address;
    assert.equal(base, address);
    assert.equal(Number(address) % MiB, 0);
    const read = async stable => Buffer.from(await invoke('read_control', [stable], true));
    let before = await read(false);
    bytesEqual(before, controlImage(name === 'Seeded' ? 'Seeded' : 'Empty'));
    const stable = name === 'Stable';
    if (stable) bytesEqual(await read(true), Buffer.alloc(MiB));
    const steps = name === 'Split' ? ['Leave', 'ClearOnly'] : [name === 'Seeded' ? 'ClearOnly' : name];
    for (const operation of steps) {
      const seed = 41 + completed;
      const row = await measure('control', [tag(operation), seed], {name, operation, seed, diagnostic: false},
        controlReport(operation, seed, before), async (returned, delta) => {
          assert.equal(returned, address);
          const after = await read(false);
          bytesEqual(after, controlImage(operation, seed));
          if (stable) bytesEqual(await read(true), Buffer.alloc(MiB));
          const changed = changedPages(before, after);
          const expected = {Empty: 0, Leave: 256, Restore: 0, OneByte: 1, Regions: 16,
            Boundary: 2, Stable: 0, Seeded: 1, Split: 256};
          assert.equal(changed.length, expected[name]);
          assert.equal(delta.stableBytes, stable ? MiB : 0);
          empty ??= delta.heapBytes;
          const outside = delta.heapBytes - changed.length * page;
          assert.ok(outside >= 0);
          before = after;
          return {rangePages: changed.length, outsidePages: outside / page,
            aboveEmptyPages: (delta.bytes - empty) / page, imageSha256: sha(after)};
        });
      console.log(name, operation, 'payload', row.rangePages, 'whole', row.delta.bytes / page,
        'above empty', row.aboveEmptyPages);
    }
  }
}

async function sweepOne(mode, cap, shape, history, diagnostic) {
  await fresh();
  let base;
  for (let sample = 0; sample <= (diagnostic ? 1 : warm); sample++) {
    const seed = 11 + 7 * sample;
    const data = {cap, shape, mode, history, seed, sample, diagnostic};
    const args = [tag(mode), cap, tag(shape)];
    const expected = sampleReport(data);
    await measure('sample', [...args, seed, history], data, expected, async (address, delta) => {
      assert.equal(delta.stableBytes, 0);
      if (mode !== 'Fresh') {
        base ??= address;
        assert.equal(address, base);
        if (cap) assert.equal(Number(address) % region, 0);
        const checked = await invoke('check_sample', args, true);
        assert.deepEqual(checked, {address, ...sampleImage(data, expected)});
      }
      const saved = await invoke('read_history', [], true);
      bytesEqual(saved, history ? historyImage(sample + 1, seed, expected.written) : Buffer.alloc(page));
      return {historySha256: sha(saved)};
    });
  }
}

try {
  if (['all', 'controls', 'ranges'].includes(suite)) await firstTests();
  if (suite === 'short') {
    for (const cap of shortSizes) {
      for (const mode of ['Fill', 'Simd']) await sweepOne(mode, cap, 'Dense', false, false);
      console.log(bits, 'short', cap, completed);
    }
  } else if (suite !== 'controls') {
    const patterns = suite === 'ranges' ? ['Dense', 'Sparse'] : shapes;
    for (const cap of sizes) for (const shape of patterns) {
      for (const history of [false, true]) {
        for (const mode of modesFor(shape)) await sweepOne(mode, cap, shape, history, false);
      }
      console.log(bits, cap, shape, completed);
    }
    if (opt.profiles) for (const mode of modes) await sweepOne(mode, MiB, 'Dense', false, true);
  }
  await inspectCanister(session, id, {label: 'finished'});
  await save('results.json', {status: 'PASS', completed, installs, corpusSha256: sha(requests.join('\n'))});
} catch (error) {
  await save('failure.json', {error: error.stack, completed, installs});
  throw error;
} finally {
  await session.shutdown();
}
