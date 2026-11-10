import assert from 'node:assert/strict';
import test from 'node:test';
import {DEFAULTS, matrix, options, profileRows, validateReply} from './matrix.mjs';

test('default matrix covers every actual size, logical batch, pattern and context', () => {
  const opt = options([]), rows = matrix([{id: 'hash/a'}, {id: 'verify/b'}], opt);
  assert.equal(rows.length, 2 * DEFAULTS.sizes.length * 3 * 2 * 2);
  assert.ok(rows.every(row => row.batch === 100));
  const sweep = matrix([{id: 'hash/a'}], options(['--batches=1,8,32,128,500']));
  for (const batch of [1, 8, 32, 128, 500]) assert.ok(sweep.some(row => row.batch === batch));
  for (const size of [32, 128, 512, 2048, 63, 64, 65, 127, 129]) assert.ok(rows.some(row => row.message_len === size));
  assert.equal(profileRows(rows, opt).length, 2);
  assert.ok(profileRows(rows, opt).every(row => row.batch <= 100 && row.message_len <= 2048));
});
test('filters remain exact and malformed requests fail before starting a server', () => {
  const opt = options(['--cases=b', '--sizes', '32,2048', '--batches=1,500', '--patterns=valid',
    '--inputs=repeated', '--contexts=fresh-message', '--profiles=0']);
  const rows = matrix([{id: 'a'}, {id: 'b'}], opt);
  assert.equal(rows.length, 4); assert.ok(rows.every(row => row.case_id === 'b'));
  assert.deepEqual(profileRows(rows, opt), []);
  assert.throws(() => options(['--samples=0']));
  assert.throws(() => options(['--batches=501']));
  assert.throws(() => options(['--sizes=32,32']));
  assert.throws(() => options(['--contexts=cold']));
  assert.throws(() => options(['--seed=18446744073709551616']));
  assert.throws(() => matrix([{id: 'a'}], options(['--cases=unknown'])));
  assert.throws(() => matrix([{id: 'a'}], options(['--sizes=1048576', '--batches=500'])));
});
test('grouped operations are divided once and transcript corruption is detected', () => {
  const first = 0x6a09e667f3bcc909n;
  const rotated = ((first << 7n) | (first >> 57n)) & ((1n << 64n) - 1n);
  const reply = {ok: true, error: '', fixture_id: 1n, batch: 8, group_len: 8, iterations: 1,
    first_iteration: 0n, checksums: [9n], checksum: rotated ^ 9n, prelude_instructions: 100n,
    body_instructions: 200n, check_instructions: 50n, warmup_instructions: 0n,
    entry_counter: 1000n, end_counter: 1350n};
  const row = {batch: 8}, setup = {fixture_id: 1n, group_len: 8};
  validateReply(reply, row, setup);
  assert.throws(() => validateReply({...reply, iterations: 8}, row, setup));
  assert.throws(() => validateReply({...reply, checksums: [8n]}, row, setup));
  assert.throws(() => validateReply({...reply, end_counter: 1349n}, row, setup));
});
