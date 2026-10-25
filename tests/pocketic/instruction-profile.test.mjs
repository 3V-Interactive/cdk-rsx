import test from 'node:test';
import assert from 'node:assert/strict';
import {instructionProfiles, profileDelta} from './instruction-profile.mjs';

test('ordinary artifacts issue no diagnostic calls', async () => {
  assert.equal(await instructionProfiles({}, [{actor: {}}]), null);
  assert.equal(profileDelta(null, null), null);
});

test('attribution subtracts interval counters without subtracting lifetime maxima', () => {
  const rows = n => [{canister: 'test', snapshot: {enabled: true,
    operations: [[{tag: 'Process', value: null}, Object.fromEntries(['entry', 'body', 'exit'].map(key => [key,
      {count: n, instructions: n * 100n, maximum: 80n}]))]],
    phases: [[{tag: 'Router', value: null}, {count: n, instructions: n * 60n, maximum: 50n}]],
  }}];
  const result = profileDelta(rows(2n), rows(5n));
  assert.deepEqual(result.rows[0].operations[0].body, {count: 3n, instructions: 300n, mean: 100});
  assert.deepEqual(result.rows[0].phases[0], {phase: 'Router', count: 3n, instructions: 180n, mean: 60});
  assert.match(result.scope, /overlap/);
  assert.throws(() => profileDelta(rows(5n), rows(2n)), /must not reset/);
});
