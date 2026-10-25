import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';

export const PAGE_PROFILE_QUERY = '__cdk_rsx_page_profile';
export const PAGE_PROFILE_MAGIC = 0x3150465058535243n;
export const PAGE_PROFILE_METRICS = Object.freeze([
  'heap4kRead', 'heap4kAccessed', 'heap4kDirty',
  'heap64kRead', 'heap64kAccessed', 'heap64kDirty',
  'stable4kRead', 'stable4kAccessed', 'stable4kDirty',
  'stable64kRead', 'stable64kAccessed', 'stable64kDirty',
  'modeledStable64kAccessed', 'modeledStable64kDirty',
]);
const labels = 64, metrics = 14, headerWords = 12;
export const PAGE_PROFILE_RECORD_WORDS = 1 + 2 * metrics + (1 + 2 * labels) * metrics;
const zeros = () => Array(metrics).fill(0n);
const sumRows = rows => rows.reduce((sum, row) => sum.map((value, i) => value + row[i]), zeros());
const same = (a, b, message) => assert.deepEqual(a, b, message);

// Raw query ABI v1; all counters stay BigInt, including values beyond 2^53.
// Parsing preserves invalid coverage flags so calibration can inspect them.
// Workload callers must validate before interpreting any counter.
export function parsePageProfile(bytes) {
  assert.ok(bytes instanceof Uint8Array, 'Page snapshot must be raw bytes');
  assert.ok(bytes.byteLength >= headerWords * 8 && bytes.byteLength % 8 === 0, 'Truncated page snapshot');
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const word = i => view.getBigUint64(i * 8, true);
  const row = start => Array.from({length: metrics}, (_, i) => word(start + i));
  assert.equal(word(0), PAGE_PROFILE_MAGIC, 'Wrong page snapshot magic');
  assert.equal(word(1), 1n, 'Unsupported page snapshot version');
  same([word(5), word(6), word(7), word(11)], [64n, 14n, 3n, 14n], 'Wrong page snapshot dimensions');
  assert.ok(word(4) <= BigInt(Math.floor((bytes.byteLength / 8 - headerWords) / PAGE_PROFILE_RECORD_WORDS)), 'Invalid page entry count');
  const entryCount = Number(word(4));
  assert.equal(bytes.byteLength, (headerWords + entryCount * PAGE_PROFILE_RECORD_WORDS) * 8, 'Trailing or missing page words');
  const header = {version: 1, flags: word(2), completedEntries: word(3), entryCount,
    labelCount: labels, metricCount: metrics, rowKindCount: 3, tableCapacity: word(8),
    scratchBase: word(9), scratchLength: word(10), wordsPerRow: metrics};
  const entries = Array.from({length: entryCount}, (_, id) => {
    const start = headerWords + id * PAGE_PROFILE_RECORD_WORDS;
    return {id, completedCount: word(start), maxGlobal: row(start + 1), lastGlobal: row(start + 1 + metrics),
      global: row(start + 1 + 2 * metrics),
      exclusive: Array.from({length: labels}, (_, label) => row(start + 1 + 3 * metrics + label * metrics)),
      ancestor: Array.from({length: labels}, (_, label) => row(start + 1 + 3 * metrics + (labels + label) * metrics))};
  });
  return {header, entries};
}

function validateGlobal(row) {
  for (const memory of [0, 6]) {
    for (const size of [0, 3]) {
      assert.ok(row[memory + size] <= row[memory + size + 1], 'Reads exceed accessed pages');
      assert.ok(row[memory + size + 2] <= row[memory + size + 1], 'Dirty exceeds accessed pages');
    }
    for (const kind of [0, 1, 2]) {
      const small = row[memory + kind], large = row[memory + 3 + kind];
      assert.ok(large <= small && small <= large * 16n, '4KiB/64KiB page counts are inconsistent');
    }
  }
  assert.ok(row[12] <= row[10], 'Modeled stable access exceeds logical64 coverage');
  assert.equal(row[13], row[11], 'Stable writes must model dirty tracking');
  assert.ok(row[13] <= row[12], 'Modeled stable dirty exceeds modeled access');
}
export function validatePageProfile(snapshot) {
  assert.equal(snapshot.header.flags, 0n, 'Page coverage invalid: table, counter or scope overflow');
  const capacity = snapshot.header.tableCapacity;
  assert.ok(capacity > 0n && (capacity & (capacity - 1n)) === 0n, 'Page table capacity must be a power of two');
  assert.equal(snapshot.entries.reduce((sum, entry) => sum + entry.completedCount, 0n), snapshot.header.completedEntries);
  for (const entry of snapshot.entries) {
    validateGlobal(entry.global);
    same(sumRows(entry.exclusive), entry.global, 'Exclusive first-touch owners must sum to global counts');
    same(entry.ancestor[0], zeros(), 'Unscoped label has no ancestor row');
    for (const row of entry.ancestor) for (let i = 0; i < metrics; i++) {
      assert.ok(row[i] <= entry.global[i], 'Ancestor first events exceed global events');
    }
    for (let i = 0; i < metrics; i++) {
      assert.ok(entry.lastGlobal[i] <= entry.maxGlobal[i], 'Last pages exceed lifetime maximum');
      assert.ok(entry.maxGlobal[i] <= entry.global[i], 'Lifetime maximum exceeds cumulative pages');
      assert.ok(entry.global[i] <= entry.completedCount * entry.maxGlobal[i], 'Cumulative pages exceed count times maximum');
    }
  }
  return snapshot;
}

