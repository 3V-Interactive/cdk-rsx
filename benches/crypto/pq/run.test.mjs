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

test('proof join requires the raw signatures and the independent claim commitment', async () => {
  const {matchInput} = await import('./compare.mjs');
  const bytes = await readFile(new URL('../cases/src/lean_sphincs/distinct.bin', import.meta.url));
  const first = bytes.subarray(0, 5718);
  const input = {n: 1, rawBytes: 5718, claimBytes: 89,
    rawSha256: 'f338b9e7644f071b77a1814109ae223a46fc783b0770675128e24a59f923ca24',
    claims: 'fae229514be07f4fe1a4c163e0d204bf0872ba69acc573e288a7828055430ab4'};
  matchInput(first, input, 'distinct');
  assert.throws(() => matchInput(first, {...input, claims: 'wrong'}, 'distinct'), /claim set/);
  first[5717] ^= 1;
  assert.throws(() => matchInput(first, input, 'distinct'), /records differ/);
});
