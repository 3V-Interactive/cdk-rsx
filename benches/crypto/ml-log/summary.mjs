import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {gunzipSync} from 'node:zlib';
import {committedDelta, execution} from '../profile.mjs';
import {loads, modes, sequence} from './workload.mjs';

const directory = process.argv[2];
const read = file => readFile(join(directory, file), 'utf8');
const sha = data => createHash('sha256').update(data).digest('hex');
const results = JSON.parse(await read('results.json'));
const {artifact} = JSON.parse(await read('inputs.json'));
const shutdown = JSON.parse(await read('session/shutdown.json'));
const rows = (await read('rows.jsonl')).trim().split('\n').map(line => JSON.parse(line));
assert.ok(shutdown.temporaryDirectoryRemoved && !shutdown.teardownError);
assert.equal(results.status, 'PASS');
assert.equal(results.installs, loads.length * modes.length * 2);
assert.equal(rows.length, results.installs * sequence.length);
assert.equal(rows.length, results.completed);
assert.equal(sha(rows.map(r => r.request).join('\n')), results.corpusSha256);

async function validate(row) {
  const dir = join(directory, 'traces', row.label);
  const metadata = JSON.parse(await readFile(join(dir,'receipt.json')));
  const raw = gunzipSync(await readFile(join(dir,'trace.json.gz')));
  const systemProfile = JSON.parse(gunzipSync(await readFile(join(dir,'system-profile.json.gz'))));
  assert.equal(sha(raw), metadata.rawSha256);
  const measured = {metadata, trace:JSON.parse(raw), summary:metadata.summary, systemProfile};
  const turn = execution(measured,row.method);
  assert.equal(metadata.label,row.label);
  assert.equal(turn.module_hash,artifact.wasmSha256);
  assert.equal(Number(turn.instructions),row.instructions);
  assert.equal(Number(turn.page_access_instructions),row.pageInstructions);
  assert.deepEqual(turn.executionAccounting,row.accounting);
  const delta = committedDelta(measured,turn);
  assert.ok(delta.available && delta.crossChecked);
  assert.deepEqual(delta,row.delta);
  const ids = Object.values(row.pages.bySpan).flat();
  assert.equal(ids.length,new Set(ids).size);
  assert.equal(ids.length * 4096,delta.heapBytes);
  assert.equal(row.pages.stable.length * 4096,delta.stableBytes);
}

const phases = ['copy','decode','open','verify','verify_exit','encode','compress','append','output_exit','input_exit'];
function metrics(row, ordinary) {
  const {report:r, ledger:l} = row;
  const counters = Object.fromEntries(phases.map(key => [key, Number(r[key])]));
  const residual = row.instructions - Object.values(counters).reduce((a,b) => a+b,0);
  assert.ok(residual >= 0);
  return {whole:row.instructions, pageFee:row.pageInstructions, ...counters, residual,
    heap:row.delta.heapBytes / 4096, stable:row.delta.stableBytes / 4096,
    heapDirty:row.heapDirty, stableDirty:row.stableDirty, heapSize:row.heapSize, stableSize:row.stableSize,
    request:l.icCopy, fieldCopy:l.fieldCopy, raw:r.raw, stored:r.stored, allocs:l.allocCount, allocBytes:l.allocBytes,
    cleared:l.cleared, ms:ordinary.hostMillis,
    ...Object.fromEntries(Object.entries(row.pages.bySpan).map(([k,v]) => ['pages.' + k, v.length]))};
}
function summarize(group) {
  const keys = new Set(group.flatMap(r => Object.keys(r)));
  const median = values => {
    const s = values.sort((a,b) => a-b);
    return (s[Math.floor(s.length/2)] + s[Math.floor((s.length-1)/2)]) / 2;
  };
  return Object.fromEntries([...keys].map(key => [key, median(group.map(r => r[key] ?? 0))]));
}

const cells = [];
for (const load of loads) {
  let baseline;
  for (const {method, reuse} of modes) {
    const series = traced => rows.filter(r => r.traced === traced && r.load === load && r.method === method && r.reuse === reuse);
    const captured = series(true), ordinary = series(false);
    for (const group of [captured,ordinary]) {
      assert.deepEqual(group.map(r => r.name),sequence);
      const work = group.map(r => [r.request,r.replay,r.report.checked,r.report.raw,r.report.stored]);
      baseline ??= work;
      assert.deepEqual(work,baseline);
    }
    for (const row of captured) await validate(row);
    const values = captured.map((r,i) => metrics(r,ordinary[i]));
    cells.push({load,method,reuse,first:values[0],all12:summarize(values.slice(0,12)),
      warm11:summarize(values.slice(1,12)),...Object.fromEntries(sequence.slice(12).map((name,i) => [name, values[i+12]]))});
  }
}
console.log(JSON.stringify({results,wasm:artifact.wasmSha256,cells},null,2));
