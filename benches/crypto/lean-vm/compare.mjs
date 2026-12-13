#!/usr/bin/env node
// Compare completed runs in input order. Refuse missing evidence rather than
// converting a partial trace to a zero delta or silently losing samples.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {parseArgs} from 'node:util';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {committedDelta, execution} from '../profile.mjs';

export function readRun(dir, acrossBuilds = false) {
  const file = path => readFileSync(join(dir, path), 'utf8');
  const load = path => JSON.parse(file(path));
  const {options, inputs, corpora, guest, artifact, target} = load('inputs.json');
  const {binarySha256, settings} = load('session/receipt.json');
  assert.equal(load('session/shutdown.json').exitCode, 0);
  const history = load('history.json');
  const rows = file('rows.jsonl').trimEnd().split('\n').map(line => JSON.parse(line));
  const samples = rows.filter(r => r.sample !== undefined);
  assert.equal(samples.length, inputs.length * Number(options.rounds));
  assert.ok(samples.length > 0 && samples.every(r => r.report.status === 'ok'));
  const verify = options.scoped ? 'scoped_verify' : 'verify';
  for (const row of rows) {
    if (row.method === 'verify' || row.method === 'scoped_verify' || row.sample !== undefined) {
      assert.equal(row.method, verify);
    }
    if (options.ordinary) {
      assert.equal(row.delta, null);
      continue;
    }
    const traceDir = join(dir, 'traces', row.label);
    const unzip = name => gunzipSync(readFileSync(join(traceDir, name)));
    const raw = unzip('trace.json.gz');
    const metadata = load(join('traces', row.label, 'receipt.json'));
    assert.equal(createHash('sha256').update(raw).digest('hex'), metadata.rawSha256);
    const measured = {metadata, summary: metadata.summary, trace: JSON.parse(raw),
      systemProfile: JSON.parse(unzip('system-profile.json.gz'))};
    const turn = execution(measured, row.method);
    assert.equal(turn.module_hash_kind, 'installed_uncompressed_sha256');
    assert.equal(turn.module_hash, artifact.wasmSha256);
    assert.deepEqual(turn.executionAccounting, row.accounting);
    assert.equal(turn.instructions, row.instructions);
    assert.equal(turn.page_access_instructions, row.pageInstructions);
    assert.deepEqual(committedDelta(measured, turn), row.delta);
    assert.ok(row.delta.crossChecked, row.label);
  }
  const workload = rows.filter(r => r.method !== 'configure').map(r =>
    [r.label, r.method === verify ? 'verify' : r.method, r.requestSha256, r.report?.status, r.n, r.sample, r.variant, !!r.profile]);
  const mode = options.mode + (options.scoped ? '-scoped' : '');
  const wasm = artifact.wasmSha256;
  return {mode, wasm, samples, match: {binarySha256, settings, target,
    ...(acrossBuilds ? {opening: options.mode} : {wasm}),
    guest, corpora, inputs, workload, history, ordinary: options.ordinary,
    writes: !!options.writes, readback: !!options.readback, permuted: !!options['permuted-500']}};
}

function distribution(values) {
  const v = values.toSorted((a, b) => a - b);
  assert.ok(v.length && v.every(Number.isFinite));
  return {median: (v[(v.length - 1) >> 1] + v[v.length >> 1]) / 2, p95: v[Math.ceil(0.95 * v.length) - 1]};
}

function summarize(rows) {
  const dist = field => distribution(rows.map(row => {
    const value = field(row);
    assert.ok(value != null, 'Incomplete sample ' + row.label);
    return Number(value);
  }));
  const result = {
    calls: rows.length, claims: rows.reduce((total, r) => total + r.n, 0),
    hostMillis: dist(r => r.hostMillis), body: dist(r => r.report.body_instructions),
    runtimePages: dist(r => r.report.runtime_pages), heapPages: dist(r => r.report.heap_pages),
    exit: dist(r => r.report.scope_exit_instructions),
  };
  if (!rows[0].delta) return result;
  return {...result, whole: dist(r => r.instructions), page: dist(r => r.pageInstructions),
    dirtyRegions: dist(r => r.dirtyHeap), heapKiB: dist(r => r.delta.heapBytes / 1024),
    stableKiB: dist(r => r.delta.stableBytes / 1024),
    discarded: rows.reduce((sum, r) => sum + r.accounting.discardedAttempts.length, 0)};
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const {values, positionals} = parseArgs({options: {
    'across-builds': {type: 'boolean'}, single: {type: 'boolean'},
  }, allowPositionals: true});
  const acrossBuilds = values['across-builds'];

  const runs = positionals.map(dir => readRun(dir, acrossBuilds));
  if (values.single) {
    assert.ok(!acrossBuilds && runs.length === 1, 'Use --single with exactly one result directory');
  } else {
    assert.ok(runs.length >= 2 && new Set(runs.map(r => acrossBuilds ? r.wasm : r.mode)).size === runs.length,
      'Pass separate results for different modes, or use --across-builds for different artifacts of one opening mode');
  }
  const [control] = runs;
  for (const {match} of runs) assert.deepEqual(match, control.match);
  for (const n of new Set(control.samples.map(r => r.n))) {
    for (const {mode, wasm, samples} of runs) {
      const [first, ...warm] = samples.filter(r => r.n === n);
      console.log(JSON.stringify({n, mode, wasm, firstOfSize: summarize([first]), warm: warm.length ? summarize(warm) : null}));
    }
  }
}
