import assert from 'node:assert/strict';
import test from 'node:test';
import {secp256k1, schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeRadixCorpus, prepareCorpus} from './radix-vectors.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {BASE_BYTES, CHECKPOINT_BYTES, checkpointProof, decodePointSlots, encodePointSlots, checkpointRejections, checkpointUpdateArgs} from './radix-checkpoints.mjs';
import {parameters, workspaceShape} from './radix-vectors.mjs';
const P = secp256k1.Point, power = 1n << 16n;

function relationsHold(proof) {
  const columns = decodePointSlots(proof.slice(0, BASE_BYTES), 16), saved = decodePointSlots(proof.slice(BASE_BYTES), 14);
  for (let j = 0; j < 15; j++) {
    const next = j === 14 ? columns[15] : saved[j];
    const expected = j === 0 ? P.ZERO : saved[j - 1];
    if (!next.multiplyUnsafe(power).add(columns[j]).equals(expected)) return false;
  }
  return true;
}

test('identity checkpoints use exact zero slots, fourteen LSB flags and no unused bits', () => {
  const base = encodePointSlots(Array(16).fill(P.ZERO)), proof = checkpointProof(base);
  assert.equal(base.length, BASE_BYTES); assert.equal(proof.length, CHECKPOINT_BYTES);
  assert.deepEqual(proof.slice(0, BASE_BYTES), Uint8Array.from(base));
  assert.deepEqual(proof.slice(BASE_BYTES, CHECKPOINT_BYTES - 2), new Uint8Array(896));
  assert.deepEqual(Array.from(proof.slice(-2)), [255, 63]); assert.equal(relationsHold(proof), true);
  const unused = proof.slice(BASE_BYTES); unused[unused.length - 1] |= 128;
  assert.throws(() => decodePointSlots(unused, 14), /Unused identity bits/);
  const nonzero = proof.slice(BASE_BYTES); nonzero[0] = 1;
  assert.throws(() => decodePointSlots(nonzero, 14), /zero-filled/);
});

test('H1 through H14 match closed-form Noble multiplication for a cancellation statement', () => {
  const columns = Array(16).fill(P.ZERO); columns[15] = P.BASE;
  columns[0] = P.BASE.multiplyUnsafe(1n << 240n).negate();
  const proof = checkpointProof(encodePointSlots(columns)), saved = decodePointSlots(proof.slice(BASE_BYTES), 14);
  for (let i = 0; i < 14; i++) assert.equal(saved[i].equals(P.BASE.multiplyUnsafe(1n << BigInt(16 * (14 - i)))), true);
  assert.equal(relationsHold(proof), true);
});

test('update windows2 through8 change execution arguments and scratch shape while preserving proof bytes', () => {
  const proof = checkpointProof(encodePointSlots(Array(16).fill(P.ZERO))), records = [];
  for (let window = 2; window <= 8; window++) {
    const args = checkpointUpdateArgs(records, proof, window), params = parameters(16, 128, window);
    assert.equal(args[0], records); assert.equal(args[1], proof);
    assert.deepEqual(args.slice(2), [16, 128, window]); assert.equal(args[1].length, CHECKPOINT_BYTES);
    const shape = workspaceShape(params, 0); assert.equal(shape.terms, 201); assert.equal(shape.buckets, 1 << (window - 1));
  }
  assert.deepEqual(checkpointUpdateArgs(records, proof).slice(2), [16, 128, 7]);
  for (const window of [1, 9]) assert.throws(() => checkpointUpdateArgs(records, proof, window));
});

test('all three full100 signer contracts retain the original independent columns and exact checkpoint recurrence', () => {
  for (const id of ['distinct', 'ten-shared', 'ten-groups']) {
    const population = prepareCorpus(makeRadixCorpus(id), undefined, id), oracle = createProofOracle(population.accepted);
    const base = oracle.expectedProof(16), proof = checkpointProof(base);
    oracle.assertProof(proof.slice(0, BASE_BYTES), 16);
    assert.equal(oracle.receipt().originalTerms, 201); assert.equal(proof.length, CHECKPOINT_BYTES);
    assert.equal(relationsHold(proof), true);
    const cases = checkpointRejections(population.accepted, proof, population.incoming);
    const wrong = cases.find(row => row.id === 'valid-wrong-checkpoint');
    assert.equal(decodePointSlots(wrong.proof.slice(BASE_BYTES), 14).length, 14, 'Curve-valid untrusted checkpoints');
    assert.equal(relationsHold(wrong.proof), false);
    for (const name of ['checkpoint-identity-flag', 'unused-identity-bit']) {
      assert.throws(() => decodePointSlots(cases.find(row => row.id === name).proof.slice(BASE_BYTES), 14));
    }
    const invalid = cases.find(row => row.id === 'invalid-wellformed-record').records[99];
    assert.equal(schnorr.verify(invalid.signature, invalid.message, invalid.public_x), false);
    assert.equal(cases.find(row => row.id === 'truncated-checkpoint').proof.length, CHECKPOINT_BYTES - 1);
  }
});
