import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {tripwireContract, encodeTripwire, decodeTripwire} from './tripwire-codec.mjs';

function contract(fixed_len, fields) {
  const descriptor = JSON.stringify({format: 'tripwire-compact-1', name: 'Fixture', fixed_len, fields});
  const schema = createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(descriptor).digest().subarray(0, 16);
  return tripwireContract({descriptor, schema});
}

test('one variable field is exactly its payload, including empty bytes', () => {
  const layout = contract(0, [{name: 'body', kind: 'bytes', boundary_offset: null, bound: 4}]);
  for (const body of [new Uint8Array(), new Uint8Array([0, 127, 255])]) {
    assert.deepEqual(encodeTripwire(layout, {body}), body);
    assert.deepEqual(decodeTripwire(layout, body), {body});
  }
  assert.throws(() => encodeTripwire(layout, {body: new Uint8Array(5)}));
  assert.throws(() => decodeTripwire(layout, new Uint8Array(5)));
});

test('mixed fields use cumulative payload ends and an implicit final end', () => {
  const layout = contract(11, [
    {name: 'id', kind: 'u8', offset: 0, bound: 0},
    {name: 'first', kind: 'bytes', boundary_offset: 1, bound: 3},
    {name: 'accepted', kind: 'bool', offset: 5, bound: 0},
    {name: 'text', kind: 'text', boundary_offset: 6, bound: 4},
    {name: 'last', kind: 'bytes', boundary_offset: null, bound: 3},
    {name: 'tag', kind: 'u8', offset: 10, bound: 0},
  ]);
  const value = {id: 7, first: new Uint8Array([8, 9]), accepted: true, text: 'é', last: new Uint8Array([10]), tag: 42};
  const expected = new Uint8Array([7, 2, 0, 0, 0, 1, 4, 0, 0, 0, 42, 8, 9, 0xc3, 0xa9, 10]);
  assert.deepEqual(encodeTripwire(layout, value), expected);
  const padded = new Uint8Array(expected.length + 4); padded.set(expected, 2);
  assert.deepEqual(decodeTripwire(layout, padded.subarray(2, -2)), value);
  for (const [at, end] of [[1, 6], [6, 1], [6, 0xffff_ffff]]) {
    const invalid = expected.slice(); new DataView(invalid.buffer).setUint32(at, end, true);
    assert.throws(() => decodeTripwire(layout, invalid));
  }
  assert.throws(() => decodeTripwire(layout, expected.subarray(0, 10)));
  const invalidBool = expected.slice(); invalidBool[5] = 2;
  assert.throws(() => decodeTripwire(layout, invalidBool));
});

test('fixed-only and zero-sized messages reject trailing bytes', () => {
  const layout = contract(8, [{name: 'id', kind: 'u64', offset: 0, bound: 0}]);
  const expected = new Uint8Array([8, 7, 6, 5, 4, 3, 2, 1]);
  assert.deepEqual(encodeTripwire(layout, {id: 0x0102_0304_0506_0708n}), expected);
  assert.deepEqual(decodeTripwire(layout, expected), {id: 0x0102_0304_0506_0708n});
  assert.throws(() => decodeTripwire(layout, new Uint8Array(9)));
  assert.throws(() => decodeTripwire(layout, new Uint8Array(7)));
  assert.deepEqual(encodeTripwire(contract(0, []), {}), new Uint8Array());
  assert.throws(() => decodeTripwire(contract(0, []), new Uint8Array(1)));
});

test('native metadata rejects invalid fixed-area placements', () => {
  assert.throws(() => contract(4, [{name: 'body', kind: 'bytes', boundary_offset: 0, bound: 4}]));
  assert.throws(() => contract(1, [{name: 'tag', kind: 'u8', offset: 1, bound: 0}]));
  assert.throws(() => contract(0, [{name: 'body', kind: 'bytes', boundary_offset: null, bound: -1}]));
});

test('all fixed integer widths preserve signed values and numeric limits', () => {
  const layout = contract(31, [
    {name: 'small', kind: 'u16', offset: 0, bound: 0},
    {name: 'signed', kind: 'i64', offset: 2, bound: 0},
    {name: 'wide', kind: 'u128', offset: 10, bound: 0},
    {name: 'narrow', kind: 'i8', offset: 26, bound: 0},
    {name: 'word', kind: 'i32', offset: 27, bound: 0},
  ]);
  const value = {small: 65535, signed: -42n, wide: (1n << 128n) - 1n, narrow: -128, word: -2147483648};
  const expected = new Uint8Array([255,255,214,255,255,255,255,255,255,255,...new Array(16).fill(255),128,0,0,0,128]);
  assert.deepEqual(encodeTripwire(layout, value), expected);
  assert.deepEqual(decodeTripwire(layout, expected), value);
  assert.throws(() => encodeTripwire(layout, {...value, small: 65536}));
  assert.throws(() => encodeTripwire(layout, {...value, signed: -(1n << 63n) - 1n}));
  assert.throws(() => encodeTripwire(layout, {...value, wide: 1n << 128n}));
  assert.throws(() => encodeTripwire(layout, {...value, word: 2147483648}));
});
