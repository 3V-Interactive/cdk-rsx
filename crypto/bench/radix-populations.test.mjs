import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {makeCorpus, records} from './schnorr-wire-vectors.mjs';
import {POPULATIONS, makeRadixCorpus, prepareCorpus, populationContract, recordIdentity, repeatedPublicYCase,
  parameters, validateQuery} from './radix-vectors.mjs';
import {createProofOracle, statementTerms} from './radix-proof-oracle.mjs';
import {VARIANTS} from './radix.mjs';

const fixtures = new Map();
function fixture(id) {
  if (!fixtures.has(id)) fixtures.set(id, prepareCorpus(makeRadixCorpus(id), undefined, id));
  return fixtures.get(id);
}
const hex = value => Buffer.from(value).toString('hex');

test('named 105-to100 populations enforce signer counts and distinct messages/nonces', () => {
  for (const [id, keys] of [['distinct', 100], ['ten-shared', 91], ['ten-groups', 10], ['same-key', 1]]) {
    const p = fixture(id), actualKeys = new Set(p.accepted.map(row => hex(row.public_x)));
    assert.equal(actualKeys.size, keys); assert.equal(p.contract.accepted.uniquePublicKeys, keys);
    assert.equal(new Set(p.accepted.map(row => hex(row.message))).size, 100);
    assert.equal(new Set(p.accepted.map(row => hex(row.signature.slice(0, 32)))).size, 100);
    assert.equal(new Set(p.incoming.map(row => hex(row.public_x))).size, keys + 5);
    assert.equal(p.incoming.length, 105); assert.equal(p.accepted.length, 100);
    assert.equal(p.contract.accepted.uniqueNonces, 100); assert.equal(p.contract.query.uniqueNonces, 105);
    assert.deepEqual(p.contract, populationContract(id));
  }
  assert.deepEqual(fixture('ten-shared').contract.accepted.keyMultiplicities, [10, ...Array(90).fill(1)]);
  assert.deepEqual(fixture('ten-groups').contract.accepted.keyMultiplicities, Array(10).fill(10));
  assert.deepEqual(POPULATIONS, ['distinct', 'ten-shared', 'ten-groups', 'same-key']);
});

test('the distinct control preserves its original100 records and frozen independent proof', () => {
  const expected = records(makeCorpus(100).populations[0], 100, 'public-and-nonce-y'), p = fixture('distinct');
  assert.deepEqual(p.accepted.map(recordIdentity), expected.map(recordIdentity));
  const proof = createProofOracle(p.accepted).expectedProof(16);
  assert.equal(createHash('sha256').update(proof).digest('hex'),
    '585f5e49fc6ca64900d88d98b6279e47b7420d60f7d18f1008523f0b75ce4d0e');
});

test('saved corpus roundtrips exactly and mixed signers cannot be labelled distinct', () => {
  for (const id of POPULATIONS) {
    const source = JSON.parse(JSON.stringify(fixture(id).corpus));
    const roundtrip = prepareCorpus(source, undefined, id);
    assert.deepEqual(roundtrip.accepted.map(recordIdentity), fixture(id).accepted.map(recordIdentity));
  }
  const relabelled = structuredClone(fixture('ten-shared').corpus);
  relabelled.populations[0].id = 'distinct'; relabelled.populations[0].contract = populationContract('distinct');
  assert.throws(() => prepareCorpus(relabelled));
  const repeatedTuple = structuredClone(fixture('ten-shared').corpus);
  repeatedTuple.populations[0].records[9] = repeatedTuple.populations[0].records[8];
  assert.throws(() => prepareCorpus(repeatedTuple, undefined, 'ten-shared'));
  assert.throws(() => prepareCorpus(makeCorpus(105), undefined, 'ten-groups'));
});

test('all original201 weighted terms remain in the independent proof for repeated-key cohorts', () => {
  const hashes = new Set();
  for (const id of POPULATIONS) {
    const p = fixture(id), statement = statementTerms(p.accepted), oracle = createProofOracle(p.accepted);
    assert.equal(statement.terms.length, 201); assert.equal(oracle.receipt().originalTerms, 201);
    const proof = oracle.expectedProof(16); oracle.assertProof(proof, 16);
    hashes.add(createHash('sha256').update(proof).digest('hex'));
  }
  assert.equal(hashes.size, 4, 'The ordered complete records define each proof, independent of key-count labels');
});

test('a later repeated-key Y hint is checked independently in update and every query row', () => {
  assert.equal(repeatedPublicYCase(fixture('distinct').accepted, fixture('distinct').incoming), null);
  for (const [id, index, firstIndex] of [['ten-shared', 9, 0], ['ten-groups', 99, 90], ['same-key', 99, 0]]) {
    const p = fixture(id), bad = repeatedPublicYCase(p.accepted, p.incoming);
    assert.equal(bad.index, index); assert.equal(bad.firstIndex, firstIndex);
    assert.deepEqual(bad.accepted[index].public_x, p.accepted[firstIndex].public_x);
    assert.deepEqual(bad.accepted[index].signature, p.accepted[index].signature);
    assert.notDeepEqual(bad.accepted[index].public_y.some, p.accepted[index].public_y.some);
    assert.throws(() => createProofOracle(bad.accepted), /exact canonical hint/);
    assert.equal(bad.expectedAccepted.length, 99); assert.equal(bad.itemErrors[index], 1);
    const reply = {ok: true, error: '', filter_only: true, prover_mode: 0,
      digit_bits: 16, challenge_bits: 128, window_bits: 6, columns: 16, coefficient_bits: 148,
      logical_operations: 105, individual_checks: 105, aggregate_attempts: 0, prior_call_preparation: false,
      accepted: bad.expectedAccepted, rejected_indices: bad.rejectedIndices, item_errors: bad.itemErrors,
      proof: new Uint8Array(), proof_generated: false, proof_bytes: 0, filter_workspace_bytes: '44192',
      workspace_terms: 0, workspace_checks: 0, workspace_encodings: 0, workspace_affines: 0, workspace_buckets: 0,
      workspace_bytes: '0', filter_instructions: '1', proof_instructions: '0', body_instructions: '2'};
    validateQuery(reply, bad.expectedAccepted, parameters(16, 128, 6), {filterOnly: true,
      rejectedIndices: bad.rejectedIndices, itemErrors: bad.itemErrors});
    assert.throws(() => validateQuery({...reply, individual_checks: 104}, bad.expectedAccepted, parameters(16, 128, 6), {
      filterOnly: true, rejectedIndices: bad.rejectedIndices, itemErrors: bad.itemErrors}));
  }
});

test('current and fast variants select distinct explicit endpoint pairs', () => {
  assert.deepEqual(VARIANTS.current, {query: 'fresh_schnorr_radix_query', update: 'fresh_schnorr_radix_verify'});
  assert.deepEqual(VARIANTS.fast, {query: 'fresh_schnorr_radix_fast_query', update: 'fresh_schnorr_radix_fast_verify'});
  assert.equal(Object.keys(VARIANTS).length, 2);
});
