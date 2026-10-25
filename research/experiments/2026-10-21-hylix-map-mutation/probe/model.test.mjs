import assert from 'node:assert/strict';
import test from 'node:test';
import {LedgerModel} from './model.mjs';

test('mutation oracle matches an independent Map across duplicates, holes and both ends', () => {
  const model = new LedgerModel(97);
  const expected = new Map(Array.from({length: 97}, (_, key) => [BigInt(key), BigInt(key * 3)]));
  const remove = keys => {
    const removed = keys.map(key => {
      if (!expected.has(key)) return null;
      const pair = {some: [key, expected.get(key)]}; expected.delete(key); return pair;
    });
    return {removed, lengths: [BigInt(expected.size), 97n, 97n]};
  };
  const ordered = () => [...expected].sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0);
  for (let key = 97; key < 129; key++) {
    assert.equal(model.insert(key), true); expected.set(BigInt(key), BigInt(key * 3));
  }
  for (let step = 0; step < 20; step++) {
    const keys = [BigInt(step * 7 % 97), BigInt(step * 11 % 97), 500n, BigInt(step * 7 % 97)];
    assert.deepEqual(model.remove(keys), remove(keys));
    if (step % 2) {
      const maxima = ordered().slice(-3).reverse().map(([key]) => key);
      assert.deepEqual(model.maximumKeys(3), maxima);
      assert.deepEqual(model.remove(maxima), remove(maxima));
    } else {
      const minima = ordered().slice(0, 3).map(([key]) => key);
      const reply = remove(minima);
      while (reply.removed.length < 3) reply.removed.push(null);
      assert.deepEqual(model.popFirst(3), reply);
    }
    assert.deepEqual(model.entries(0, 0, 1000), ordered());
    assert.deepEqual(model.lengths(), [BigInt(expected.size), 97n, 97n]);
  }
  const keys = ordered().map(([key]) => key), reply = remove(keys);
  assert.deepEqual(model.remove(keys), reply);
  assert.deepEqual(model.popFirst(2), {removed: [null, null], lengths: [0n, 97n, 97n]});
  assert.deepEqual(model.maximumKeys(32), []);
});

test('original lookup, transfer and scan cases retain exact values and conserved balances', () => {
  const model = new LedgerModel(4096);
  const before = model.scan(0, 4096);
  assert.equal(model.lookup(17, 7919, 128, true),
    Array.from({length: 128}, (_, i) => BigInt((17 + i * 7919) % 4096 * 3 + i % 3)).reduce((a, b) => a + b));
  model.transfer(17, 7919, 512);
  assert.equal(model.scan(0, 4096), before);
  for (const plane of [1, 2]) assert.deepEqual(model.entries(plane, 17, 32),
    Array.from({length: 32}, (_, i) => [BigInt(17 + i), BigInt((17 + i) * 3 + plane)]));
});
