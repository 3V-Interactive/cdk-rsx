import {fileURLToPath} from 'node:url';
import {assert, readFile, join, dirname, resolve, HASH, load, equal, normal, save,
  artifact, verifySources, Context, rowStatistics, stats} from './cohort-common.mjs';
import {matrix, profileCases, expected, value, profileDetails, selfTest} from '../../worktrees/base/bench/minima/run.mjs';
const HERE = dirname(fileURLToPath(import.meta.url));
const directory = resolve(process.argv[2]);
const cohort = process.argv[3] ?? 'rejected-main';
const resultBytes = await readFile(join(directory, 'results.json')), result = JSON.parse(resultBytes);
assert.equal(result.status, 'PASS'); selfTest();
const context = new Context(directory); await context.start();
const host = await load(join(directory, 'host-receipt.json'));
equal(host.provenance, result.provenance); assert.equal(BigInt(host.population), 100000n);
assert.equal(host.samples, 32); assert.equal(host.seedBatch, 1000);
const provenance = await verifySources(result.provenance);
assert.equal(provenance.find(x => x.path.endsWith('/bench/minima/run.mjs')).sha256,
  '0623a34392e96cf0477aa581160af8cc7988075c051979abfe83dcee097ab5dc');
const savedArtifacts = await load(join(directory, 'artifacts.json')); equal(savedArtifacts, result.artifacts);
const artifacts = await Promise.all(Object.values(savedArtifacts).map(artifact));
assert.ok(savedArtifacts.reject); assert.deepEqual(savedArtifacts.normal.features, []);
assert.ok(savedArtifacts.reject.features.includes('reject-contract'));
assert.notEqual(savedArtifacts.normal.wasmSha256, savedArtifacts.reject.wasmSha256);
const wasm = savedArtifacts.normal.wasmSha256;
equal((await readFile(join(directory, 'rows.jsonl'), 'utf8')).trim().split('\n').map(x => JSON.parse(x)), result.rows);
assert.equal(result.rows.length, 159); assert.equal(result.profiles.length, 17);
const cases = [{method: 'noop', label: 'noop-32-fresh', count: 0}, ...matrix(),
  ...[12,14,16].map(precision => ({label: `hll-p${precision}-estimate`, method: 'hll_estimate', precision, count: 1})),
  ...[0,1,5,6,8].map(kind => ({method: 'modify', kind, count: 1,
    label: `${['fixed-vec','slot-arena','','','','hylix-map','hylix-vec','','nyxus-map'][kind]}-modify-1`}))];
const starts = Array.from({length: 32}, (_, i) => (BigInt(i + 1) * 7919n + 17n) % 100000n);
equal(host.starts, starts);
const startsFor = row => row.method !== 'hll_observe' ? starts : row.newItems
  ? starts.map((_, i) => 200000n + BigInt(i * row.count))
  : starts.map(start => start % (100000n - BigInt(row.count) + 1n));
