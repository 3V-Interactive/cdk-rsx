import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {secp256k1} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeCorpus, records} from './schnorr-wire-vectors.mjs';
import {ORDER, DIGIT_BITS, transcriptHash, bip340Challenge, chacha20Bytes, sampleNonzero, batchWeights,
  proofColumns, encodeColumns, reconstructColumns, createProofOracle} from './radix-proof-oracle.mjs';

const hex = bytes => Buffer.from(bytes).toString('hex');
const scalarBytes = value => Buffer.from(value.toString(16).padStart(64, '0'), 'hex');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const official = (await readFile(new URL('../../cdk-rsx/ver1/crates/crypto/batch/tests/vectors/bip340.csv', import.meta.url), 'utf8'))
  .trim().split('\n').slice(1, 4).map(line => {
    const row = line.split(','); return {public_x: Buffer.from(row[2], 'hex'),
      message: Buffer.from(row[4], 'hex'), signature: Buffer.from(row[5], 'hex')};
  });

test('OpenSSL ChaCha stream matches RFC8439 block vector and the zero-nonce vector', () => {
  const zero = chacha20Bytes(Buffer.alloc(32), 64);
  assert.equal(hex(zero), '76b8e0ada0f13d90405d6ae55386bd28bdd219b8a08ded1aa836efcc8b770dc7da41597c5157488d7724e03fb8d84a376a43b8f41518a11cc387b669b2ee6586');
  const key = Uint8Array.from({length: 32}, (_, i) => i);
  // RFC8439 section2.3.2 state: counter1, nonce000000090000004a00000000.
  const iv = Buffer.from('01000000000000090000004a00000000', 'hex');
  assert.equal(hex(chacha20Bytes(key, 64, iv)),
    '10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e');
});

test('fixed official statement has independently framed SHA256 and exact full-width ChaCha weights', () => {
  // Transcript/challenge constants also derived with Python hashlib and
  // struct.pack over the retained BIP340 CSV, without importing this module.
  const transcript = transcriptHash(official);
  assert.equal(hex(transcript), '03a9098572f96482c7f415e908afbcb1123f88d25583c45e23bf64ec4e7f8547');
  assert.equal(bip340Challenge(official[0].public_x, official[0].signature.subarray(0, 32), official[0].message)
    .toString(16), '6bb6b93a91f2ecc0cd924f4f9baabb5e6eb21745bb00f2cebdaac908bb5d86ce');
  const sampled = batchWeights(transcript, 3);
  assert.deepEqual(sampled.weights.map(value => value.toString(16)), ['1',
    '48903e7a7a8f3a9f0b4cb7d09b7cea63e764756738d0c5d2699b9f4048c57728',
    'f5b0f81a78d8fafe50c8c405a6201e3b1e4286e7ddcad7e9181809f1b8df341']);
  assert.equal(sampled.draws, 2);
  assert.notDeepEqual(transcriptHash([official[1], official[0], official[2]]), transcript);
  assert.notDeepEqual(transcriptHash(official.slice(0, 2)), transcript);
});

test('coefficient sampler rejects zero, n and excess width without reducing them', () => {
  const candidates = [0n, ORDER, ORDER + 1n, 7n].map(scalarBytes);
  let draws = 0;
  assert.equal(sampleNonzero(() => candidates[draws++]), 7n); assert.equal(draws, 4);
  draws = 0;
  assert.throws(() => sampleNonzero(() => { draws++; return Buffer.alloc(32); }), /exhausted/);
  assert.equal(draws, 16);
});

