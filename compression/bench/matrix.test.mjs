import assert from 'node:assert/strict';
import test from 'node:test';
import {ALL_SIZES, matrix, options, synthetic} from './matrix.mjs';

test('screen is compact; full matrix retains explicit bounded or rejected actual workloads', () => {
  assert.equal(matrix(options([])).length, 12);
  const rows = matrix(options(['--suite', 'full']));
  assert.equal(rows.length, ALL_SIZES.length * 5 * 2 * 2);
  assert.ok(rows.some(r => r.length === 1_900_000 && r.batch === 500 && !r.admitted));
  assert.ok(rows.some(r => r.length === 1_900_000 && r.batch === 1 && r.admitted));
  for (const row of rows) assert.equal(row.logicalBytes, row.length * row.batch);
});
test('fixtures are deterministic and pattern-distinct at actual lengths', () => {
  assert.deepEqual(synthetic(65536, 'random'), synthetic(65536, 'random'));
  assert.notDeepEqual(synthetic(65536, 'repeat'), synthetic(65536, 'random'));
  assert.equal(synthetic(1_900_000, 'random').length, 1_900_000);
});
test('reject malformed dimensions and keep single-output diagnostic explicit', () => {
  assert.throws(() => options(['--batches', '0']));
  assert.throws(() => options(['--sizes', '2000001']));
  assert.throws(() => options(['--patterns', 'unknown']));
  const rows = matrix(options(['--buffers', 'cohort,single', '--sizes', '32', '--batches', '500']));
  assert.deepEqual(new Set(rows.map(row => row.buffer)), new Set(['cohort', 'single']));
});
