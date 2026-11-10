import assert from 'node:assert/strict';
import test from 'node:test';
import {readFile} from 'node:fs/promises';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {BACKENDS, HINTS, PATTERNS, ORDER, FIELD, makeCorpus, validateCorpus, records, applicable, validateReply} from './schnorr-wire-vectors.mjs';

test('installed independent signer accepts the official BIP340 vectors', async () => {
  const csv = await readFile(new URL('../../cdk-rsx/ver1/crates/crypto/batch/tests/vectors/bip340.csv', import.meta.url), 'utf8');
  let checked = 0;
  for (const line of csv.trim().split('\n').slice(1)) {
    const row = line.split(',');
    assert.equal(schnorr.verify(Buffer.from(row[5], 'hex'), Buffer.from(row[4], 'hex'), Buffer.from(row[2], 'hex')),
      row[6] === 'TRUE', `official vector${row[0]}`); checked++;
  }
  assert.equal(checked, 19);
});

test('distinct people, one-key distinct and exact repeated tuple remain different populations', () => {
  const corpus = makeCorpus(4);
  validateCorpus(corpus, 4, corpus.populations.map(p => p.id));
  const fake = structuredClone(corpus); fake.populations[0].records[1] = fake.populations[0].records[0];
  assert.throws(() => validateCorpus(fake, 4));
  const fakeHint = structuredClone(corpus); fakeHint.populations[0].records[0].publicY = '00'.repeat(32);
  assert.throws(() => validateCorpus(fakeHint, 4));
  const fakeMessage = structuredClone(corpus); fakeMessage.populations[0].records[0].message = '00'.repeat(32);
  assert.throws(() => validateCorpus(fakeMessage, 4));
});

test('all hint modes preserve identical standard signature and transcript inputs', () => {
  const population = makeCorpus(3).populations[0];
  const rows = HINTS.map(hint => records(population, 3, hint));
  for (let i = 0; i < 3; i++) for (const mode of rows) {
    assert.deepEqual(mode[i].public_x, rows[0][i].public_x);
    assert.deepEqual(mode[i].message, rows[0][i].message);
    assert.deepEqual(mode[i].signature, rows[0][i].signature);
  }
  assert.equal(rows[0][0].public_y, null); assert.equal(rows[0][0].nonce_y, null);
  assert.equal(rows[1][0].public_y.some.length, 32); assert.equal(rows[1][0].nonce_y, null);
  assert.equal(rows[2][0].nonce_y.some.length, 32);
});

test('wrong equations, noncanonical scalars and invalid hints are explicit real inputs', () => {
  const population = makeCorpus(4).populations[0];
  for (const hint of HINTS) for (const pattern of PATTERNS.filter(p => applicable(p, hint))) {
    const changed = records(population, 4, hint, pattern);
    assert.equal(changed.length, 4);
    for (const [i, row] of changed.entries()) {
      if (['valid','invalid','mixed'].includes(pattern)) assert.equal(schnorr.verify(row.signature, row.message, row.public_x),
        pattern === 'valid' || pattern === 'mixed' && i % 2 === 0);
      if (pattern === 'invalid-s') assert.equal(Buffer.from(row.signature.slice(32)).toString('hex'), ORDER.toString(16));
      if (pattern.startsWith('noncanonical-')) assert.equal(BigInt('0x' + Buffer.from((row.public_y && pattern.includes('public') ? row.public_y : row.nonce_y).some).toString('hex')), FIELD);
      if (pattern.startsWith('odd-')) assert.equal((row[pattern.includes('public') ? 'public_y' : 'nonce_y'].some[31] & 1), 1);
    }
  }
  assert.equal(Object.keys(BACKENDS).length, 9);
});

