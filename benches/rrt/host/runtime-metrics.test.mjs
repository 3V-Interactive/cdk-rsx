import assert from 'node:assert/strict';
import {test} from 'node:test';
import {instructions} from './runtime-metrics.mjs';
import {summarizeProfile} from './profile.mjs';

test('missing Rust RTS or stock replica profile stays unavailable', () => {
  assert.equal(instructions([{}, {}]), null);
  assert.equal(instructions([{rts: {lifetimeInstructions: 7n}}, {}]), null);
  assert.equal(summarizeProfile(null, 2, 4), null);
});
test('source RTS counters retain exact integer aggregation', () => {
  assert.equal(instructions([{rts: {lifetimeInstructions: 7n}}, {rts: {lifetimeInstructions: 11n}}]), 18n);
});
