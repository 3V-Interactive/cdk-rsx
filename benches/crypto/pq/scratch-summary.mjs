#!/usr/bin/env node
// Recheck the retained captures before reporting whole-update tradeoffs.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {createHash} from 'node:crypto';
import {execution, committedDelta} from '../profile.mjs';

const sha = data => createHash('sha256').update(data).digest('hex');
const read = async path => JSON.parse(await readFile(path, 'utf8'));
const key = (r, ...extra) => JSON.stringify([r.bits, r.name, r.history, ...extra]);

export function distribution(values) {
  assert.ok(values.length > 0 && values.every(Number.isFinite));
  const sorted = values.toSorted((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return {median: (sorted[mid] + sorted[sorted.length - 1 - mid]) / 2,
    p95: sorted[Math.ceil(sorted.length * 0.95) - 1], max: sorted.at(-1),
    total: sorted.reduce((sum, value) => sum + value, 0)};
}

function sameWork(row, prior) {
  for (const field of ['bits', 'name', 'history', 'step', 'phase', 'pattern', 'count', 'population',
    'requestSha256', 'checked', 'preparedKeys', 'verdicts', 'historySha256']) {
    assert.deepEqual(row[field], prior[field], field);
  }
}

export function paired(row, prior) {
  sameWork(row, prior);
  if (row.mode === prior.mode) {
    for (const field of ['replySha256', 'body', 'granted', 'cleared', 'exitInstructions']) {
      assert.deepEqual(row[field], prior[field], field);
    }
  }
  if (row.trace === 'plain') return;
  const saved = prior.delta.bytes - row.delta.bytes;
  const added = row.instructions - prior.instructions;
  return {saved, added, perKiB: saved > 0 ? 1024 * added / saved : null};
}

// Report.body_instructions is part of the encoded reply. A compiler or
// implementation change may change that counter even on an identical request.
export function matchBuilds(control, candidate) {
  assert.ok(control.length > 0);
  assert.equal(candidate.length, control.length, 'incomplete replay');
  for (const [i, row] of candidate.entries()) {
    const prior = control[i];
    sameWork(row, prior);
    for (const field of ['trace', 'mode', 'sample', 'method', 'backend', 'requestBytes',
      'rawSha256', 'granted', 'cleared']) {
      assert.deepEqual(row[field], prior[field], field);
    }
    for (const field of ['requestSha256', 'rawSha256', 'historySha256']) {
      assert.match(row[field], /^[0-9a-f]{64}$/);
    }
    assert.equal(row.verdicts.length, row.checked);
    if (row.trace === 'plain') continue;
    for (const capture of [prior, row]) {
      assert.equal(capture.accounting.physicalAttempts, 1, 'compare retried calls separately');
      assert.equal(capture.accounting.allAttemptMemoryDetailsAvailable, true);
      assert.equal(capture.delta.crossChecked, true);
    }
  }
}

export async function compareBuilds(control, candidate) {
  const load = (dir, path) => read(join(dir, path));
  const a = await load(control, 'inputs.json'), b = await load(candidate, 'inputs.json');
  assert.equal(a.artifact.canonicalBuild.target, b.artifact.canonicalBuild.target);
  assert.equal(a.artifact.interfaceSha256, b.artifact.interfaceSha256);
  assert.deepEqual(a.sources, b.sources);
  assert.equal((await load(control, 'session/receipt.json')).binarySha256,
    (await load(candidate, 'session/receipt.json')).binarySha256);
  const rows = async dir => (await readFile(join(dir, 'rows.jsonl'), 'utf8')).trimEnd().split('\n').map(JSON.parse);
  matchBuilds(await rows(control), await rows(candidate));
  const before = await summarize(control), after = await summarize(candidate);
  assert.equal(before.length, after.length);
  return before.map((group, i) => ({control: group, candidate: after[i]}));
}

async function audit(dir, row, inputs, session) {
  assert.match(row.label, /^[A-Za-z0-9][A-Za-z0-9_.-]*$/);
  const path = name => join(dir, 'traces', row.label, name);
  const receipt = await read(path('receipt.json'));
  const packed = await readFile(path('trace.json.gz'));
  assert.equal(sha(packed), receipt.gzipSha256);
  const raw = gunzipSync(packed);
  assert.equal(sha(raw), receipt.rawSha256);
  assert.equal(receipt.rawSha256, row.traceSha256);
  const trace = JSON.parse(raw);
  assert.equal(trace.server_binary_hash, session.binarySha256);
  const systemProfile = JSON.parse(gunzipSync(await readFile(path('system-profile.json.gz'))));
  const measured = {summary: receipt.summary, trace, metadata: receipt, systemProfile};
  const turn = execution(measured, row.method);
  assert.equal(turn.module_hash, turn.module_hash_kind === 'installed_compressed_sha256'
    ? inputs.transportHash : inputs.artifact.wasmSha256);
  assert.deepEqual(turn.executionAccounting, row.accounting);
  assert.deepEqual(committedDelta(measured, turn), row.delta);
  assert.equal(row.delta.crossChecked, true);
  assert.equal(row.instructions, Number(turn.instructions));
  assert.equal(row.pageInstructions, Number(turn.page_access_instructions));
  assert.equal(row.hostMillis, receipt.hostMillis);
  const regions = ranges => ranges.reduce((sum, [a, b]) => sum + Number(b) - Number(a), 0);
  assert.equal(row.heapDirty, regions(turn.dirty_pages));
  assert.equal(row.stableDirty, regions(turn.stable_dirty_pages));
  assert.equal(row.heapSize, Number(turn.wasm_memory_size));
  return systemProfile.rounds.rounds.rows;
}

export async function summarize(dir) {
  const inputs = await read(join(dir, 'inputs.json'));
  const session = await read(join(dir, 'session', 'receipt.json'));
  const result = await read(join(dir, 'result.json'));
  assert.equal(result.status, 'PASS');
  const rows = (await readFile(join(dir, 'rows.jsonl'), 'utf8')).trimEnd().split('\n').map(JSON.parse);
  assert.equal(rows.length, result.completed);
  const index = new Map(), groups = new Map();
  for (const row of rows) {
    const id = key(row, row.mode, row.step, row.trace);
    assert.ok(!index.has(id), 'Duplicate replay row');
    index.set(id, row);
    if (row.trace !== 'measure') continue;
    const group = key(row, row.mode, row.phase, row.count, row.population, row.pattern);
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group).push(row);
  }
  for (const row of rows) {
    const prior = index.get(key(row, row.mode, row.step, 'measure'));
    if (row.trace === 'plain') { paired(row, prior); continue; }
    row.scheduler = await audit(dir, row, inputs, session);
    if (row.trace === 'profile') {
      assert.deepEqual(paired(row, prior), {saved: 0, added: 0, perKiB: null});
    }
  }
  return [...groups.values()].map(group => {
    const {bits, name, history, mode, phase, count, population, pattern} = group[0];
    const stats = pick => distribution(group.map(pick));
    const rounds = group.flatMap(r => r.scheduler);
    const comparisons = {};
    for (const baseline of ['ordinary', 'reuse']) {
      if (baseline === mode || !index.has(key(group[0], baseline, group[0].step, 'measure'))) continue;
      const pairs = group.map(row => paired(row, index.get(key(row, baseline, row.step, 'measure'))));
      const saved = distribution(pairs.map(p => p.saved));
      const extra = distribution(pairs.map(p => p.added));
      const positive = pairs.filter(p => p.saved > 0);
      comparisons[baseline] = {saved, extra, positive: positive.length,
        instructionsPerKiBSaved: positive.length ? distribution(positive.map(p => p.perKiB)) : null};
    }
    const fields = ['instructions', 'body', 'pageInstructions', 'heapDirty', 'stableDirty', 'heapSize',
      'granted', 'cleared', 'exitInstructions', 'hostMillis', 'checked'];
    const plain = group.map(r => index.get(key(r, mode, r.step, 'plain'))).filter(Boolean);
    return {bits, name, history, mode, phase, count, population, pattern, samples: group.length,
      ...Object.fromEntries(fields.map(k => [k, stats(r => r[k])])),
      heapBytes: stats(r => r.delta.heapBytes), stableBytes: stats(r => r.delta.stableBytes),
      discarded: stats(r => Number(r.accounting.discardedAttemptRoundInstructions)),
      untraced: plain.length, untracedMillis: plain.length ? distribution(plain.map(r => r.hostMillis)) : null,
      firstRound: rounds[0].round, lastRound: rounds.at(-1).round,
      limitedRounds: rounds.filter(r => r.heap_delta_limit_reached).length,
      checkpoints: rounds.filter(r => r.round_kind === 'CheckpointRound').map(r => r.round), comparisons};
  });
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const args = process.argv.slice(2);
  if (args[0] === '--compare-builds') {
    assert.equal(args.length, 3, 'expected a control directory and a candidate directory');
    for (const pair of await compareBuilds(args[1], args[2])) console.log(JSON.stringify(pair));
  } else {
    for (const dir of args) for (const group of await summarize(dir)) console.log(JSON.stringify(group));
  }
}