test('reply validation distinguishes accepted aggregate from full fallback and checks every row', () => {
  const reply = {ok: true, error: '', control: false, backend: 5, logical_operations: 100,
    verified: Array(100).fill(true), item_errors: Array(100).fill(0), individual_checks: 0,
    aggregate_attempts: 1, aggregate_accepted: {some: true}, aggregate_error_code: 0, aggregate_error_index: null,
    fallback_used: false, supplied_public_hints: 100, supplied_nonce_hints: 100, prior_call_preparation: false,
    workspace_terms: 201, workspace_encodings: 402, workspace_buckets: 128, workspace_bytes: '100000'};
  validateReply(reply, 100, 'valid', 5, 'public-and-nonce-y');
  for (const [backend, buckets, encodings] of [[6, 64, 402], [7, 128, 402], [8, 32, 201]]) {
    const simd = {...structuredClone(reply), backend, workspace_buckets: buckets, workspace_encodings: encodings};
    validateReply(simd, 100, 'valid', backend, 'public-and-nonce-y');
    simd.workspace_encodings += 1;
    assert.throws(() => validateReply(simd, 100, 'valid', backend, 'public-and-nonce-y'));
  }
  const fake = structuredClone(reply); fake.verified[99] = false;
  assert.throws(() => validateReply(fake, 100, 'valid', 5, 'public-and-nonce-y'));
  const wrong = structuredClone(reply); wrong.verified.fill(false); wrong.item_errors.fill(1);
  wrong.individual_checks = 100; wrong.aggregate_accepted = {some: false}; wrong.fallback_used = true;
  wrong.aggregate_error_code = 1; wrong.aggregate_error_index = {some: 0};
  validateReply(wrong, 100, 'wrong-public-y', 5, 'public-and-nonce-y');
  wrong.individual_checks = 1;
  assert.throws(() => validateReply(wrong, 100, 'wrong-public-y', 5, 'public-and-nonce-y'));
});

test('N1 mixed contains no changed odd record and accepts the aggregate without fallback', () => {
  const population = makeCorpus(1).populations[0];
  for (const hintMode of HINTS) {
    assert.deepEqual(records(population, 1, hintMode, 'mixed'), records(population, 1, hintMode, 'valid'));
    const reply = {ok: true, error: '', control: false, backend: 5, logical_operations: 1,
      verified: [true], item_errors: [0], individual_checks: 0, aggregate_attempts: 1,
      aggregate_accepted: {some: true}, aggregate_error_code: 0, aggregate_error_index: null,
      fallback_used: false, supplied_public_hints: hintMode === 'none' ? 0 : 1,
      supplied_nonce_hints: hintMode === 'public-and-nonce-y' ? 1 : 0, prior_call_preparation: false,
      workspace_terms: 3, workspace_encodings: 6, workspace_buckets: 128, workspace_bytes: '10000'};
    validateReply(reply, 1, 'mixed', 5, hintMode);
    reply.individual_checks = 1;
    assert.throws(() => validateReply(reply, 1, 'mixed', 5, hintMode));
  }
});


test('independent scratch preserves exact checks and is forbidden on N1 or controls', () => {
  const reply = {ok: true, error: '', control: false, backend: 0, logical_operations: 4,
    verified: [true, true, true, true], item_errors: [0, 0, 0, 0], individual_checks: 4,
    aggregate_attempts: 0, aggregate_accepted: null, aggregate_error_code: 0, aggregate_error_index: null,
    fallback_used: false, supplied_public_hints: 4, supplied_nonce_hints: 4, prior_call_preparation: false,
    workspace_terms: 0, workspace_encodings: 0, workspace_buckets: 0, workspace_bytes: '12000'};
  validateReply(reply, 4, 'valid', 0, 'public-and-nonce-y');
  validateReply({...reply, workspace_bytes: '0'}, 4, 'valid', 0, 'public-and-nonce-y');
  assert.throws(() => validateReply({...reply, aggregate_attempts: 1}, 4, 'valid', 0, 'public-and-nonce-y'));
  const single = {...reply, logical_operations: 1, verified: [true], item_errors: [0], individual_checks: 1,
    supplied_public_hints: 1, supplied_nonce_hints: 1};
  assert.throws(() => validateReply(single, 1, 'valid', 0, 'public-and-nonce-y'));
  const control = {...reply, control: true, verified: [false, false, false, false], individual_checks: 0};
  assert.throws(() => validateReply(control, 4, 'valid', 0, 'public-and-nonce-y', {control: true}));
});
