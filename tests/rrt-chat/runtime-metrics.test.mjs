import assert from 'node:assert/strict';
import {test} from 'node:test';
import {counters, subtract} from './metrics.mjs';

test('missing Rust RTS counters remain unavailable through deltas and JSON', () => {
  const before = counters([{admitted: 0n}]);
  const after = counters([{admitted: 4n}]);
  const change = JSON.parse(JSON.stringify(subtract(after, before)));
  assert.equal(change.admitted, 4);
  assert.equal(change.instructions, null);
  assert.equal(change.heapBytes, null);
});

test('Motoko RTS counters remain numeric only when every canister reports them', () => {
  const row = n => ({rts: {lifetimeInstructions: BigInt(n), heapBytes: 100n}});
  assert.equal(counters([row(20), row(30)]).instructions, 50);
  assert.equal(counters([row(20), {}]).instructions, null);
  assert.equal(counters([row(20), row(30)]).heapBytes, 200);
  assert.equal(subtract(counters([row(30)]), counters([row(20)])).instructions, 10);
  assert.equal(subtract(counters([row(20)]), counters([{}])).instructions, null);
});