const subtract = (before, after) => after.map((value, i) => {
  const delta = value - before[i]; assert.ok(delta >= 0n, 'Page counters decreased'); return delta;
});
export function pageProfileDelta(before, after) {
  validatePageProfile(before); validatePageProfile(after);
  const descriptor = value => {const {flags, completedEntries, ...layout} = value.header; return layout;};
  same(descriptor(before), descriptor(after), 'Page snapshot layout changed');
  const completedEntries = after.header.completedEntries - before.header.completedEntries;
  assert.ok(completedEntries >= 0n, 'Completed page entries decreased');
  const entries = after.entries.map((entry, i) => {
    const old = before.entries[i], completedCount = entry.completedCount - old.completedCount;
    assert.ok(completedCount >= 0n, 'Completed page entry count decreased');
    const delta = {id: entry.id, completedCount, global: subtract(old.global, entry.global),
      exclusive: entry.exclusive.map((row, label) => subtract(old.exclusive[label], row)),
      ancestor: entry.ancestor.map((row, label) => subtract(old.ancestor[label], row)),
      lifetimeMaximum: entry.maxGlobal, lastGlobal: completedCount ? entry.lastGlobal : null};
    same(sumRows(delta.exclusive), delta.global, 'Interval exclusive ownership does not reconcile');
    validateGlobal(delta.global);
    if (!completedCount) same(delta.global, zeros(), 'Pages changed without a completed entry');
    return delta;
  });
  assert.equal(entries.reduce((sum, entry) => sum + entry.completedCount, 0n), completedEntries);
  return {completedEntries, entries};
}

export function aggregatePageDeltas(rows) {
  assert.ok(rows.length > 0);
  const count = rows[0].delta.entries.length;
  const entries = Array.from({length: count}, (_, id) => ({id, completedCount: 0n, global: zeros(),
    exclusive: Array.from({length: labels}, zeros), ancestor: Array.from({length: labels}, zeros),
    lifetimeMaximum: zeros()}));
  for (const {delta} of rows) {
    assert.equal(delta.entries.length, count);
    for (const [id, newer] of delta.entries.entries()) {
      const target = entries[id]; target.completedCount += newer.completedCount;
      target.global = target.global.map((value, i) => value + newer.global[i]);
      for (const kind of ['exclusive', 'ancestor']) for (let label = 0; label < labels; label++) {
        target[kind][label] = target[kind][label].map((value, i) => value + newer[kind][label][i]);
      }
      target.lifetimeMaximum = target.lifetimeMaximum.map((value, i) => value > newer.lifetimeMaximum[i] ? value : newer.lifetimeMaximum[i]);
    }
  }
  return {scope: 'Committed successful replicated entries only. Exclusive first-touch owners sum to global counts. Ancestor rows overlap and attribute first events, not every page subsequently used by a scope. Maxima are lifetime maxima, not interval maxima.',
    metricOrder: PAGE_PROFILE_METRICS, completedEntries: rows.reduce((sum, row) => sum + row.delta.completedEntries, 0n), entries,
    perCanister: rows.map(({canister, delta}) => ({canister, completedEntries: delta.completedEntries,
      entries: delta.entries.map(({id, completedCount, global, lifetimeMaximum, lastGlobal}) => ({id, completedCount, global, lifetimeMaximum, lastGlobal}))}))};
}

