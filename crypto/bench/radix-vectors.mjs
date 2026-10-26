import assert from 'node:assert/strict';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeCorpus, records, validateCorpus} from './schnorr-wire-vectors.mjs';

export const QUERY_RECORDS = 105;
export const ACCEPTED_RECORDS = 100;
export const REJECTED_INDICES = Object.freeze([100, 101, 102, 103, 104]);
export const DIGIT_BITS = Object.freeze([8, 16, 32]);
export const CHALLENGE_BITS = Object.freeze([128, 160]);
export const WINDOWS = Object.freeze([5, 6, 7]);
export const PROVER_MODES = Object.freeze({columns: 0, 'four-columns': 1, streamed: 2});
const SCALAR_ENCODING_BYTES = 33;

export function parameters(digitBits, challengeBits, windowBits) {
  assert.ok(DIGIT_BITS.includes(digitBits) && CHALLENGE_BITS.includes(challengeBits) && WINDOWS.includes(windowBits));
  const columns = Math.ceil(256 / digitBits);
  return {digitBits, challengeBits, windowBits, columns,
    proofBytes: 64 * columns + Math.ceil(columns / 8),
    coefficientBits: challengeBits + digitBits + Math.ceil(Math.log2(columns))};
}

export function matrix() {
  return DIGIT_BITS.flatMap(b => CHALLENGE_BITS.flatMap(t => WINDOWS.map(w => parameters(b, t, w))));
}

/** Preserve a supplied R13 corpus's exact first100 bytes, extending to105. */
export function prepareCorpus(source = makeCorpus(QUERY_RECORDS), seed = 'schnorr-wire-2026-10-25') {
  validateCorpus(source, ACCEPTED_RECORDS, ['many-keys-distinct']);
  const population = source.populations.find(p => p.id === 'many-keys-distinct');
  const extras = population.records.length >= QUERY_RECORDS ? population.records.slice(100, 105) :
    makeCorpus(QUERY_RECORDS, source.seed ?? seed).populations[0].records.slice(100, 105);
  const corpus = {...source, populations: [{id: 'many-keys-distinct',
    records: structuredClone([...population.records.slice(0, 100), ...extras])}]};
  validateCorpus(corpus, QUERY_RECORDS, ['many-keys-distinct']);
  const valid = records(corpus.populations[0], QUERY_RECORDS, 'public-and-nonce-y');
  const incoming = structuredClone(valid);
  for (const index of REJECTED_INDICES) incoming[index].message[0] ^= 1;
  for (const [index, row] of incoming.entries()) {
    assert.equal(schnorr.verify(row.signature, row.message, row.public_x), index < ACCEPTED_RECORDS,
      `Independent oracle for actual query record${index}`);
    assert.ok(row.public_y.some.length === 32 && row.nonce_y.some.length === 32 && row.signature.length === 64);
  }
  return {corpus, incoming, accepted: valid.slice(0, ACCEPTED_RECORDS)};
}

export const recordIdentity = row => Object.fromEntries(['public_x', 'message', 'signature', 'public_y', 'nonce_y']
  .map(key => [key, Buffer.from(Object.hasOwn(row[key], 'some') ? row[key].some : row[key]).toString('hex')]));

function assertRecordBytes(actual, expected) {
  assert.equal(actual.length, expected.length);
  for (let i = 0; i < expected.length; i++) {
    assert.deepEqual(recordIdentity(actual[i]), recordIdentity(expected[i]), `Full accepted record${i}`);
  }
}

export function workspaceShape(params, proverMode, records = ACCEPTED_RECORDS) {
  assert.ok([0, 1, 2].includes(proverMode));
  assert.ok(Number.isInteger(records) && records >= 1 && records <= ACCEPTED_RECORDS);
  const terms = 2 * records + 1, checks = terms + params.columns;
  const streamedWindows = Math.ceil((params.digitBits + 2) / params.windowBits);
  const streamedEncodings = Math.ceil(4 * terms * streamedWindows / SCALAR_ENCODING_BYTES);
  return {terms, checks,
    encodings: proverMode === 1 ? Math.max(checks, 4 * terms) :
      proverMode === 2 ? Math.max(checks, streamedEncodings) : checks,
    affines: proverMode === 1 ? Math.max(checks, 4 * terms) : checks,
    buckets: (1 << (params.windowBits - 1)) * (proverMode ? 4 : 1)};
}