test('radix columns use unsigned low-first digits, exact XY and canonical identity slots', () => {
  const G = secp256k1.Point.BASE;
  const generatorBytes = Buffer.from(
    '79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798' +
    '483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8', 'hex');
  for (const b of DIGIT_BITS) {
    const count = Math.ceil(256 / b);
    for (const j of [0, 1, count - 1]) {
      const columns = proofColumns([{point: G, scalar: 1n << BigInt(j * b)}], b);
      const proof = encodeColumns(columns);
      assert.deepEqual(proof.subarray(j * 64, (j + 1) * 64), generatorBytes);
      for (let k = 0; k < count; k++) {
        assert.equal((proof[64 * count + (k >> 3)] >> (k & 7)) & 1, k === j ? 0 : 1);
        if (k !== j) assert.deepEqual(proof.subarray(k * 64, (k + 1) * 64), Buffer.alloc(64));
      }
    }
    const identity = encodeColumns(proofColumns([{point: G, scalar: 1n}, {point: G.negate(), scalar: 1n}], b));
    assert.deepEqual(identity.subarray(0, 64 * count), Buffer.alloc(64 * count));
    const flags = Buffer.alloc(Math.ceil(count / 8), 255);
    if (count % 8) flags[flags.length - 1] = (1 << (count % 8)) - 1;
    assert.deepEqual(identity.subarray(64 * count), flags);
  }
  for (const b of [7, 33, 16.5, NaN]) assert.throws(() => proofColumns([{point: G, scalar: 1n}], b));
});

test('non-byte-aligned radix extraction preserves every bit and the partial top column', () => {
  const G = secp256k1.Point.BASE, scalar = ORDER - 1n;
  for (const b of DIGIT_BITS) {
    const columns = proofColumns([{point: G, scalar}], b), count = Math.ceil(256 / b);
    const mask = (1n << BigInt(b)) - 1n, topBits = 256 - b * (count - 1);
    assert.equal(columns.length, count);
    for (let j = 0; j < count; j++) {
      const digit = scalar >> BigInt(j * b) & mask;
      assert.equal(columns[j].equals(digit ? G.multiplyUnsafe(digit) : secp256k1.Point.ZERO), true);
    }
    assert.ok(scalar >> BigInt(b * (count - 1)) < 1n << BigInt(topBits));
    assert.equal(reconstructColumns(columns, b).equals(G.negate()), true);
    const proof = encodeColumns(columns);
    assert.equal(proof.length, 64 * count + Math.ceil(count / 8));
    if (count % 8) assert.equal(proof.at(-1) >> (count % 8), 0);
  }
});

test('official fixed proofs retain established hashes and reconstruct at every allowed width', () => {
  const oracle = createProofOracle(official);
  const expected = {8: '4919af337f4b61d5c80315e55f6b0f782668200d64b235ff2e0ea4067a42d530',
    16: '6945a81641dbcffb94e4758df08bd0171fc814118b3423f5cdb1e6ef96a40222',
    32: 'a72a312bb92dba1deed951778a6415c37b8599cd152d3422743ae4e9cbffd265'};
  for (const b of DIGIT_BITS) {
    const proof = oracle.expectedProof(b), hash = sha(proof);
    if (Object.hasOwn(expected, b)) assert.equal(hash, expected[b]);
    oracle.assertProof(proof, b);
    proof[0] ^= 1; assert.throws(() => oracle.assertProof(proof, b));
    assert.equal(sha(oracle.expectedProof(b)), hash, 'Caller cannot mutate the host cache');
  }
});

test('actual100 distinct accepted records are independently recomputed and statement-order bound', () => {
  const corpus = makeCorpus(100), accepted = records(corpus.populations[0], 100, 'public-and-nonce-y');
  const oracle = createProofOracle(accepted);
  for (const b of [8, 16, 32]) {
    const proof = oracle.expectedProof(b);
    assert.equal(proof.length, 64 * (256 / b) + Math.ceil(256 / b / 8));
    oracle.assertProof(proof, b);
  }
  assert.equal(oracle.receipt().originalTerms, 201);
  assert.equal(Object.keys(oracle.receipt().expected).length, 3);
  const reordered = structuredClone(accepted); [reordered[0], reordered[1]] = [reordered[1], reordered[0]];
  const other = createProofOracle(reordered);
  assert.notDeepEqual(oracle.expectedProof(16), other.expectedProof(16));
  const changed = structuredClone(accepted); changed[99].message[0] ^= 1;
  assert.throws(() => createProofOracle(changed), /Independent BIP340 signature99/);
});
