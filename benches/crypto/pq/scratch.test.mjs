import assert from 'node:assert/strict';
import test from 'node:test';
import {generate, schemes, width} from './corpus.mjs';
import {prepare, schedule} from './scratch.mjs';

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
  assert.throws(() => prepare(scheme, {mixed: bytes}, {...spec, count: 21}, 2));
});

test('each schedule changes the workload after the largest admitted request and after rejection', () => {
  for (const [id, maximum] of [[0, 500], [1, 256]]) {
    const plan = schedule(id, 32);
    assert.equal(plan[0].phase, 'cold');
    assert.equal(plan.filter(s => s.phase === 'sustained').length, 32);
    assert.equal(Math.max(...plan.map(s => s.count)), maximum);
    const small = plan.findIndex(s => s.phase === 'after-peak');
    assert.equal(plan[small - 1].count, maximum);
    assert.ok(plan.slice(small, small + 12).every(s => s.count === 1));
    assert.deepEqual(plan.slice(-2).map(s => s.count), [0, 100]);
  }
});