function validateShape(reply, params, proverMode = 0) {
  assert.equal(reply.digit_bits, params.digitBits);
  assert.equal(reply.challenge_bits, params.challengeBits);
  assert.equal(reply.window_bits, params.windowBits);
  assert.equal(reply.columns, params.columns);
  assert.equal(reply.coefficient_bits, params.coefficientBits);
  assert.equal(reply.prior_call_preparation, false);
  const expected = workspaceShape(params, proverMode);
  for (const [field, count] of Object.entries(expected)) assert.equal(reply[`workspace_${field}`], count);
  assert.ok(BigInt(reply.workspace_bytes) > 0n);
}

export function validateQuery(reply, expected, params, {filterOnly = false, proverMode = 0} = {}) {
  assert.equal(reply.ok, true, reply.error);
  assert.equal(reply.filter_only, filterOnly);
  assert.equal(reply.prover_mode, proverMode);
  assert.equal(reply.digit_bits, params.digitBits);
  assert.equal(reply.challenge_bits, params.challengeBits);
  assert.equal(reply.window_bits, params.windowBits);
  assert.equal(reply.columns, params.columns);
  assert.equal(reply.coefficient_bits, params.coefficientBits);
  assert.equal(reply.logical_operations, QUERY_RECORDS);
  assert.equal(reply.individual_checks, QUERY_RECORDS);
  assert.equal(reply.aggregate_attempts, 0);
  assert.equal(reply.prior_call_preparation, false);
  assert.deepEqual(reply.rejected_indices, [...REJECTED_INDICES]);
  assert.deepEqual(Array.from(reply.item_errors), Array(QUERY_RECORDS).fill(0), 'Five false equations are well-formed inputs');
  assertRecordBytes(reply.accepted, expected);
  assert.ok(BigInt(reply.filter_workspace_bytes) > 0n);
  assert.equal(reply.proof_generated, !filterOnly);
  assert.equal(reply.proof_bytes, filterOnly ? 0 : params.proofBytes);
  assert.equal(reply.proof.length, filterOnly ? 0 : params.proofBytes);
  if (filterOnly) {
    for (const key of ['workspace_terms', 'workspace_checks', 'workspace_encodings', 'workspace_affines', 'workspace_buckets',
      'workspace_bytes', 'proof_instructions']) assert.equal(BigInt(reply[key]), 0n);
  } else {
    validateShape(reply, params, proverMode);
  }
  assert.ok(BigInt(reply.body_instructions) >= BigInt(reply.filter_instructions) + BigInt(reply.proof_instructions),
    'Phase counters are subsets of the body, never deducted from the whole call');
}

export function validateUpdate(reply, params, {valid = true, count = ACCEPTED_RECORDS} = {}) {
  assert.equal(reply.verified, valid, reply.error);
  assert.equal(reply.logical_operations, count);
  assert.equal(reply.individual_checks, 0);
  assert.equal(reply.prior_call_preparation, false);
  if (valid) {
    assert.equal(reply.ok, true, reply.error);
    assert.equal(reply.proof_bytes, params.proofBytes);
    assert.equal(reply.certificate_attempts, 1);
    validateShape(reply, params);
  }
}

export function rejectionCases(accepted, proof, incoming) {
  const changedProof = Uint8Array.from(proof); changedProof[0] ^= 1;
  const reordered = structuredClone(accepted); [reordered[0], reordered[1]] = [reordered[1], reordered[0]];
  const invalid = structuredClone(accepted); invalid[99] = structuredClone(incoming[100]);
  assert.equal(schnorr.verify(invalid[99].signature, invalid[99].message, invalid[99].public_x), false);
  const changedMessage = structuredClone(accepted); changedMessage[37].message[0] ^= 1;
  return [
    {id: 'tampered-proof', records: accepted, proof: changedProof},
    {id: 'changed-record-order', records: reordered, proof},
    {id: 'changed-message', records: changedMessage, proof},
    {id: 'invalid-wellformed-record', records: invalid, proof},
    {id: 'truncated-proof', records: accepted, proof: proof.slice(0, -1)},
  ];
}
