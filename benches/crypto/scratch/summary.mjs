#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {committedDelta, execution} from '../profile.mjs';
import {MiB, page, checkIslands, controls, modes, modesFor, sampleReport, sizes, shapes, shortSizes} from './corpus.mjs';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const fields = ['instructions', 'pageInstructions', 'cleanup', 'heapAccessed', 'heapDirty',
  'stableAccessed', 'stableDirty', 'heapSize', 'stableSize', 'hostMillis'];
// The Ranges case borrows just the islands. Logical writes, offsets (shape),
// ordered checksum and retained history must still agree with the full prefix.
const work = ['seed', 'written', 'passes', 'digest', 'historySha256'];
const values = (row, keys) => keys.map(k => row[k]);

function summarize(rows) {
  function stats(series) {
    series.sort((a, b) => a - b);
    const n = series.length;
    return {median: (series[Math.floor((n - 1) / 2)] + series[Math.floor(n / 2)]) / 2, max: series.at(-1)};
  }
  const metrics = Object.fromEntries(fields.map(k => [k, stats(rows.map(r => r[k]))]));
  for (const key of ['bytes', 'heapBytes', 'stableBytes']) metrics[key] = stats(rows.map(r => r.delta[key]));
  return metrics;
}

// Pair each configuration only after matching the ordered, changing corpus.
// A positive value spends more instructions. A negative one saves both costs.
export function compare(candidate, baseline) {
  assert.ok(candidate.length && baseline.length);
  const identity = ['bits', 'history', 'shape', 'cap', 'sample', 'diagnostic', ...work];
  if (![candidate[0].mode, baseline[0].mode].includes('Ranges')) identity.push('borrowed');
  assert.deepEqual(candidate.map(r => values(r, identity)), baseline.map(r => values(r, identity)));
  const a = summarize(candidate), b = summarize(baseline);
  const bytesSaved = b.bytes.median - a.bytes.median;
  const extraInstructions = a.instructions.median - b.instructions.median;
  return {bytesSaved, extraInstructions,
    extraPerKiBSaved: bytesSaved > 0 ? extraInstructions * 1024 / bytesSaved : null};
}

async function replay(directory, row, wasmHash) {
  const path = name => join(directory, 'traces', row.label, name);
  const metadata = JSON.parse(await readFile(path('receipt.json')));
  const raw = gunzipSync(await readFile(path('trace.json.gz')));
  assert.equal(sha(raw), metadata.rawSha256);
  const systemProfile = JSON.parse(gunzipSync(await readFile(path('system-profile.json.gz'))));
  const measured = {metadata, trace: JSON.parse(raw), summary: metadata.summary, systemProfile};
  const turn = execution(measured, row.method);
  assert.equal(turn.module_hash, wasmHash);
  assert.equal(metadata.label, row.label);
  assert.equal(Number(turn.instructions), row.instructions);
  assert.equal(Number(turn.page_access_instructions), row.pageInstructions);
  assert.equal(metadata.hostMillis, row.hostMillis);
  if (row.method === 'sample') {
    const expected = sampleReport(row);
    for (const [field, value] of Object.entries(expected)) assert.equal(row[field], value);
  }
  const delta = committedDelta(measured, turn);
  assert.ok(delta.available && delta.crossChecked, delta.reason ?? 'Missing split');
  assert.deepEqual(delta, row.delta);
  assert.deepEqual(turn.executionAccounting, row.accounting);
  if (row.mode === 'Ranges') {
    assert.equal(checkIslands(row.address, row.cap, turn.accessed_pages), row.payloadRegions);
    checkIslands(row.address, row.cap, turn.dirty_pages);
  }
}