function check(actual, row, start, replacements) {
  const model = expected(row, start, replacements);
  if (model.checksum === null) assert.ok(BigInt(actual.checksum) >= 0n && BigInt(actual.checksum) <= BigInt(row.count));
  else assert.equal(BigInt(actual.checksum), model.checksum);
  assert.equal(BigInt(actual.found), model.found); assert.ok(BigInt(actual.body_instructions) > 0n);
  const exact = BigInt(actual.exact_lookups);
  if (['hll_observe','modify','scan'].includes(row.method)) assert.equal(exact, 0n);
  else if (row.method !== 'bloom_lookup' || !row.filtered) assert.equal(exact, BigInt(row.count));
  else assert.ok(exact >= model.found && exact <= BigInt(row.count));
  return {...model, exact, excess: ['hll_observe','modify','scan'].includes(row.method) ? 0n : exact - model.found};
}
function hll(actual, precision, cardinality = 100000) {
  const estimate = Number(actual.estimate), relative = (estimate - cardinality) / cardinality;
  assert.ok(Number.isFinite(estimate) && estimate > 0 && Math.abs(relative) <= 0.1);
  assert.equal(actual.saturated, false); assert.ok(Number.isInteger(actual.zero_registers)
    && actual.zero_registers >= 0 && actual.zero_registers <= 2 ** precision);
  assert.ok(Math.abs(actual.nominal_relative_error - 1.04 / Math.sqrt(2 ** precision)) <= 1e-12);
  if (actual.body_instructions !== undefined) assert.ok(BigInt(actual.body_instructions) > 0n);
  return {precision, trueCardinality: cardinality, estimate, nominalRelativeError: actual.nominal_relative_error,
    trueRelativeError: relative, zeroRegisters: actual.zero_registers, saturated: false,
    qualification: 'Observed accuracy on this input, with a conservative 10% bound; nominal error is not a deterministic guarantee.'};
}
let repliesChecked = 0;
const hllFinal = new Map(), rows = [];
for (let i = 0; i < cases.length; i++) {
  const row = result.rows[i], wanted = cases[i];
  for (const [key, value] of Object.entries(wanted)) equal(row[key], value, row.label);
  const measurement = await context.trace(row.label, 32, row.method, wasm);
  assert.equal(row.tracePath, measurement.tracePath); assert.equal(row.samples, 32);
  if (row.method === 'noop') {rowStatistics(row, measurement, 'heapPageFees'); continue;}
  assert.equal(row.replies.length, 32);
  rowStatistics(row, measurement, 'heapPageFees', row.replies.map(x => x.body_instructions));
  if (row.method === 'hll_estimate') {
    for (const reply of row.replies) {equal(hll(reply, row.precision), row.accuracy); repliesChecked++;}
  } else {
    const args = startsFor(row); equal(row.starts, args); assert.equal(row.requestedItems, row.count * 32);
    const models = row.replies.map((reply, sample) => {repliesChecked++; return check(reply, row, args[sample]);});
    const sum = key => models.reduce((total, model) => total + model[key], 0n);
    equal(row.found, sum('found')); equal(row.misses, sum('misses')); equal(row.excessExactLookups, sum('excess'));
    equal(row.exactLookups, stats(row.replies.map(reply => reply.exact_lookups)));
    if (row.method === 'bloom_lookup' && row.filtered) equal(row.filterFalsePositives, sum('excess'));
    if (row.method === 'hll_observe') {
      equal(row.registerIncreases, stats(row.replies.map(reply => reply.checksum)));
      const cardinality = 100000 + (row.newItems ? 32 * row.count : 0);
      equal(hll({estimate: row.accuracy.estimate, saturated: row.accuracy.saturated,
        zero_registers: row.accuracy.zeroRegisters, nominal_relative_error: row.accuracy.nominalRelativeError}, row.precision, cardinality), row.accuracy);
      if (row.newItems) {
        const key = `${row.precision}/${row.count}`;
        if (hllFinal.has(key)) equal(row.accuracy, hllFinal.get(key)); else hllFinal.set(key, row.accuracy);
      }
    }
    if (row.method === 'modify') equal(row.validation,
      {verifiedStoredValues: 33, originalsRestored: true, warmupIndex: 431n, warmupOutsideMeasuredSeries: true});
  }
  rows.push({label: row.label, instructions: row.instructions, heapFees: row.heapPageFees,
    semanticReplySha256: HASH(JSON.stringify(row.replies.map(({body_instructions, ...reply}) => reply)))});
}
equal(await load(join(directory, 'profiles.json')), result.profiles);
let profileReplies = 0;
for (let i = 0; i < result.profiles.length; i++) {
  const row = profileCases()[i], saved = result.profiles[i]; assert.equal(saved.label, row.label);
  const start = startsFor(row)[1]; equal(saved.start, start);
  const control = await context.trace('reference-' + row.label, 1, row.method, wasm);
  const profiled = await context.trace('profile-' + row.label, 1, row.method, wasm, true);
  equal(profileDetails(profiled), saved.profile);
  equal(control.executions[0], saved.unprofiledCompanion.execution);
  check(saved.measurement, row, start); check(saved.unprofiledCompanion.measurement, row, start); profileReplies += 2;
  equal(Object.fromEntries(Object.entries(saved.measurement).filter(([key]) => key !== 'body_instructions')),
    Object.fromEntries(Object.entries(saved.unprofiledCompanion.measurement).filter(([key]) => key !== 'body_instructions')));
  equal(BigInt(profiled.executions[0].instructions) - BigInt(control.executions[0].instructions), saved.observerInstructionDelta);
}
assert.equal(repliesChecked, 5056); assert.equal(profileReplies, 34);
equal(result.lifecycle.map(stage => [stage.name, stage.status]), [
  'same-wasm-keep', 'incompatible-contract-upgrade-rollback', 'trapped-replacement-rollback',
  'committed-replacement-keep-and-original-value-restore', 'new-hll-batch-idempotency-and-keep'].map(name => [name, 'PASS']));
