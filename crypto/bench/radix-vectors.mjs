import assert from 'node:assert/strict';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeSchnorrRecord, records, validateCorpus, validateSchnorrRecords} from './schnorr-wire-vectors.mjs';

export const QUERY_RECORDS = 105;
export const ACCEPTED_RECORDS = 100;
export const REJECTED_INDICES = Object.freeze([100, 101, 102, 103, 104]);
export const DIGIT_BITS = Object.freeze(Array.from({length: 25}, (_, i) => i + 8));
export const SCREEN_DIGIT_BITS = Object.freeze([8, 16, 32]);
export const CHALLENGE_BITS = Object.freeze([128, 160]);
export const WINDOWS = Object.freeze([2, 3, 4, 5, 6, 7, 8]);
export const PROVER_MODES = Object.freeze({columns: 0, 'four-columns': 1});
export const POPULATIONS = Object.freeze(['distinct', 'ten-shared', 'ten-groups', 'same-key']);
const CORPUS_SCHEMA = 'schnorr-radix-corpus-v1';
const DEFAULT_SEED = 'schnorr-wire-2026-10-25';

export function populationContract(id) {
  assert.ok(POPULATIONS.includes(id), `Unknown radix population: ${id}`);
  const multiplicities = id === 'distinct' ? Array(100).fill(1) :
    id === 'ten-shared' ? [10, ...Array(90).fill(1)] : id === 'ten-groups' ? Array(10).fill(10) : [100];
  const counts = values => ({records: values.reduce((a, b) => a + b, 0), uniquePublicKeys: values.length,
    uniqueMessages: values.reduce((a, b) => a + b, 0), uniqueSignatures: values.reduce((a, b) => a + b, 0),
    uniqueNonces: values.reduce((a, b) => a + b, 0), uniqueTuples: values.reduce((a, b) => a + b, 0),
    keyMultiplicities: values});
  return {id, accepted: counts(multiplicities),
    query: counts([...multiplicities, 1, 1, 1, 1, 1].sort((a, b) => b - a)),
    expectedRejectedIndices: [...REJECTED_INDICES], messageBytes: 32,
    extras: 'Five separate signer keys; only their message[0] changes in the actual query'};
}

export function makeRadixCorpus(id = 'distinct', seed = DEFAULT_SEED) {
  const contract = populationContract(id);
  const keyIndex = index => index >= ACCEPTED_RECORDS || id === 'distinct' ? index :
    id === 'ten-shared' ? index < 10 ? 0 : index : id === 'ten-groups' ? Math.floor(index / 10) : 0;
  return {schema: CORPUS_SCHEMA, signer: '@noble/curves1.9.7 Schnorr BIP340', messageBytes: 32, seed,
    populations: [{id, contract, records: Array.from({length: QUERY_RECORDS}, (_, index) =>
      makeSchnorrRecord(seed, keyIndex(index), index))}]};
}

export function parameters(digitBits, challengeBits, windowBits) {
  assert.ok(DIGIT_BITS.includes(digitBits) && CHALLENGE_BITS.includes(challengeBits) && WINDOWS.includes(windowBits));
  const columns = Math.ceil(256 / digitBits);
  return {digitBits, challengeBits, windowBits, columns,
    proofBytes: 64 * columns + Math.ceil(columns / 8),
    coefficientBits: challengeBits + digitBits + Math.ceil(Math.log2(columns))};
}

export function matrix() {
  return SCREEN_DIGIT_BITS.flatMap(b => CHALLENGE_BITS.flatMap(t => WINDOWS.map(w => parameters(b, t, w))));
}

/** Each named population owns its exact signer multiplicity contract. Standard
 * schnorr-wire input is an explicit distinct-control source, retaining its bytes. */
