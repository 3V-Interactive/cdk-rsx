import assert from 'node:assert/strict';
import test from 'node:test';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {makeCorpus, records} from './schnorr-wire-vectors.mjs';
import {prepareCorpus, parameters, matrix, recordIdentity, rejectionCases, validateQuery, validateUpdate,
  workspaceShape, PROVER_MODES, DIGIT_BITS, SCREEN_DIGIT_BITS} from './radix-vectors.mjs';
import {integerStats, summarizeCalls, queryParameters, parseProfileKinds, PROFILE_KINDS} from './radix.mjs';

test('query105 has100 distinct exact baseline records and five well-formed false equations', () => {
  const original = makeCorpus(100), prepared = prepareCorpus(original);
  const expected = records(original.populations[0], 100, 'public-and-nonce-y');
  assert.equal(prepared.incoming.length, 105);
  assert.equal(prepared.accepted.length, 100);
  assert.equal(new Set(prepared.incoming.map(row => Buffer.from(row.public_x).toString('hex'))).size, 105);
  for (let i = 0; i < 105; i++) {
    const row = prepared.incoming[i];
    assert.equal(schnorr.verify(row.signature, row.message, row.public_x), i < 100);
    assert.equal(row.signature.length, 64);
    assert.equal(row.public_y.some.length, 32);
    assert.equal(row.nonce_y.some.length, 32);
    if (i < 100) assert.deepEqual(recordIdentity(row), recordIdentity(expected[i]));
    else {
      const originalRow = records(prepared.corpus.populations[0], 105, 'public-and-nonce-y')[i];
      assert.deepEqual(row.signature, originalRow.signature);
      assert.deepEqual(row.public_x, originalRow.public_x);
      assert.deepEqual(row.public_y, originalRow.public_y);
      assert.deepEqual(row.nonce_y, originalRow.nonce_y);
      assert.equal(row.message[0], originalRow.message[0] ^ 1);
      assert.deepEqual(row.message.slice(1), originalRow.message.slice(1));
    }
  }
});

test('parameter screen keeps both challenge sizes and exact proof/coefficient sizes', () => {
  const cells = matrix(); assert.equal(cells.length, 42);
  assert.equal(new Set(cells.map(cell => JSON.stringify(cell))).size, 42);
  assert.deepEqual(SCREEN_DIGIT_BITS, [8, 16, 32]);
  assert.deepEqual(DIGIT_BITS, Array.from({length: 25}, (_, i) => i + 8));
  for (const [b, proofBytes, c] of [[8, 2052, 141], [16, 1026, 148], [19, 898, 151],
    [20, 834, 152], [24, 706, 156], [32, 513, 163]]) {
    assert.equal(parameters(b, 128, 7).proofBytes, proofBytes);
    assert.equal(parameters(b, 128, 7).coefficientBits, c);
    assert.equal(parameters(b, 160, 7).coefficientBits, c + 32);
  }
  for (const b of DIGIT_BITS) {
    const params = parameters(b, 160, 6), columns = Math.ceil(256 / b);
    assert.equal(params.columns, columns);
    assert.equal(params.coefficientBits, 160 + b + Math.ceil(Math.log2(columns)));
    assert.equal(params.proofBytes, 64 * columns + Math.ceil(columns / 8));
  }
  for (const args of [[7, 128, 7], [33, 128, 7], [16.5, 128, 7], [NaN, 128, 7],
    [8, 64, 7], [8, 128, 1], [8, 128, 9]]) assert.throws(() => parameters(...args));
});

test('reply validation checks all accepted bytes and forbids filter control proof work', () => {
  const prepared = prepareCorpus(), params = parameters(16, 128, 7);
  const reply = {ok: true, error: '', filter_only: false, prover_mode: 0,
    digit_bits: 16, challenge_bits: 128, window_bits: 7, columns: 16, coefficient_bits: 148,
    logical_operations: 105, individual_checks: 105, aggregate_attempts: 0,
    prior_call_preparation: false, accepted: prepared.accepted,
    rejected_indices: [100, 101, 102, 103, 104], item_errors: new Uint8Array(105),
    proof: new Uint8Array(1026), proof_generated: true, proof_bytes: 1026,
    filter_workspace_bytes: '10000', workspace_terms: 201, workspace_checks: 217,
    workspace_encodings: 217, workspace_affines: 217, workspace_buckets: 64, workspace_bytes: '100000',
    filter_instructions: '100', proof_instructions: '200', body_instructions: '350'};
  validateQuery(reply, prepared.accepted, params);
  const fake = structuredClone(reply); fake.accepted[99].message[0] ^= 1;
  assert.throws(() => validateQuery(fake, prepared.accepted, params));
  assert.throws(() => validateQuery({...reply, individual_checks: 100}, prepared.accepted, params));
  assert.throws(() => validateQuery({...reply, aggregate_attempts: 1}, prepared.accepted, params));
  const filter = {...reply, filter_only: true, proof: new Uint8Array(), proof_generated: false,
    proof_bytes: 0, workspace_terms: 0, workspace_checks: 0, workspace_encodings: 0, workspace_affines: 0,
    workspace_buckets: 0, workspace_bytes: '0', proof_instructions: '0'};
  validateQuery(filter, prepared.accepted, params, {filterOnly: true});
  assert.throws(() => validateQuery({...filter, workspace_bytes: '1'}, prepared.accepted, params, {filterOnly: true}));
  const four = {...reply, prover_mode: 1, workspace_encodings: 804, workspace_affines: 804, workspace_buckets: 256};
  validateQuery(four, prepared.accepted, params, {proverMode: 1});
  assert.throws(() => validateQuery({...four, workspace_encodings: 217}, prepared.accepted, params, {proverMode: 1}));
  assert.deepEqual(reply.proof, four.proof);
  assert.throws(() => validateQuery({...four, workspace_affines: 217}, prepared.accepted, params, {proverMode: 1}));
  const update = {...reply, logical_operations: 100, verified: true, certificate_attempts: 1, individual_checks: 0};
  validateUpdate(update, params);
  assert.throws(() => validateUpdate({...update, verified: false}, params));
});

