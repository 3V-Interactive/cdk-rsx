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

test('leanXMSS binds the first claim list and checks the full raw signature', async () => {
  const {matchInput} = await import('./compare.mjs');
  const bytes = await readFile(new URL('../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat', import.meta.url));
  const input = {n: 1, rawBytes: 1966, claimBytes: 89,
    rawSha256: '88921f23c0b9dded11588b718a3935c0fcdeabb5bbc791c7309c1b28423d0085',
    claims: 'da2128b5acc36c761aa13e85d61a9909a529e7c03ea19100109db41010a66fe4'};
  const wrongList = '3aa23878458b3658688bd77b20c56fd045cb8179501c0ee127dbc3359aa97fc8';
  matchInput(bytes, input, 'distinct', 'lean-xmss');
  assert.throws(() => matchInput(bytes, {...input, claims: wrongList}, 'distinct', 'lean-xmss'), /claim set/);
  assert.throws(() => matchInput(bytes, input, 'distinct', 'lean-sphincs'));
  const scheme = schemes.get('lean-xmss');
  const changed = challenge(scheme, Buffer.concat([bytes, bytes, bytes]), 'mixed');
  assert.deepEqual([...changed.verdicts], [1, 0, 1]);
  changed.bytes[2 * width(scheme) - 1] ^= 1;
  assert.deepEqual(changed.bytes, Buffer.concat([bytes, bytes, bytes]));
  assert.throws(() => challenge(scheme, bytes, 'early'), /early mutation/);
  bytes[1965] ^= 1;
  assert.throws(() => matchInput(bytes, input, 'distinct', 'lean-xmss'), /records differ/);
});

test('replay binds requests, completed work and independent verdicts across retries', async () => {
  const {matchRuns} = await import('./replay.mjs');
  const row = {name: 'lean-xmss', population: 'distinct', count: 2, backend: 'x2', pattern: 'mixed',
    bits: 64, sample: 0, claims: 2, keys: 2, corpusSha256: 'clean', recordsSha256: 'mixed',
    requestSha256: 'wire', requestBytes: 3941, replyBytes: 11, checked: 2, prepared: 0, verdicts: [1, 0],
    status: 'PASS', instructions: '40', body: '30', pageInstructions: '5', heapDirty: 1, heapAccessed: 2,
    stableDirty: 0, memoryComplete: true, hostMillis: 10,
    accounting: {physicalAttempts: 1, committedMessageInstructions: '40', committedAttemptRoundInstructions: '40',
      allAttemptRoundInstructions: '40', discardedAttemptRoundInstructions: '0',
      allAttemptMemoryDetailsAvailable: true, discardedAttempts: []}};
  const retried = {...row, replyBytes: 10, accounting: {...row.accounting, physicalAttempts: 2, allAttemptRoundInstructions: '60',
    discardedAttemptRoundInstructions: '20', discardedAttempts: [{}], allAttemptMemoryDetailsAvailable: false}};
  const [{before, after}] = matchRuns([row], [retried]);
  assert.equal(before.whole, after.whole);
  assert.equal(after.replyBytes, 10);
  assert.equal(after.discarded, 20);
  assert.equal(after.memoryComplete, false);
  for (const delta of [{checked: 1}, {keys: 1}, {verdicts: [0, 1]}, {requestSha256: 'changed'},
    {sample: 2}, {stableDirty: 1}, {memoryComplete: false}]) {
    assert.throws(() => matchRuns([row], [{...row, ...delta}]));
  }
  assert.throws(() => matchRuns([row, row], [row, row]), /duplicate/);
});