export function prepareCorpus(source = null, seed = DEFAULT_SEED, id = 'distinct') {
  const contract = populationContract(id);
  if (source?.schema === 'schnorr-wire-v1') {
    assert.equal(id, 'distinct', 'A standard many-keys corpus supplies only the distinct contract');
    validateCorpus(source, ACCEPTED_RECORDS, ['many-keys-distinct']);
    const original = source.populations.find(p => p.id === 'many-keys-distinct').records;
    const extras = original.length >= QUERY_RECORDS ? original.slice(100, 105) :
      Array.from({length: 5}, (_, j) => makeSchnorrRecord(source.seed ?? seed, 100 + j, 100 + j));
    source = {schema: CORPUS_SCHEMA, signer: source.signer, messageBytes: 32, seed: source.seed ?? seed,
      populations: [{id, contract, records: [...original.slice(0, 100), ...extras]}]};
  }
  source ??= makeRadixCorpus(id, seed);
  assert.equal(source.schema, CORPUS_SCHEMA); assert.equal(source.messageBytes, 32);
  assert.ok(Array.isArray(source.populations));
  assert.equal(new Set(source.populations.map(p => p.id)).size, source.populations.length);
  assert.ok(source.populations.every(p => POPULATIONS.includes(p.id)));
  const population = source.populations.find(p => p.id === id);
  assert.ok(population, `Corpus has no selected population: ${id}`);
  assert.equal(population.records.length, QUERY_RECORDS);
  assert.deepEqual(population.contract, contract, 'The saved population contract must be explicit and exact');
  assert.deepEqual(validateSchnorrRecords(population.records.slice(0, ACCEPTED_RECORDS)), contract.accepted);
  assert.deepEqual(validateSchnorrRecords(population.records), contract.query);
  const corpus = {...source, populations: [structuredClone(population)]};
  const valid = records(corpus.populations[0], QUERY_RECORDS, 'public-and-nonce-y');
  const incoming = structuredClone(valid);
  for (const index of REJECTED_INDICES) incoming[index].message[0] ^= 1;
  for (const [index, row] of incoming.entries()) {
    assert.equal(schnorr.verify(row.signature, row.message, row.public_x), index < ACCEPTED_RECORDS,
      `Independent oracle for actual query record${index}`);
    assert.ok(row.public_y.some.length === 32 && row.nonce_y.some.length === 32 && row.signature.length === 64);
  }
  assert.equal(new Set(incoming.map(row => Buffer.from(row.message).toString('hex'))).size, QUERY_RECORDS);
  return {id, contract, corpus, incoming, accepted: valid.slice(0, ACCEPTED_RECORDS)};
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
  assert.ok([0, 1].includes(proverMode));
  assert.ok(Number.isInteger(records) && records >= 1 && records <= ACCEPTED_RECORDS);
  const terms = 2 * records + 1, checks = terms + params.columns;
  return {terms, checks,
    encodings: proverMode === 1 ? Math.max(checks, 4 * terms) : checks,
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

export function validateQuery(reply, expected, params, {filterOnly = false, proverMode = 0,
  rejectedIndices = REJECTED_INDICES, itemErrors = Array(QUERY_RECORDS).fill(0)} = {}) {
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
  assert.deepEqual(reply.rejected_indices, [...rejectedIndices]);
  assert.deepEqual(Array.from(reply.item_errors), itemErrors, 'Check every incoming verdict/error');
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

export function repeatedPublicYCase(accepted, incoming) {
  const firstByKey = new Map();
  let index = null, firstIndex = null;
  for (const [i, row] of accepted.entries()) {
    const key = Buffer.from(row.public_x).toString('hex');
    if (firstByKey.has(key)) {index = i; firstIndex = firstByKey.get(key);}
    else firstByKey.set(key, i);
  }
  if (index === null) return null;
  const wrongY = Uint8Array.from(incoming[100].public_y.some);
  assert.notDeepEqual(wrongY, accepted[index].public_y.some);
  const badAccepted = structuredClone(accepted), badIncoming = structuredClone(incoming);
  badAccepted[index].public_y.some = wrongY;
  badIncoming[index].public_y.some = Uint8Array.from(wrongY);
  const itemErrors = Array(QUERY_RECORDS).fill(0); itemErrors[index] = 1;
  return {index, firstIndex, accepted: badAccepted, incoming: badIncoming,
    expectedAccepted: accepted.filter((_, i) => i !== index), itemErrors,
    rejectedIndices: [index, ...REJECTED_INDICES].sort((a, b) => a - b)};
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
