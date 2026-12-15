import assert from 'node:assert/strict';
import test from 'node:test';
import {MiB, changedPages, checkIslands, controlImage, controlReport, digest, historyImage,
  modes, page, sampleImage, sampleReport, shapes, sizes} from './corpus.mjs';
import {compare} from './summary.mjs';

test('five heap patterns, seeded zeroing and both split calls', () => {
  const zero = Buffer.alloc(MiB), full = controlImage('Leave', 17);
  assert.equal(changedPages(zero, full).length, 256);
  assert.equal(changedPages(full, zero).length, 256);
  assert.deepEqual(changedPages(zero, controlImage('Restore', 17)), []);
  assert.deepEqual(changedPages(zero, controlImage('OneByte', 17)), [0]);
  assert.deepEqual(changedPages(zero, controlImage('Regions', 17)), Array.from({length: 16}, (_, i) => i * 16));
  assert.deepEqual(changedPages(zero, controlImage('Boundary', 17)), [0, 1]);
  const seeded = controlImage('Seeded');
  assert.deepEqual(changedPages(seeded, zero), [0]);
  assert.equal(controlReport('ClearOnly', 41, seeded).digest, digest(seeded));
  assert.equal(controlReport('Stable', 17, zero).digest, digest(full));
  assert.equal(controlReport('Boundary', 17, zero).cleared, MiB - 2);
});

test('same work in every mode, sparse islands, odd tail, changing input, one clear', () => {
  for (const shape of shapes) for (const cap of sizes) {
    const data = {cap, shape, seed: 11};
    const reports = modes.map(mode => sampleReport({...data, mode}));
    const {borrowed, written, digest: hash, passes} = reports[0];
    for (const report of reports) {
      assert.deepEqual([report.borrowed, report.written, report.digest, report.passes], [borrowed, written, hash, passes]);
    }
    assert.deepEqual(reports.map(r => r.cleared), [0, 0, borrowed, borrowed, borrowed]);
    assert.equal(sampleImage({...data, mode: 'Dirty'}, reports[1]).nonzero, written / passes);
    assert.equal(sampleImage({...data, mode: 'Sdk'}, reports[4]).nonzero, 0);
    if (cap > 0) {
      assert.notEqual(sampleReport({...data, mode: 'Sdk', seed: 18}).digest, hash);
      if (shape === 'Reuse') assert.equal(written, 4 * borrowed);
      if (shape === 'Prefix') assert.equal(borrowed, page - 3);
      if (shape === 'Sparse' && cap === 8 * MiB) assert.equal(written, 2048);
    }
  }
});

test('history stores the count, first 32 payload bytes and padding', () => {
  const saved = historyImage(5, 37, 4096);
  assert.equal(saved.length, page);
  assert.equal(saved.readBigUInt64LE(), 5n);
  assert.deepEqual(saved.subarray(8, 40), Buffer.alloc(32, 37));
  assert.deepEqual(saved.subarray(40), Buffer.alloc(page - 40, 5));
  assert.deepEqual(historyImage(1, 37, 0).subarray(8, 40), Buffer.alloc(32));
});

test('compare matches work before reporting signed extra cost per positive saving', () => {
  const a = {mode: 'Dirty', sample: 1, shape: 'Dense', cap: page, bits: 64, history: false, seed: 18,
    passes: 1, borrowed: page, written: page, digest: 123, historySha256: 'saved',
    instructions: 200, delta: {bytes: page * 2}};
  const b = {...a, mode: 'Fill', instructions: 220, delta: {bytes: page}};
  assert.deepEqual(compare([b], [a]), {bytesSaved: page, extraInstructions: 20, extraPerKiBSaved: 5});
  assert.equal(compare([a], [b]).extraPerKiBSaved, null);
  assert.equal(compare([b], [b]).extraPerKiBSaved, null);
  assert.equal(compare([{...b, instructions: 192}], [a]).extraPerKiBSaved, -2);
  for (const change of [{cap: 0}, {sample: 0}, {borrowed: 1}, {written: 1}, {digest: 0}, {historySha256: 'other'}, {seed: 3}]) {
    assert.throws(() => compare([{...b, ...change}], [a]));
  }
});

test('range loans preserve logical writes and reject a touched gap or a missing island', () => {
  const data = {cap: MiB, shape: 'Sparse', seed: 37};
  const full = sampleReport({...data, mode: 'Sdk'});
  const ranges = sampleReport({...data, mode: 'Ranges'});
  assert.deepEqual(ranges, {...full, borrowed: 256, cleared: 256});
  assert.equal(sampleImage({...data, mode: 'Ranges'}, ranges).digest, digest(Buffer.alloc(256)));
  const touches = [[1, 2], [16, 17], [20, 21], [24, 25], [28, 29], [32, 33]];
  assert.equal(checkIslands(MiB, MiB, touches), 4);
  assert.throws(() => checkIslands(MiB, MiB, [...touches, [17, 18]]));
  assert.throws(() => checkIslands(MiB, MiB, touches.slice(0, -2)));
  assert.throws(() => sampleReport({...data, mode: 'Ranges', shape: 'Dense'}));
});
