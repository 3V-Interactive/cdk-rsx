import assert from 'node:assert/strict';
import test from 'node:test';
import {ALL_SIZES, CODECS, directionCode, matrix, options, synthetic} from './matrix.mjs';

test('screen is compact; full matrix retains explicit bounded or rejected actual workloads', () => {
  assert.equal(matrix(options([])).length, 12 * CODECS.length);
  const rows = matrix(options(['--suite', 'full']));
  assert.equal(rows.length, ALL_SIZES.length * 5 * 2 * 2 * CODECS.length);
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
  assert.throws(() => options(['--codecs', 'gzip']));
  assert.throws(() => options(['--codecs', 'lz4,lz4']));
  const rows = matrix(options(['--buffers', 'cohort,single', '--sizes', '32', '--batches', '500']));
  assert.deepEqual(new Set(rows.map(row => row.buffer)), new Set(['cohort', 'single']));
});
test('custom corpus can run alone across selected codecs, directions and batches', () => {
  const opt = options(['--sizes', 'none', '--codecs', 'lz4,gzip-1,gzip-6', '--batches', '1,32']);
  assert.equal(matrix(opt).length, 0);
  const rows = matrix(opt, [{name: 'real-wasm', length: 65536}]);
  assert.equal(rows.length, 12);
  assert.equal(new Set(rows.map(row => row.label)).size, rows.length);
  assert.ok(rows.every(row => row.admitted && row.buffer === 'cohort'));
  assert.deepEqual(rows.slice(0, 6).map(row => directionCode(row.codec, row.direction)), [0, 1, 2, 3, 4, 5]);
  assert.equal(matrix(options(['--codecs', 'lz4'])).length, 12);
});