async function main(directory) {
  const read = name => readFile(join(directory, name), 'utf8');
  const inputs = JSON.parse(await read('inputs.json'));
  const result = JSON.parse(await read('results.json'));
  const rows = (await read('rows.jsonl')).trim().split('\n').map(line => JSON.parse(line));
  assert.equal(result.status, 'PASS');
  assert.equal(rows.length, result.completed);
  assert.equal(sha(rows.map(r => r.requestSha256).join('\n')), result.corpusSha256);
  const {bits, warm, suite} = inputs;
  const profiles = inputs.argv.includes('--profiles');
  const tests = rows.filter(r => r.method === 'control');
  const sweep = rows.filter(r => r.method === 'sample' && !r.diagnostic);
  const diagnostic = rows.filter(r => r.diagnostic);
  const short = suite === 'short';
  assert.equal(tests.length, suite === 'sweep' || short ? 0 : controls.length + 1);
  const patterns = short ? ['Dense'] : suite === 'ranges' ? ['Dense', 'Sparse'] : shapes;
  const groups = short ? shortSizes.length * 2 : sizes.length * 2 * patterns.flatMap(modesFor).length;
  assert.equal(sweep.length, suite === 'controls' ? 0 : groups * (warm + 1));
  assert.equal(diagnostic.length, profiles && sweep.length && !short ? modes.length * 2 : 0);
  assert.equal(tests.length + sweep.length + diagnostic.length, rows.length);
  for (const [i, row] of rows.entries()) {
    assert.equal(row.bits, bits);
    assert.equal(row.label, 'r' + String(i).padStart(4, '0'));
    await replay(directory, row, inputs.artifact.wasmSha256);
  }
  if (tests.length) assert.deepEqual(tests.map(r => r.name), [...controls, 'Split']);
  for (const row of tests) {
    assert.equal(row.aboveEmptyPages, (row.delta.bytes - tests[0].delta.bytes) / page);
    assert.equal(row.aboveEmptyPages, row.rangePages + row.delta.stableBytes / page,
      'Whole-call difference does not match independent range and stable measurements');
  }
  const matrix = [], pairedProfiles = [];
  const capacities = short ? shortSizes : sizes;
  const histories = short ? [false] : [false, true];
  for (const cap of capacities) for (const shape of patterns) for (const history of histories) {
    if (!sweep.length) continue;
    const group = sweep.filter(r => r.shape === shape && r.cap === cap && r.history === history);
    for (const mode of short ? ['Fill', 'Simd'] : modesFor(shape)) {
      const members = group.filter(r => r.mode === mode);
      assert.deepEqual(members.map(r => r.sample), Array.from({length: warm + 1}, (_, i) => i));
      assert.equal(new Set(members.map(r => r.install)).size, 1);
      assert.equal(new Set(members.map(r => r.seed)).size, warm + 1);
      const {borrowed, written, cleared, passes} = members[0];
      const row = {bits, shape, cap, history, mode, borrowed, written, cleared, passes};
      for (const phase of ['cold', 'warm']) {
        const sample = r => (r.sample === 0) === (phase === 'cold');
        const set = members.filter(sample);
        const against = baseline => compare(set, group.filter(r => r.mode === baseline && sample(r)));
        const contrasts = short ? {vsFill: against('Fill')} : {vsDirty: against('Dirty'), vsFresh: against('Fresh')};
        if (mode === 'Ranges') contrasts.vsFull = against('Sdk');
        row[phase] = {n: set.length, ...summarize(set), ...contrasts};
      }
      matrix.push(row);
    }
  }
  for (const r of diagnostic) {
    assert.equal(r.cap, MiB);
    assert.equal(r.history, false);
    assert.equal(r.shape, 'Dense');
    const ordinary = sweep.find(o => o.requestSha256 === r.requestSha256 && o.sample === r.sample);
    assert.ok(ordinary);
    assert.deepEqual(values(r, work), values(ordinary, work));
    assert.deepEqual(r.delta, ordinary.delta);
    pairedProfiles.push({mode: r.mode, sample: r.sample, extraInstructions: r.instructions - ordinary.instructions,
      extraMillis: r.hostMillis - ordinary.hostMillis, stackDetailsTruncated: r.profile.stackDetailsTruncated,
      moduleOriginMapTruncated: r.profile.moduleOriginMapTruncated});
  }
  return {...result, bits, warm, tests, matrix, pairedProfiles,
    discarded: rows.reduce((sum, r) => sum + r.accounting.discardedAttempts.length, 0)};
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  console.log(JSON.stringify(await main(process.argv[2]), null, 2));
}
