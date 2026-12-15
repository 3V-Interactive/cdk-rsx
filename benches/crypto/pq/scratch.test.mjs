import assert from 'node:assert/strict';
import test from 'node:test';
import {generate, schemes, validateCorpus, width} from './corpus.mjs';
import {checkGroups, mlGroups, prepare, schedule, windows} from './scratch.mjs';

test('ML group policy comparisons rotate whole claims and enforce the expected key layout', () => {
  const scheme = schemes.get('ml-dsa-44');
  const plan = mlGroups(12);
  assert.equal(plan.filter(s => s.phase === 'sustained').length, 120);
  assert.deepEqual(plan.slice(-2).map(s => s.count), [0, 85]);
  for (const [population, period] of Object.entries({distinct: 500, 'one-key': 1,
    interleaved: 13, two: 42, three: 28, mixed: 0})) {
    const bytes = Buffer.alloc(500 * width(scheme));
    for (let i = 0; i < 500; i++) {
      bytes.writeUInt16LE(period ? i % period : i % 3 ? i : 0, i * width(scheme));
      bytes.writeUInt16LE(i, i * width(scheme) + scheme.pk);
    }
    checkGroups(scheme, bytes, population);
    const cells = plan.filter(s => s.phase === 'sustained' && s.population === population);
    for (const cell of cells) {
      const {bytes: packet, keys} = prepare(scheme, {[population]: bytes}, cell, cell.sample % 3, 85);
      assert.equal(packet.readUInt16LE(scheme.pk), (cell.sample % 3) * 85);
      if (period) assert.equal(keys, Math.min(period, cell.count));
      else assert.ok(keys > 13 && keys < cell.count);
    }
    bytes.writeUInt16LE(65535, 3 * width(scheme));
    if (period !== 500) assert.throws(() => checkGroups(scheme, bytes, population));
  }
});

test('rotations preserve complete records, reuse counts and mixed ordering', () => {
  const scheme = schemes.get('ml-dsa-44');
  const bytes = generate('ml-dsa-44', 20, 'mixed').bytes;
  const stride = width(scheme);
  const spec = {count: 19, population: 'mixed', pattern: 'mixed'};
  const a = prepare(scheme, {mixed: bytes}, spec, 1);
  assert.equal(a.keys, 10);
  assert.deepEqual(a.bytes.subarray(0, stride), bytes.subarray(17 * stride, 18 * stride));
  assert.deepEqual([...a.verdicts], Array.from({length: 19}, (_, i) => 1 - i % 2));
  assert.notDeepEqual(a.bytes, prepare(scheme, {mixed: bytes}, spec, 2).bytes);
  const rotated = prepare(scheme, {mixed: bytes}, spec, 1, 10);
  assert.deepEqual(rotated.bytes.subarray(0, stride), bytes.subarray(10 * stride, 11 * stride));
  assert.deepEqual(prepare(scheme, {mixed: bytes}, spec, 2, 10), prepare(scheme, {mixed: bytes}, spec, 0));
  assert.throws(() => prepare(scheme, {mixed: bytes}, {...spec, count: 21}, 2));
});

test('each schedule changes the workload after the largest admitted request and after rejection', () => {
  for (const [id, maximum] of [[0, 500], [1, 256], [3, 500]]) {
    const plan = schedule(id, 32);
    assert.equal(plan[0].phase, 'cold');
    assert.equal(plan.filter(s => s.phase === 'sustained').length, 32);
    assert.equal(Math.max(...plan.map(s => s.count)), maximum);
    const small = plan.findIndex(s => s.phase === 'after-peak');
    assert.equal(plan[small - 1].count, maximum);
    assert.ok(plan.slice(small, small + 12).every(s => s.count === 1));
    assert.deepEqual(plan.slice(-2).map(s => s.count), [0, 100]);
    if (id === 3) assert.ok(plan.every(s => s.population === 'distinct' && s.pattern !== 'early'));
  }
});

test('full ML-DSA turnover checks five disjoint windows and preserves the 500-row admission bound', () => {
  const ml = schemes.get('ml-dsa-44');
  const {bytes} = generate('ml-dsa-44', 1, 'distinct');
  const repeated = Buffer.alloc(2500 * width(ml), bytes);
  assert.throws(() => validateCorpus(ml, repeated, 'distinct'), /invalid corpus length/);
  assert.throws(() => validateCorpus(ml, repeated, 'distinct', true), /claim count/);
  assert.throws(() => validateCorpus(ml, bytes, 'distinct', true));
  assert.throws(() => windows(ml, [501], 1, 'distinct', 'valid'));
  for (let i = 0; i < 5; i++) repeated.fill(i, i * 500 * width(ml), (i + 1) * 500 * width(ml));
  const spec = {count: 500, population: 'distinct', pattern: 'valid'};
  for (let i = 0; i < 6; i++) {
    const row = prepare(ml, {distinct: repeated}, spec, i, 500);
    assert.deepEqual(row.bytes, Buffer.alloc(500 * width(ml), i % 5));
  }
});