test('reference and default prover scratch retain exact backing across all42 cells', () => {
  assert.deepEqual(PROVER_MODES, {columns: 0, 'four-columns': 1});
  for (const params of matrix()) for (const records of [1, 5, 100]) {
    const terms = 2 * records + 1, checks = terms + params.columns;
    const baseline = workspaceShape(params, 0, records), four = workspaceShape(params, 1, records);
    assert.equal(baseline.encodings, checks); assert.equal(baseline.affines, checks);
    assert.equal(four.encodings, Math.max(checks, 4 * terms)); assert.equal(four.affines, four.encodings);
    assert.equal(four.buckets, 4 * baseline.buckets);
    assert.throws(() => workspaceShape(params, 2, records));
  }
});

test('query window overrides primary and selected calls while update and matrix windows stay explicit', () => {
  const update = parameters(16, 128, 7);
  for (const stage of ['primary', 'selected-best']) for (const window of [2, 3, 4, 5, 6, 7, 8]) {
    const query = queryParameters(update, window, stage);
    assert.equal(query.windowBits, window); assert.equal(update.windowBits, 7);
    assert.equal(query.digitBits, update.digitBits); assert.equal(query.challengeBits, update.challengeBits);
    assert.equal(query.proofBytes, update.proofBytes);
  }
  assert.deepEqual(queryParameters(update, 6, 'screen'), update);
  assert.deepEqual(queryParameters(update, null, 'primary'), update);
  for (const window of [1, 9]) assert.throws(() => queryParameters(update, window, 'primary'));
  assert.throws(() => queryParameters(update, 6, 'missing-stage'));
});

test('profile selection admits a unique subset and update-only profiling', () => {
  assert.deepEqual(parseProfileKinds(PROFILE_KINDS.join(',')), [...PROFILE_KINDS]);
  assert.deepEqual(parseProfileKinds('update'), ['update']);
  for (const bad of ['', 'update,update', 'update,missing', 'filter,']) assert.throws(() => parseProfileKinds(bad));
});

test('rejection cases retain a genuinely false well-formed record and bind ordered statements', () => {
  const prepared = prepareCorpus(), proof = new Uint8Array(1026);
  const cases = rejectionCases(prepared.accepted, proof, prepared.incoming);
  assert.equal(cases.length, 5);
  assert.equal(cases.find(row => row.id === 'tampered-proof').proof[0], 1);
  const reordered = cases.find(row => row.id === 'changed-record-order').records;
  assert.deepEqual(recordIdentity(reordered[0]), recordIdentity(prepared.accepted[1]));
  assert.equal(schnorr.verify(reordered[0].signature, reordered[0].message, reordered[0].public_x), true);
  const invalid = cases.find(row => row.id === 'invalid-wellformed-record').records[99];
  assert.equal(schnorr.verify(invalid.signature, invalid.message, invalid.public_x), false);
  assert.equal(cases.find(row => row.id === 'truncated-proof').proof.length, 1025);
  assert.deepEqual(prepared.accepted[0].message, prepareCorpus().accepted[0].message);
});

test('whole/body/page reports preserve overlapping raw counters without subtraction', () => {
  assert.deepEqual(integerStats(['9', '3', '6']), {samples: 3, sum: '18', mean: 6, median: '6', min: '3', max: '9'});
  const calls = [
    {instructions: '1000', heapPageInstructions: '400', hostMillis: 5, requestBytes: 20, responseBytes: 30,
      reply: {body_instructions: '800', workspace_bytes: '90'}},
    {instructions: '1100', heapPageInstructions: '500', hostMillis: 7, requestBytes: 20, responseBytes: 30,
      reply: {body_instructions: '850', workspace_bytes: '90'}},
  ];
  const summary = summarizeCalls(calls);
  assert.equal(summary.whole.mean, 1050);
  assert.equal(summary.body.mean, 825);
  assert.equal(summary.pages.mean, 450);
  assert.equal(summary.hostMillisDiagnostic.mean, 6);
});
