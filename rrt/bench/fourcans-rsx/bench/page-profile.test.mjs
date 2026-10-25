import assert from 'node:assert/strict';
import {test} from 'node:test';
import {mkdtemp, readFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {PAGE_PROFILE_MAGIC, PAGE_PROFILE_RECORD_WORDS, parsePageProfile, validatePageProfile, pageProfileDelta, aggregatePageDeltas, capturePageProfiles, summarizePageInterval} from './page-profile.mjs';

const zero = () => Array(14).fill(0n);
function snapshot({count = 1n, flags = 0n, values = [1n, 1n, 1n, 1n, 1n, 1n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n], label = 32} = {}) {
  const words = Array(12 + PAGE_PROFILE_RECORD_WORDS).fill(0n);
  words.splice(0, 12, PAGE_PROFILE_MAGIC, 1n, flags, count, 1n, 64n, 14n, 3n, 65536n, 0x100000000n, 2162688n, 14n);
  const at = 12; words[at] = count;
  for (const start of [at + 1, at + 15, at + 29, at + 43 + label * 14, at + 43 + (64 + label) * 14]) words.splice(start, 14, ...values);
  // A nested ancestor overlaps the innermost label; label0 is unscoped only.
  words.splice(at + 43 + (64 + 31) * 14, 14, ...values);
  const raw = new Uint8Array(words.length * 8), view = new DataView(raw.buffer);
  words.forEach((word, i) => view.setBigUint64(i * 8, word, true));
  return raw;
}
const writeWord = (raw, index, value) => new DataView(raw.buffer, raw.byteOffset, raw.byteLength).setBigUint64(index * 8, value, true);

test('raw ABI preserves u64 precision, byte offsets and independent dirty ownership', () => {
  const values = [9007199254740993n, 9007199254740993n, 0n, 9007199254740993n, 9007199254740993n, 0n, ...zero().slice(6)];
  const raw = snapshot({values}), padded = new Uint8Array(raw.length + 9); padded.set(raw, 3);
  const parsed = validatePageProfile(parsePageProfile(padded.subarray(3, 3 + raw.length)));
  assert.equal(parsed.header.scratchBase, 4294967296n);
  assert.equal(parsed.entries[0].global[0], 9007199254740993n);
  assert.deepEqual(parsed.entries[0].exclusive[32], values);
});

test('rejects malformed schemas, truncation/trailing data and flagged coverage', () => {
  for (const [index, value] of [[0, 0n], [1, 2n], [5, 63n], [6, 11n], [7, 2n], [11, 11n], [4, 2n]]) {
    const raw = snapshot(); writeWord(raw, index, value); assert.throws(() => parsePageProfile(raw));
  }
  const raw = snapshot(); assert.throws(() => parsePageProfile(raw.subarray(0, raw.length - 1)));
  assert.throws(() => parsePageProfile(new Uint8Array(raw.length + 8)));
  const flagged = parsePageProfile(snapshot({flags: 1n})); assert.equal(flagged.header.flags, 1n);
  assert.throws(() => validatePageProfile(flagged), /coverage invalid/);
});

test('exclusive first-event rows reconcile while ancestors overlap', () => {
  const parsed = parsePageProfile(snapshot()); validatePageProfile(parsed);
  assert.equal(parsed.entries[0].ancestor[31][1], parsed.entries[0].ancestor[32][1]);
  parsed.entries[0].exclusive[31][1] = 1n;
  assert.throws(() => validatePageProfile(parsed), /Exclusive first-touch/);
});

test('counter deltas preserve interval sums and lifetime maximum semantics', () => {
  const before = parsePageProfile(snapshot({count: 0n, values: zero()}));
  const after = parsePageProfile(snapshot());
  const delta = pageProfileDelta(before, after);
  assert.equal(delta.completedEntries, 1n); assert.equal(delta.entries[0].global[1], 1n);
  const same = pageProfileDelta(after, after); assert.equal(same.entries[0].lastGlobal, null);
  const aggregate = aggregatePageDeltas([{canister: 'a', delta}, {canister: 'b', delta}]);
  assert.equal(aggregate.completedEntries, 2n); assert.equal(aggregate.entries[0].global[1], 2n);
  assert.equal(aggregate.entries[0].exclusive[32][1], 2n); assert.equal(aggregate.entries[0].lifetimeMaximum[1], 1n);
  assert.throws(() => pageProfileDelta(after, before), /decreased|completedCount|false/);
});

test('validates read/access/dirty sets without imposing per-scope subset assumptions', () => {
  const raw = snapshot(), parsed = parsePageProfile(raw);
  parsed.entries[0].exclusive[32][0] = 0n; parsed.entries[0].exclusive[33][0] = 1n;
  validatePageProfile(parsed); // Read can first occur in a later scope after another scope wrote.
  parsed.entries[0].global[3] = 2n;
  assert.throws(() => validatePageProfile(parsed), /Reads exceed|4KiB/);
});

test('stable modeled columns preserve helper exemption and write tracking separately', () => {
  const values = [0n,0n,0n,0n,0n,0n, 2n,2n,1n, 1n,1n,1n, 1n,1n];
  validatePageProfile(parsePageProfile(snapshot({values})));
  values[12]=0n; assert.throws(() => validatePageProfile(parsePageProfile(snapshot({values}))), /modeled access/);
  const helper = [0n,0n,0n,0n,0n,0n, 1n,1n,0n, 1n,1n,0n, 0n,0n];
  validatePageProfile(parsePageProfile(snapshot({values:helper})));
});

test('query snapshots save raw evidence, preserve boundaries and reject invalid coverage', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'rsx-page-snapshot-'));
  try {
    const url = pathToFileURL(directory + '/');
    let raw = snapshot({count: 0n, values: zero()}), queries = 0;
    const metadata = {format: 'cdk-rsx-page-profile-v1', metric_count: 14,
      query: 'canister_query __cdk_rsx_page_profile', scratch: {base: 4294967296, len: 2162688},
      entries: [{id: 0, label: 'canister_update start'}], scopes: [{id: 31, label: 'outer'}, {id: 32, label: 'body'}]};
    const cells = [{canisterId: {toText: () => 'test'}}];
    const pic = {getTime: async () => 600, getCyclesBalance: async () => 1000,
      client: {queryCall: async args => {
        assert.equal(args.method, '__cdk_rsx_page_profile'); assert.equal(args.payload.length, 0);
        queries++; return {body: raw};
      }}};
    const before = await capturePageProfiles(pic, cells, metadata, 'owner', url, 'before');
    raw = snapshot();
    const after = await capturePageProfiles(pic, cells, metadata, 'owner', url, 'after');
    const summary = summarizePageInterval(before, after, metadata);
    assert.equal(summary.completedEntries, 1n); assert.equal(summary.entries[0].label, 'canister_update start');
    assert.equal(summary.entries[0].modeledTrackingInstructions.heap, 160000n);
    assert.deepEqual(gunzipSync(await readFile(after[0].evidence.path)), Buffer.from(raw));
    raw = snapshot({flags: 4n});
    await assert.rejects(capturePageProfiles(pic, cells, metadata, 'owner', url, 'invalid'), /coverage invalid/);
    assert.equal(JSON.parse(await readFile(join(directory, 'invalid-index.json'), 'utf8')).rows[0].flags, '4');
    assert.equal(queries, 3);
  } finally {await rm(directory, {recursive: true, force: true})}
});