test('XMSS restarts each size at the first whole record and wraps at the corpus boundary', () => {
  const scheme = schemes.get('lean-xmss');
  const stride = width(scheme);
  const distinct = Buffer.alloc(500 * stride);
  for (let i = 0; i < 500; i++) distinct.fill(i % 251, i * stride, (i + 1) * stride);
  const plan = windows(scheme, [99, 500], 5, 'distinct', 'valid');
  assert.equal(plan.length, 12);
  for (const [i, spec] of plan.entries()) {
    assert.equal(spec.sample, i % 6);
    const {bytes, verdicts, keys} = prepare(scheme, {distinct}, spec, spec.sample, 100);
    const offset = (spec.sample % 5) * 100 * stride;
    assert.deepEqual(bytes, Buffer.concat([distinct, distinct]).subarray(offset, offset + stride * spec.count));
    assert.equal(keys, 0);
    assert.deepEqual([...verdicts], Array(spec.count).fill(1));
  }
  assert.equal(plan[6].phase, 'first-size');
  for (const batches of [[0], [1, 1], [1.5], [501]]) {
    assert.throws(() => windows(scheme, batches, 1, 'distinct', 'valid'));
  }
  assert.throws(() => windows(scheme, [99], 2, 'one-key', 'valid'));
  assert.throws(() => windows(schemes.get('lean-sphincs'), [500], 1, 'distinct', 'valid'));
});

test('paired costs require the same request, decisions, prepared work and retained state', async () => {
  const {distribution, paired} = await import('./scratch-summary.mjs');
  const control = {bits: 64, mode: 'reuse', step: 1, requestSha256: 'same', preparedKeys: 42, checked: 100,
    historySha256: 'state', verdicts: [1, 0], delta: {bytes: 12288}, instructions: 10000};
  const clean = {...control, mode: 'clean', delta: {bytes: 4096}, instructions: 10800};
  assert.deepEqual(paired(clean, control), {saved: 8192, added: 800, perKiB: 100});
  assert.equal(paired(control, clean).perKiB, null);
  for (const mismatch of [{requestSha256: 'other'}, {preparedKeys: 1}, {checked: 1}, {historySha256: 'other'},
    {verdicts: [0, 1]}, {bits: 32}, {step: 0}]) assert.throws(() => paired({...clean, ...mismatch}, control));
  assert.deepEqual(distribution([6, 0, 2, 1]), {median: 1.5, max: 6, p95: 6, total: 9});
});

test('build comparisons permit new counters but reject altered work and missing captures', async () => {
  const {matchBuilds, paired} = await import('./scratch-summary.mjs');
  const a = {name: 'ml-dsa-44', mode: 'clean', method: 'scoped_verify_pq', trace: 'measure',
    requestSha256: 'a'.repeat(64), rawSha256: 'b'.repeat(64), historySha256: 'c'.repeat(64),
    preparedKeys: 2, checked: 2, verdicts: [1, 0], sample: 0, step: 0, granted: 100, cleared: 100,
    body: 4000, replySha256: 'old', delta: {crossChecked: true},
    accounting: {physicalAttempts: 1, allAttemptMemoryDetailsAvailable: true}};
  const b = {...a, body: 3000, replySha256: 'new'};
  matchBuilds([a], [b]);
  assert.throws(() => paired(a, b));
  assert.throws(() => matchBuilds([a], []));
  for (const mismatch of [{step: 1}, {sample: 1}, {method: 'other'}, {mode: 'reuse'},
    {rawSha256: 'd'.repeat(64)}, {cleared: 0}, {preparedKeys: 1}, {verdicts: [0, 1]},
    {delta: {crossChecked: false}}, {accounting: {...a.accounting, physicalAttempts: 2}}]) {
    assert.throws(() => matchBuilds([a], [{...b, ...mismatch}]));
  }
});

