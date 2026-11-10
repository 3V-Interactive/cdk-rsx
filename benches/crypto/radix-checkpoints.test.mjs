import assert from 'node:assert/strict';
import test from 'node:test';
import {secp256k1, schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeRadixCorpus, prepareCorpus, parameters, workspaceShape, DIGIT_BITS} from './radix-vectors.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {checkpointLayout, checkpointParameters, checkpointProof, decodePointSlots, encodePointSlots,
  checkpointRejections, checkpointUpdateArgs} from './radix-checkpoints.mjs';
const P = secp256k1.Point;

function relationsHold(proof, digitBits) {
  const {baseProofBytes, columns: count, checkpointCount} = checkpointLayout(digitBits);
  const columns = decodePointSlots(proof.slice(0, baseProofBytes), count);
  const saved = decodePointSlots(proof.slice(baseProofBytes), checkpointCount), power = 1n << BigInt(digitBits);
  for (let j = 0; j < count - 1; j++) {
    const next = j === count - 2 ? columns.at(-1) : saved[j];
    const expected = j === 0 ? P.ZERO : saved[j - 1];
    if (!next.multiplyUnsafe(power).add(columns[j]).equals(expected)) return false;
  }
  return true;
}

test('checkpoint parameters retain defaults and derive exact variable-size layouts', () => {
  assert.deepEqual(checkpointParameters(), {queryParams: parameters(16, 128, 6),
    updateParams: parameters(16, 128, 7), proofLayout: checkpointLayout(16)});
  for (const [bits, columns, baseProofBytes, checkpointSuffixBytes, checkpointProofBytes] of [
    [8, 32, 2052, 1924, 3976], [16, 16, 1026, 898, 1924], [19, 14, 898, 770, 1668],
    [20, 13, 834, 706, 1540], [24, 11, 706, 578, 1284], [32, 8, 513, 385, 898]]) {
    assert.deepEqual(checkpointLayout(bits), {columns, checkpointCount: columns - 2,
      baseProofBytes, checkpointSuffixBytes, checkpointProofBytes});
  }
  for (const b of DIGIT_BITS) for (const t of [128, 160]) {
    const selected = checkpointParameters(b, t, 5, 8);
    assert.equal(selected.queryParams.digitBits, b); assert.equal(selected.updateParams.challengeBits, t);
    assert.equal(selected.queryParams.windowBits, 5); assert.equal(selected.updateParams.windowBits, 8);
    assert.equal(selected.proofLayout.baseProofBytes, selected.queryParams.proofBytes);
    assert.equal(selected.proofLayout.checkpointCount, Math.ceil(256 / b) - 2);
  }
  for (const args of [[7], [33], [16.5], [16, 129], [16, 128, 1], [16, 128, 6, 9]])
    assert.throws(() => checkpointParameters(...args));
});

test('identity checkpoints have canonical zero slots and bounded LSB bitmaps at every width', () => {
  const records = Array.from({length: 105}, () => ({message: Uint8Array.of(0)}));
  for (const b of DIGIT_BITS) {
    const layout = checkpointLayout(b), base = encodePointSlots(Array(layout.columns).fill(P.ZERO));
    const proof = checkpointProof(base, b), flags = Buffer.alloc(Math.ceil(layout.checkpointCount / 8), 255);
    if (layout.checkpointCount % 8) flags[flags.length - 1] = (1 << (layout.checkpointCount % 8)) - 1;
    assert.equal(base.length, layout.baseProofBytes); assert.equal(proof.length, layout.checkpointProofBytes);
    assert.deepEqual(proof.slice(0, base.length), Uint8Array.from(base));
    assert.deepEqual(proof.slice(base.length, base.length + 64 * layout.checkpointCount), new Uint8Array(64 * layout.checkpointCount));
    assert.deepEqual(Buffer.from(proof.slice(base.length + 64 * layout.checkpointCount)), flags);
    assert.equal(relationsHold(proof, b), true);
    const nonzero = proof.slice(base.length); nonzero[0] = 1;
    assert.throws(() => decodePointSlots(nonzero, layout.checkpointCount), /zero-filled/);
    const cases = checkpointRejections(records.slice(0, 100), proof, records, b);
    assert.throws(() => relationsHold(cases.find(row => row.id === 'unused-identity-bit').proof, b), /Unused identity bits/);
  }
});

