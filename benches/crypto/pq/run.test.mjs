import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {generate, schemes, validateCorpus, width} from './corpus.mjs';
import {challenge} from './run.mjs';

test('independent signatures, distribution checks and negative controls', () => {
  const scheme = schemes.get('ml-dsa-44');
  for (const [population, keys] of [['one-key', 1], ['mixed', 2], ['distinct', 4]]) {
    const {bytes} = generate('ml-dsa-44', 4, population);
    assert.deepEqual(validateCorpus(scheme, bytes, population), {keys, claims: 4});
    assert.throws(() => validateCorpus(scheme, bytes.subarray(1), population));
    assert.throws(() => validateCorpus(scheme, bytes, 'identical'));
    for (const pattern of ['mixed', 'invalid', 'early']) {
      const changed = challenge(scheme, bytes, pattern);
      assert.deepEqual([...changed.verdicts], pattern === 'mixed' ? [1, 0, 1, 0] : [0, 0, 0, 0]);
      assert.throws(() => validateCorpus(scheme, changed.bytes, population), /OpenSSL rejected/);
    }
    assert.deepEqual(challenge(scheme, bytes, 'valid').bytes, bytes);
  }
});

test('leanSPHINCS fixtures preserve distinct claims and change exactly the selected bytes', async () => {
  const bytes = await readFile(new URL('../cases/src/lean_sphincs/distinct.bin', import.meta.url));
  const scheme = schemes.get('lean-sphincs');
  assert.deepEqual(validateCorpus(scheme, bytes, 'distinct'), {keys: 100, claims: 100});
  for (const [pattern, offset] of [['early', 72 + 18 + 16 * 198 + 3], ['invalid', width(scheme) - 1]]) {
    const changed = challenge(scheme, bytes, pattern);
    for (let i = 0; i < 100; i++) changed.bytes[i * width(scheme) + offset] ^= 1;
    assert.deepEqual(changed.bytes, bytes);
  }
  assert.throws(() => challenge(schemes.get('slh-dsa-shake-128s'), Buffer.alloc(7924), 'early'));
});