test('window join checks ordered raw records, canonical claims, verdicts and precise costs', async () => {
  const {matchWindows} = await import('./windows.mjs');
  const {digest} = await import('./corpus.mjs');
  const stride = width(schemes.get('lean-xmss'));
  const corpus = Buffer.alloc(500 * stride);
  for (let i = 0; i < 500; i++) corpus.writeUInt32LE(i, i * stride);
  const direct = [], proofs = [], inputs = [];
  for (let sample = 0; sample < 5; sample++) {
    const start = sample * 100 * stride;
    const raw = corpus.subarray(start, start + stride);
    const rawSha256 = digest(raw);
    const claims = digest(Buffer.concat([Buffer.of(1), Buffer.alloc(7), raw.subarray(0, 72), Buffer.alloc(9)]));
    inputs.push({n: 1, variant: sample, rawBytes: stride, rawSha256, claimBytes: 89, claims, proof: 'proof' + sample});
    const cost = {instructions: 123, pageInstructions: 10, requestBytes: 2000, replyBytes: 15,
      delta: {bytes: 4096, heapBytes: 4096, stableBytes: 0, available: true, crossChecked: true},
      accounting: {physicalAttempts: 1, committedMessageInstructions: '123', allAttemptMemoryDetailsAvailable: true}};
    const row = {...cost, trace: 'measure', sample, rawSha256, step: sample, count: 1, bits: 64,
      name: 'lean-xmss', backend: 'x2', history: false, population: 'distinct', pattern: 'valid',
      checked: 1, verdicts: [1], stableDirty: 0, heapDirty: 2, requestSha256: 'wire' + sample};
    direct.push({...row, mode: 'ordinary', method: 'fresh_verify_pq'}, {...row, mode: 'clean', method: 'scoped_verify_pq'});
    proofs.push({...cost, n: 1, sample, variant: sample, method: 'scoped_verify', requestSha256: digest(raw),
      report: {status: 'ok', borrowed_bytes: 526288, cleared_bytes: 526288},
      profile: null, pageBytes: '65536', complete: true, dirtyStable: 0, dirtyHeap: 2});
  }
  const check = () => matchWindows(corpus, direct, proofs, inputs, 'lean-xmss', false, 'wasm64-unknown-unknown');
  assert.equal(check().length, 5);
  for (const [object, field, value] of [[inputs[2], 'claims', 'other'], [direct[4], 'rawSha256', 'other'],
    [direct[7], 'verdicts', [0]], [proofs[3], 'variant', 1], [proofs[1].delta, 'crossChecked', false],
    [proofs[0].report, 'cleared_bytes', 0], [proofs[0], 'requestSha256', proofs[1].requestSha256]]) {
    const saved = object[field];
    object[field] = value;
    assert.throws(check);
    object[field] = saved;
  }
  // At N1, each 13-signer window has one key even though the entire
  // population mixes signers. The claim must still bind that exact row.
  const mixed = Buffer.alloc(1500 * stride);
  for (let i = 0; i < 1500; i++) {
    mixed.writeUInt32LE(i % 13, i * stride);
    mixed.writeUInt32LE(i, i * stride + 36);
    mixed.writeUInt32LE(Math.floor(i / 13), i * stride + 72);
  }
  const short = inputs.slice(0, 3).map((input, i) => {
    const raw = mixed.subarray(i * 500 * stride, (i * 500 + 1) * stride);
    return {...input, rawSha256: digest(raw),
      claims: digest(Buffer.concat([Buffer.of(1), Buffer.alloc(7), raw.subarray(0, 72), Buffer.alloc(9)]))};
  });
  const calls = direct.slice(0, 6).map(row =>
    ({...row, population: 'mixed', rawSha256: short[row.sample].rawSha256}));
  const joined = () => matchWindows(mixed, calls, proofs.slice(0, 3), short,
    'lean-xmss', false, 'wasm64-unknown-unknown');
  assert.equal(joined().length, 3);
  short[1].claims = short[0].claims;
  assert.throws(joined, /claim set/);
  proofs.pop();
  assert.throws(check);
});

test('mixed XMSS windows use new claims and never reuse a leaf of the same key', () => {
  const scheme = schemes.get('lean-xmss'), stride = width(scheme);
  const mixed = Buffer.alloc(1500 * stride);
  for (let i = 0; i < 1500; i++) {
    mixed.writeUInt32LE(i % 13, i * stride);
    mixed.writeUInt32LE(i, i * stride + 36);
    mixed.writeUInt32LE(Math.floor(i / 13), i * stride + 72);
  }
  assert.deepEqual(validateCorpus(scheme, mixed, 'mixed', true), {keys: 13, claims: 1500});
  assert.throws(() => validateCorpus(scheme, mixed, 'distinct', true));
  const plan = windows(scheme, [256, 500], 5, 'mixed', 'valid');
  for (const spec of plan) {
    const start = spec.sample % 3 * 500 * stride;
    assert.deepEqual(prepare(scheme, {mixed}, spec, spec.sample, 500).bytes,
      mixed.subarray(start, start + spec.count * stride));
  }
  mixed.writeUInt32LE(0, 1300 * stride + 72);
  assert.throws(() => validateCorpus(scheme, mixed, 'mixed', true), /repeated XMSS leaf/);
});