test('every checkpoint matches closed-form Noble multiplication including partial top columns', () => {
  for (const b of DIGIT_BITS) {
    const layout = checkpointLayout(b), columns = Array(layout.columns).fill(P.ZERO);
    columns[layout.columns - 1] = P.BASE;
    columns[0] = P.BASE.multiplyUnsafe(1n << BigInt(b * (layout.columns - 1))).negate();
    const proof = checkpointProof(encodePointSlots(columns), b);
    const saved = decodePointSlots(proof.slice(layout.baseProofBytes), layout.checkpointCount);
    for (let i = 0; i < saved.length; i++)
      assert.equal(saved[i].equals(P.BASE.multiplyUnsafe(1n << BigInt(b * (layout.columns - 2 - i)))), true);
    assert.equal(relationsHold(proof, b), true);
  }
});

test('challenge and execution windows stay explicit and leave honest witness bytes unchanged', () => {
  const records = [], layout = checkpointLayout(20);
  const proof = checkpointProof(encodePointSlots(Array(layout.columns).fill(P.ZERO)), 20);
  for (const challengeBits of [128, 160]) for (let window = 2; window <= 8; window++) {
    const params = parameters(20, challengeBits, window), args = checkpointUpdateArgs(records, proof, params);
    assert.equal(args[0], records); assert.equal(args[1], proof);
    assert.deepEqual(args.slice(2), [20, challengeBits, window]); assert.equal(args[1].length, 1540);
    const shape = workspaceShape(params, 0);
    assert.equal(shape.terms, 201); assert.equal(shape.checks, 214); assert.equal(shape.buckets, 1 << (window - 1));
  }
  assert.deepEqual(checkpointUpdateArgs(records, proof).slice(2), [16, 128, 7]);
  assert.throws(() => checkpointUpdateArgs(records, proof, {...parameters(20, 128, 7), columns: 16}));
});

test('full100 signer contracts retain original201 terms and independent variable-width checkpoints', () => {
  for (const id of ['distinct', 'ten-shared', 'ten-groups']) {
    const population = prepareCorpus(makeRadixCorpus(id), undefined, id), oracle = createProofOracle(population.accepted);
    for (const b of [16, 19, 20, 24]) {
      const layout = checkpointLayout(b), base = oracle.expectedProof(b), proof = checkpointProof(base, b);
      oracle.assertProof(proof.slice(0, layout.baseProofBytes), b);
      assert.equal(oracle.receipt().originalTerms, 201); assert.equal(proof.length, layout.checkpointProofBytes);
      assert.equal(relationsHold(proof, b), true);
      const cases = checkpointRejections(population.accepted, proof, population.incoming, b);
      const wrong = cases.find(row => row.id === 'valid-wrong-checkpoint');
      assert.equal(decodePointSlots(wrong.proof.slice(layout.baseProofBytes), layout.checkpointCount).length,
        layout.checkpointCount, 'Curve-valid untrusted checkpoints');
      assert.equal(relationsHold(wrong.proof, b), false);
      for (const name of ['checkpoint-identity-flag', 'unused-identity-bit'])
        assert.throws(() => relationsHold(cases.find(row => row.id === name).proof, b));
      const invalid = cases.find(row => row.id === 'invalid-wellformed-record').records[99];
      assert.equal(schnorr.verify(invalid.signature, invalid.message, invalid.public_x), false);
      assert.equal(cases.find(row => row.id === 'truncated-checkpoint').proof.length, layout.checkpointProofBytes - 1);
    }
  }
});