const before = result.lifecycle[0];
equal(before.reused, [100000n,1n,100000n,2n,0n,456n]); equal(before.reusedAfterKeep, [100000n,3n,100000n,4n,0n,456n]);
equal(await load(join(directory, 'population-samples.json')), before.samples);
for (const entry of before.samples.entries) {
  const index = BigInt(entry.index), current = value(index);
  equal(entry.snapshot, [100000n,current,current,current]);
  for (const kind of entry.kinds) {
    const model = expected({method: 'lookup', kind: kind.kind, pattern: 0, count: 1}, index);
    equal(kind.checksum, model.checksum); equal(kind.found, model.found);
  }
  const model = expected({method: 'bloom_lookup', count: 100, missPercent: 50}, index);
  equal(entry.bloom.checksum, model.checksum); equal(entry.bloom.found, model.found);
}
for (const summary of before.samples.hll) equal(hll({estimate: summary.estimate, saturated: summary.saturated,
  zero_registers: summary.zeroRegisters, nominal_relative_error: summary.nominalRelativeError}, summary.precision), summary);
const afterHll = result.lifecycle.at(-1);
equal(afterHll.hllUpdates.map(x => x.precision), [12,14,16]);
for (const update of afterHll.hllUpdates) assert.ok(BigInt(update.addedRegisterIncreases) >= 0n && BigInt(update.addedRegisterIncreases) <= 1000n);
for (const summary of afterHll.hll) equal(hll({estimate: summary.estimate, saturated: summary.saturated,
  zero_registers: summary.zeroRegisters, nominal_relative_error: summary.nominalRelativeError}, summary.precision, 101000), summary);
const raw = await context.finish(5122, 193);
await save(resolve(process.argv[4]), {status: 'PASS', directory, cohort,
  cohortDisposition: cohort === 'rejected-main' ? 'Rejected shared-SDK experimental cohort; passing correctness evidence does not confer acceptance.' : 'Independent cohort audit; acceptance is owned by root qualification.',
  resultSha256: HASH(resultBytes), auditorSha256: HASH(await readFile(fileURLToPath(import.meta.url))),
  commonSha256: HASH(await readFile(join(HERE, 'cohort-common.mjs'))), artifacts, provenance,
  primaryRows: 159, primaryCommittedExecutions: 5088, savedPrimaryRepliesReplayed: repliesChecked,
  profileRepliesReplayed: profileReplies, lifecycleStages: result.lifecycle, rows, ...raw,
  limitations: ['Lifecycle rejection/KEEP/rollback assertions execute in the pinned runner; only retained lifecycle snapshots can be replayed offline.',
    'HLL new-register counts retain the original bounded check plus matched scalar/batch final accuracy; no exact register model is claimed.',
    'No no-op subtraction. Remaining work after observed heap charges is not pure CPU.']});
console.log(JSON.stringify({status: 'PASS', suite: 'core', primaryReplies: repliesChecked, profileReplies, executions: raw.completeCommittedExecutions, traces: raw.traceCount}));