// No reset update: query-only snapshots preserve contiguous primary/tail
// boundaries. Keep compressed raw words for independent decoding, not per-page
// JSON. Save coverage failures before rejecting their interpretation.
export async function capturePageProfiles(pic, cells, metadata, sender, directory, prefix) {
  assert.equal(metadata.format, 'cdk-rsx-page-profile-v1');
  assert.equal(metadata.query, `canister_query ${PAGE_PROFILE_QUERY}`);
  assert.equal(metadata.metric_count, metrics);
  const time = await pic.getTime();
  const balances = await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)));
  const rows = await Promise.allSettled(cells.map(async (cell, index) => {
    const response = await pic.client.queryCall({canisterId: cell.canisterId, sender,
      method: PAGE_PROFILE_QUERY, payload: new Uint8Array()});
    const raw = Uint8Array.from(response.body), compressed = gzipSync(raw);
    const path = new URL(`${prefix}-${index}.bin.gz`, directory);
    await writeFile(path, compressed, {flag: 'wx'});
    const evidence = {path: path.pathname, bytes: compressed.length,
      sha256: createHash('sha256').update(compressed).digest('hex'), rawBytes: raw.length,
      rawSha256: createHash('sha256').update(raw).digest('hex')};
    try {
      const snapshot = parsePageProfile(raw);
      assert.equal(snapshot.header.entryCount, metadata.entries.length);
      assert.equal(snapshot.header.scratchBase, BigInt(metadata.scratch.base));
      assert.equal(snapshot.header.scratchLength, BigInt(metadata.scratch.len));
      evidence.flags = snapshot.header.flags;
      return {canister: cell.canisterId.toText(), snapshot, evidence};
    } catch (error) {
      error.pageProfileRaw = evidence;
      throw error;
    }
  }));
  const evidence = {scope: 'Read-only raw snapshots, before management inspection. No time advance or cycle debit.',
    time, rows: rows.map(row => row.status === 'fulfilled'
      ? {canister: row.value.canister, ...row.value.evidence}
      : {...row.reason.pageProfileRaw, error: String(row.reason)})};
  await writeFile(new URL(`${prefix}-index.json`, directory), JSON.stringify(evidence,
    (_, value) => typeof value === 'bigint' ? value.toString() : value, 2) + '\n', {flag: 'wx'});
  assert.equal(await pic.getTime(), time, 'Page queries must not execute replica rounds');
  assert.deepEqual(await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId))), balances,
    'Page queries must not change measured cycle balances');
  for (const row of rows) {
    if (row.status === 'rejected') throw row.reason;
    validatePageProfile(row.value.snapshot);
  }
  return rows.map(row => row.value);
}

export function summarizePageInterval(before, after, metadata) {
  assert.equal(before.length, after.length);
  const rows = after.map((row, i) => {
    assert.equal(row.canister, before[i].canister);
    return {canister: row.canister, delta: pageProfileDelta(before[i].snapshot, row.snapshot)};
  });
  const aggregate = aggregatePageDeltas(rows);
  const names = new Map([{id: 0, label: 'unscoped'}, ...metadata.scopes].map(row => [row.id, row.label]));
  const nonzero = row => row.some(value => value !== 0n);
  aggregate.entries = aggregate.entries.map((entry, id) => {
    assert.equal(metadata.entries[id].id, id);
    const scoped = kind => entry[kind].flatMap((values, label) => nonzero(values)
      ? [{id: label, label: names.get(label) ?? `undeclared.${label}`, values}] : []);
    return {...entry, label: metadata.entries[id].label,
      exclusive: scoped('exclusive'), ancestor: scoped('ancestor'),
      modeledTrackingInstructions: {heap: 80_000n * (entry.global[4] + entry.global[5]),
        stable: 80_000n * (entry.global[12] + entry.global[13])}};
  });
  return {...aggregate, rawBefore: before.map(row => row.evidence), rawAfter: after.map(row => row.evidence),
    modelScope: 'Pinned IC first-access/dirty projection for the marker-enabled input program in this profiled execution. Stable model includes first-read helper exemption. Logical memory.copy(a,a) writes can overpredict actual dirty tracking. Not an exact Counter0 decomposition, ordinary-code remainder, or percentage of unprofiled production cost. Private injected helpers are excluded logically but their real instructions/tracking and scheduling distortion remain.'};
}
