#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {secp256k1, schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {createSession, traceCall, inspectCanister, Principal} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../tests/pocketic/wire-client.mjs';
import {createMethodCodec} from '../../tests/pocketic/wire-runtime.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {execution} from './profile.mjs';
import {FIELD, ORDER} from './schnorr-wire-vectors.mjs';
import {makeRadixCorpus, prepareCorpus, parameters, workspaceShape} from './radix-vectors.mjs';
import {taggedHash, transcriptHash, batchWeights, bip340Challenge, proofColumns, encodeColumns,
  reconstructColumns, createProofOracle} from './radix-proof-oracle.mjs';
import {checkpointLayout, checkpointProof, decodePointSlots, encodePointSlots, CHECKPOINT_TRANSPORTS} from './radix-checkpoints.mjs';
import {packRadixRecords, PACKED_RECORD_BYTES} from './radix-packed.mjs';

export const SECURITY_SEED = 'radix-security-2026-10-27/v1';
export const SELECTED_R4_WASM = 'a89924270e454e0ce252ef5a7361610b3f9d444ac4d859b647cffc937128b698';
export const PINNED_SDK = '33f54b62b46a6693ff6e193a752e052eaa124884';
const Point = secp256k1.Point;
const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, '../..');
const mod = value => (value % ORDER + ORDER) % ORDER;
const integer = bytes => BigInt('0x' + Buffer.from(bytes).toString('hex'));
export const scalarBytes = value => {
  assert.ok(value >= 0n && value < 1n << 256n);
  return Uint8Array.from(Buffer.from(value.toString(16).padStart(64, '0'), 'hex'));
};
const json = (_, value) => typeof value === 'bigint' ? value.toString() :
  value instanceof Uint8Array ? {base64: Buffer.from(value).toString('base64')} : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const multiply = (point, scalar) => scalar === 0n ? Point.ZERO : point.multiplyUnsafe(scalar);
const sumTerms = terms => terms.reduce((sum, term) => sum.add(multiply(term.point, term.scalar)), Point.ZERO);

/** Deliberately untrusted, test-only producer. It checks encodings and hints,
 * but never requires a true signature equation. The strict production oracle
 * is unchanged. Hashes/weights come from its independent OpenSSL exports;
 * point arithmetic is Noble, with no Rust/Wasm producer or verifier imported. */
export function untrustedStatementTerms(records, suppliedWeights = null) {
  assert.ok(records.length >= 1 && records.length <= 100);
  const transcript = transcriptHash(records), sampled = batchWeights(transcript, records.length);
  const weights = suppliedWeights ?? sampled.weights;
  assert.equal(weights.length, records.length);
  const terms = []; let generator = 0n;
  for (const [index, row] of records.entries()) {
    assert.equal(row.public_x.length, 32); assert.equal(row.signature.length, 64); assert.equal(row.message.length, 32);
    const publicPoint = schnorr.utils.lift_x(integer(row.public_x));
    const nonce = schnorr.utils.lift_x(integer(row.signature.slice(0, 32)));
    assert.deepEqual(scalarBytes(publicPoint.toAffine().y), Uint8Array.from(row.public_y.some));
    assert.deepEqual(scalarBytes(nonce.toAffine().y), Uint8Array.from(row.nonce_y.some));
    const s = integer(row.signature.slice(32)), a = weights[index];
    assert.ok(s < ORDER && a > 0n && a < ORDER);
    const e = bip340Challenge(row.public_x, row.signature.slice(0, 32), row.message);
    terms.push({point: nonce, scalar: mod(-a)}, {point: publicPoint, scalar: mod(-a * e)});
    generator = mod(generator + a * s);
  }
  terms.push({point: Point.BASE, scalar: generator});
  return {terms, transcript, weights, coefficientDraws: sampled.draws};
}

export function falseEquationWitness(records, digitBits = 16) {
  const statement = untrustedStatementTerms(records);
  const singles = records.map(row => schnorr.verify(row.signature, row.message, row.public_x));
  assert.ok(singles.some(valid => !valid), 'Attack must contain an independently false signature');
  const columns = proofColumns(statement.terms, digitBits), equation = sumTerms(statement.terms);
  assert.equal(equation.is0(), false, 'The actual transcript-weighted equation must be false');
  assert.equal(reconstructColumns(columns, digitBits).equals(equation), true);
  const base = Uint8Array.from(encodeColumns(columns)), proof = checkpointProof(base, digitBits);
  const relations = checkpointRelations(proof, digitBits);
  assert.equal(relations[0], false, 'The terminal identity is false');
  assert.ok(relations.slice(1).every(Boolean), 'Every nonterminal checkpoint recurrence is exact');
  return {proof, base, statement, equation, receipt: {
    producer: 'test-only untrusted Noble/OpenSSL producer; true columns of a false equation',
    singles, transcriptSha256: Buffer.from(statement.transcript).toString('hex'),
    weights: statement.weights.map(String), coefficientDraws: statement.coefficientDraws,
    originalTerms: statement.terms.length, exactColumnBytes: true, terminalIdentity: false,
    checkpointRelations: relations, equationSec1: Buffer.from(equation.toBytes(false)).toString('hex'),
  }};
}

/** One predicate for each j=0..m-2. j=0 is the terminal identity. */
export function checkpointRelations(proof, digitBits) {
  const layout = checkpointLayout(digitBits);
  assert.equal(proof.length, layout.checkpointProofBytes);
  const columns = decodePointSlots(proof.slice(0, layout.baseProofBytes), layout.columns);
  const saved = decodePointSlots(proof.slice(layout.baseProofBytes), layout.checkpointCount);
  const radix = 1n << BigInt(digitBits);
  return Array.from({length: layout.columns - 1}, (_, j) => {
    const next = j === layout.columns - 2 ? columns.at(-1) : saved[j];
    const expected = j === 0 ? Point.ZERO : saved[j - 1];
    return next.multiplyUnsafe(radix).add(columns[j]).equals(expected);
  });
}

/** Change two adjacent columns by (-B*D,+D). The full Horner equation and
 * every recomputed checkpoint stay exact, while the column relation is false. */
export function hornerPreservingForgery(proof, digitBits, first) {
  const layout = checkpointLayout(digitBits);
  assert.ok(first >= 0 && first < layout.columns - 1);
  const columns = decodePointSlots(proof.slice(0, layout.baseProofBytes), layout.columns);
  const before = reconstructColumns(columns, digitBits), delta = Point.BASE;
  columns[first] = columns[first].subtract(delta.multiplyUnsafe(1n << BigInt(digitBits)));
  columns[first + 1] = columns[first + 1].add(delta);
  assert.equal(reconstructColumns(columns, digitBits).equals(before), true);
  const forged = checkpointProof(encodePointSlots(columns), digitBits);
  assert.notDeepEqual(forged.slice(0, layout.baseProofBytes), proof.slice(0, layout.baseProofBytes));
  assert.ok(checkpointRelations(forged, digitBits).every(Boolean));
  return forged;
}

/** Two false singles cancel either with all-one weights or with the old
 * transcript's actual weights. Their changed signatures must change the new
 * transcript weights, whose equation is independently shown to be nonzero. */
export function cancellationWitness(valid, oldWeighted = false, digitBits = 16) {
  assert.ok(valid.length >= 3);
  assert.ok(valid.every(row => schnorr.verify(row.signature, row.message, row.public_x)));
  const old = untrustedStatementTerms(valid), records = structuredClone(valid), delta = 1n;
  const firstDelta = oldWeighted ? old.weights[1] * delta : delta;
  records[0].signature.set(scalarBytes(mod(integer(records[0].signature.slice(32)) + firstDelta)), 32);
  records[1].signature.set(scalarBytes(mod(integer(records[1].signature.slice(32)) - delta)), 32);
  assert.equal(schnorr.verify(records[0].signature, records[0].message, records[0].public_x), false);
  assert.equal(schnorr.verify(records[1].signature, records[1].message, records[1].public_x), false);
  const cancelledWeights = oldWeighted ? old.weights : Array(records.length).fill(1n);
  assert.equal(sumTerms(untrustedStatementTerms(records, cancelledWeights).terms).is0(), true);
  const witness = falseEquationWitness(records, digitBits);
  assert.notDeepEqual(witness.statement.transcript, old.transcript);
  assert.notEqual(witness.statement.weights[1], old.weights[1]);
  const expected = multiply(Point.BASE, mod(firstDelta - witness.statement.weights[1] * delta));
  assert.equal(expected.is0(), false);
  assert.equal(witness.equation.equals(expected), true);
  return {records, ...witness, receipt: {...witness.receipt, delta: String(delta), editedIndices: [0, 1],
    cancellationUnder: oldWeighted ? 'old transcript weights' : 'all-one weights',
    cancelledEquationIdentity: true, oldTranscriptSha256: Buffer.from(old.transcript).toString('hex'),
    oldWeights: old.weights.map(String), firstScalarDelta: String(firstDelta)}};
}

/** Independent public algebra for the verifier's exact indexed Fiat-Shamir
 * column relation. It accepts false statements so attacks can prove which
 * check must reject, without importing or relaxing a Rust verifier. */
export function columnRelation(records, proof, digitBits = 16, challengeBits = 128, suppliedWeights = null) {
  const params = parameters(digitBits, challengeBits, 7), statement = untrustedStatementTerms(records, suppliedWeights);
  const prefix = proof.slice(0, params.proofBytes), columns = decodePointSlots(prefix, params.columns);
  const challengeWidth = Buffer.alloc(2); challengeWidth.writeUInt16LE(challengeBits);
  const columnCount = Buffer.alloc(4); columnCount.writeUInt32LE(params.columns);
  const termCount = Buffer.alloc(4); termCount.writeUInt32LE(statement.terms.length);
  const seed = taggedHash('newstack/BIP340/radix-certificate/secp256k1/v1/R-P-pairs-then-G/unsigned-LE-digits/XY-BE-identity-LSB',
    Uint8Array.of(digitBits), challengeWidth, columnCount, termCount, statement.transcript, prefix);
  const challenges = columns.map((_, j) => {
    const index = Buffer.alloc(4); index.writeUInt32LE(j);
    return integer(taggedHash('newstack/BIP340/radix-certificate/secp256k1/v1/column-challenge', seed, index).slice(0, challengeBits / 8));
  });
  const mask = (1n << BigInt(digitBits)) - 1n;
  const coefficients = statement.terms.map(term => challenges.reduce((sum, challenge, j) =>
    sum + challenge * (term.scalar >> BigInt(digitBits * j) & mask), 0n));
  assert.ok(coefficients.every(value => value < ORDER));
  let point = statement.terms.reduce((sum, term, i) => sum.add(multiply(term.point, coefficients[i])), Point.ZERO);
  for (let j = 0; j < columns.length; j++) point = point.subtract(multiply(columns[j], challenges[j]));
  return {point, seed, challenges, coefficients};
}

export function securityCaseArgs(row) {
  return [row.transport === 'records' ? row.records : row.packed, row.proof,
    row.digitBits, row.challengeBits, row.windowBits];
}

export function encodeSecurityCase(iface, row) {
  const method = CHECKPOINT_TRANSPORTS[row.transport].update;
  const descriptor = iface.methods.find(value => value.name === method);
  assert.equal(descriptor?.mode, 'update', `${method}: actual update descriptor`);
  const args = securityCaseArgs(row), request = encodeWireArgs(iface, method, args);
  const decoded = createMethodCodec(descriptor, iface.types).decodeRequest(request);
  assert.deepEqual(encodeWireArgs(iface, method, decoded), request, 'Schema-encoded exact packet roundtrip');
  assert.notEqual(Buffer.from(request.subarray(0, 4)).toString(), 'DIDL', 'Wire, not Candid');
  if (row.wireMutation === 'truncate-envelope') return {method, request: request.slice(0, -1), decoded: null};
  if (row.wireMutation === 'extra-envelope-byte') return {method, request: Uint8Array.from([...request, 0]), decoded: null};
  assert.equal(row.wireMutation, undefined);
  return {method, request, decoded};
}

export function buildSecurityPlan(seed = SECURITY_SEED) {
  const distinct = prepareCorpus(makeRadixCorpus('distinct', seed), undefined, 'distinct');
  const repeated = prepareCorpus(makeRadixCorpus('same-key', seed), undefined, 'same-key');
  const valid = [], rejects = [], oracles = [], oracleCache = new Map();
  const honest = (records, digitBits) => {
    const key = sha(packRadixRecords(records));
    if (!oracleCache.has(key)) oracleCache.set(key, createProofOracle(records));
    const oracle = oracleCache.get(key), base = oracle.expectedProof(digitBits);
    oracle.assertProof(base, digitBits);
    return {base, proof: checkpointProof(base, digitBits)};
  };
  function entry(id, records, proof, options = {}) {
    const row = {id, records, packed: records ? packRadixRecords(records) : options.packed,
      proof: Uint8Array.from(proof), digitBits: 16, challengeBits: 128, windowBits: 7,
      transport: 'packed', expect: 'reject', family: id.split('-')[0], ...options};
    assert.match(id, /^[a-z0-9][a-z0-9-]*$/);
    assert.ok(row.packed instanceof Uint8Array || row.transport === 'records');
    return row;
  }
  for (const count of [1, 3, 4, 5, 16, 17, 100]) {
    const records = distinct.accepted.slice(0, count), {proof} = honest(records, 16);
    valid.push(entry(`valid-n${count}-b16-t128`, records, proof, {expect: 'accept', family: 'valid'}));
  }
  for (const [count, digitBits, challengeBits] of [[3, 16, 160], [5, 20, 128], [17, 20, 160], [16, 32, 128], [100, 32, 160]]) {
    const records = distinct.accepted.slice(0, count), {proof} = honest(records, digitBits);
    valid.push(entry(`valid-n${count}-b${digitBits}-t${challengeBits}`, records, proof,
      {digitBits, challengeBits, expect: 'accept', family: 'valid'}));
  }
  const repeatProof = honest(repeated.accepted, 16).proof;
  valid.push(entry('valid-repeated-n100', repeated.accepted, repeatProof, {expect: 'accept', family: 'valid'}));
  valid.find(row => row.id === 'valid-n5-b20-t128').transport = 'records';
  const full = valid.find(row => row.id === 'valid-n100-b16-t128');
  const {baseProofBytes, columns, checkpointCount} = checkpointLayout(16);
  const saved = decodePointSlots(full.proof.slice(baseProofBytes), checkpointCount);
  const add = (id, options = {}) => rejects.push(entry(id, options.records ?? full.records, options.proof ?? full.proof, options));
  const edit = (id, mutate, options = {}) => {
    const records = structuredClone(full.records); mutate(records); add(id, {...options, records});
  };
  for (let slot = 0; slot < checkpointCount; slot++) {
    const points = saved.slice(); points[slot] = points[slot].add(Point.BASE);
    const proof = Uint8Array.from(Buffer.concat([full.proof.slice(0, baseProofBytes), encodePointSlots(points)]));
    add(`checkpoint-wrong-slot-${String(slot).padStart(2, '0')}`, {proof,
      evidence: {slot, canonicalPoints: true, relations: checkpointRelations(proof, 16)}});
  }
  for (const first of [0, 6, columns - 2]) add(`horner-preserving-columns-${first}-${first + 1}`,
    {proof: hornerPreservingForgery(full.proof, 16, first), evidence: {columns: [first, first + 1],
      canonicalPoints: true, terminalIdentity: true, everyCheckpointRecurrence: true, columnRelationChanged: true}});
  for (const [part, coordinate, offset] of [['base', 'x', 0], ['suffix', 'y', baseProofBytes + 32]]) {
    const proof = full.proof.slice(); proof.set(scalarBytes(FIELD), offset);
    add(`proof-field-${part}-${coordinate}-p`, {proof, evidence: {part, coordinate, value: String(FIELD)}});
  }
  for (const [id, count, change] of [['untrusted-false-message-n17', 17, rows => {rows[16].message[0] ^= 1;}],
    ['untrusted-false-s-n1', 1, rows => {rows[0].signature.set(scalarBytes(mod(integer(rows[0].signature.slice(32)) + 1n)), 32);}]]) {
    const records = structuredClone(distinct.accepted.slice(0, count)); change(records);
    const witness = falseEquationWitness(records); add(id, {records, proof: witness.proof, evidence: witness.receipt});
  }
  for (const oldWeighted of [false, true]) {
    const original = distinct.accepted.slice(0, 3), attack = cancellationWitness(original, oldWeighted);
    add(`untrusted-cancellation-${oldWeighted ? 'old-transcript' : 'all-one'}`,
      {records: attack.records, proof: attack.proof, evidence: attack.receipt});
    if (oldWeighted) {
      const old = untrustedStatementTerms(original), cancelled = untrustedStatementTerms(attack.records, old.weights);
      assert.deepEqual(cancelled.terms.map(term => term.scalar), old.terms.map(term => term.scalar));
      assert.ok(cancelled.terms.every((term, i) => term.point.equals(old.terms[i].point)));
      const proof = honest(original, 16).proof, relation = columnRelation(attack.records, proof);
      assert.ok(checkpointRelations(proof, 16).every(Boolean));
      assert.equal(relation.point.is0(), false);
      add('untrusted-cancellation-old-transcript-original-proof', {records: attack.records, proof, evidence: {
        producer: 'Original independent honest proof, unchanged after old-weight-cancelling s mutations',
        singles: attack.receipt.singles, oldTranscriptSha256: attack.receipt.oldTranscriptSha256,
        transcriptSha256: attack.receipt.transcriptSha256, originalProofUnchanged: true,
        oldPreparedTermsUnchanged: true, oldWeightedEquationIdentity: true, currentWeightedEquationIdentity: false,
        terminalIdentity: true, everyCheckpointRecurrence: true, currentColumnRelationIdentity: false,
        currentRelationSec1: Buffer.from(relation.point.toBytes(false)).toString('hex'),
        currentRelationSeed: Buffer.from(relation.seed).toString('hex'), currentColumnChallenges: relation.challenges.map(String),
      }});
    }
  }
  const other = distinct.accepted.slice(1).concat(distinct.accepted[0]);
  add('binding-transplanted-proof', {proof: honest(other, 16).proof, evidence: {allSinglesValid: true, source: 'rotated ordered statement'}});
  edit('binding-reordered-records', rows => {[rows[0], rows[99]] = [rows[99], rows[0]];});
  edit('binding-duplicate-record', rows => {rows[99] = structuredClone(rows[0]);});
  edit('binding-public-key-and-hint', rows => {rows[37].public_x = rows[38].public_x; rows[37].public_y = rows[38].public_y;});
  edit('binding-message', rows => {rows[37].message[0] ^= 1;});
  edit('binding-scalar', rows => {rows[99].signature.set(scalarBytes(mod(integer(rows[99].signature.slice(32)) + 1n)), 32);});
  edit('binding-nonce-and-hint', rows => {rows[37].signature.set(rows[38].signature.slice(0, 32)); rows[37].nonce_y = rows[38].nonce_y;});
  edit('binding-public-hint', rows => {rows[37].public_y = rows[38].public_y;});
  edit('binding-nonce-hint', rows => {rows[37].nonce_y = rows[38].nonce_y;});
  for (const [suffix, value] of [['p-minus-one', FIELD - 1n], ['p', FIELD], ['p-plus-one', FIELD + 1n]])
    edit(`field-public-x-${suffix}`, rows => {rows[99].public_x = scalarBytes(value);}, {evidence: {field: 'public_x', index: 99, value: String(value)}});
  for (const field of ['nonce-x', 'public-y', 'nonce-y']) edit(`field-${field}-p`, rows => {
    if (field === 'nonce-x') rows[99].signature.set(scalarBytes(FIELD));
    else rows[99][field === 'public-y' ? 'public_y' : 'nonce_y'].some = scalarBytes(FIELD);
  }, {evidence: {field, index: 99, value: String(FIELD)}});
  for (const [suffix, value] of [['zero', 0n], ['n-minus-one', ORDER - 1n], ['n', ORDER], ['n-plus-one', ORDER + 1n]])
    edit(`scalar-${suffix}`, rows => {rows[99].signature.set(scalarBytes(value), 32);}, {evidence: {field: 's', index: 99, value: String(value)}});
  for (const field of ['public_y', 'nonce_y']) edit(`parity-odd-${field.replace('_', '-')}`, rows => {
    rows[99][field].some = scalarBytes(FIELD - integer(rows[99][field].some));
  }, {evidence: {field, index: 99, oppositeCanonicalCurveRoot: true}});
  add('identity-all-canonical-zero', {proof: checkpointProof(encodePointSlots(Array(columns).fill(Point.ZERO)), 16),
    evidence: {canonicalPoints: true, terminalIdentity: true, everyCheckpointRecurrence: true}});
  add('identity-all-unflagged-zero', {proof: new Uint8Array(full.proof.length)});
  for (const [part, offset, count] of [['base', 0, columns], ['suffix', baseProofBytes, checkpointCount]]) {
    const flagged = full.proof.slice(); flagged[offset + 64 * count] |= 1;
    add(`identity-${part}-nonzero-flagged`, {proof: flagged});
    const zero = full.proof.slice(); zero.fill(0, offset, offset + 64); zero[offset + 64 * count] &= 254;
    add(`identity-${part}-zero-unflagged`, {proof: zero});
  }
  const spareSuffix = full.proof.slice(); spareSuffix[spareSuffix.length - 1] |= 1 << (checkpointCount % 8);
  add('bitmap-suffix-spare-bit', {proof: spareSuffix});
  const b20 = valid.find(row => row.id === 'valid-n5-b20-t128'), spareBase = b20.proof.slice();
  const b20layout = checkpointLayout(20); spareBase[b20layout.baseProofBytes - 1] |= 1 << (b20layout.columns % 8);
  add('bitmap-base-spare-bit-b20', {records: b20.records, proof: spareBase, digitBits: 20});
  for (const [id, proof] of [['empty', new Uint8Array()], ['truncated-final', full.proof.slice(0, -1)],
    ['truncated-base', full.proof.slice(0, baseProofBytes - 1)], ['extra-byte', Uint8Array.from([...full.proof, 0])]])
    add(`length-proof-${id}`, {proof});
  for (const length of [0, 191, 193]) add(`length-packed-${length}`, {packed: full.packed.slice(0, length), evidence: {packedBytes: length}});
  add('length-packed-101-records', {records: [...full.records, distinct.incoming[100]], evidence: {packedRecords: 101}});
  for (const field of ['public_y', 'nonce_y']) {
    const records = structuredClone(full.records); records[99][field] = null;
    // The packed encoder correctly refuses absent hints; this case uses the
    // record endpoint's actual optional-field schema instead.
    rejects.push({...entry(`records-missing-${field.replace('_', '-')}`, full.records, full.proof), records, transport: 'records'});
  }
  for (const length of [63, 65]) {
    const records = structuredClone(full.records);
    records[99].signature = Uint8Array.from([...records[99].signature, 0].slice(0, length));
    rejects.push({...entry(`records-signature-length-${length}`, full.records, full.proof), records, transport: 'records',
      evidence: {index: 99, signatureBytes: length}});
  }
  for (const index of [17, 99]) {
    const records = structuredClone(repeated.accepted); records[index].public_y.some = scalarBytes(0n);
    add(`repeated-late-public-hint-${index}`, {records, proof: repeatProof,
      evidence: {index, earlierMatchingKey: 0, allKeysEqual: true, independentSingleStillTrue: true}});
  }
  for (const wireMutation of ['truncate-envelope', 'extra-envelope-byte'])
    add(`wire-${wireMutation}`, {wireMutation, allowSdkTrap: true, evidence: {malformedWireEnvelope: true}});
  for (const [key, oracle] of oracleCache) oracles.push({statementPackedSha256: key, ...oracle.receipt()});
  assert.equal(new Set([...valid, ...rejects].map(row => row.id)).size, valid.length + rejects.length);
  const recoveryAfter = ['checkpoint-wrong-slot-13', 'untrusted-cancellation-old-transcript-original-proof',
    'bitmap-base-spare-bit-b20', 'length-packed-101-records', 'wire-truncate-envelope', 'wire-extra-envelope-byte'];
  assert.ok(recoveryAfter.every(id => rejects.some(row => row.id === id)));
  const applicationCalls = 2 * valid.length + rejects.length + recoveryAfter.length;
  assert.ok(applicationCalls >= 50 && applicationCalls <= 104, `Bounded application call count: ${applicationCalls}`);
  return {schema: 'radix-security-plan-v1', seed, valid, rejects, recoveryAfter, oracles,
    corpora: {distinct: distinct.corpus, repeated: repeated.corpus}, applicationCalls,
    scope: 'Implementation adversarial tests, not a cryptographic proof or Fiat-Shamir audit. No performance comparison.'};
}

/** Capture the pinned pic-js raw terminal response before its decoder throws.
 * Serial use only; traceCall and createSession already enforce one owned call.
 * No transport failure, decode failure or timeout is an expected rejection. */
export async function wireUpdateWithStatus(session, canisterId, method, request, directory) {
  const client = session.pic.client, originalPost = client.post;
  let terminal = null, pendingStatuses = 0, submitted = false;
  client.post = async (path, body) => {
    if (!['/update/submit_ingress_message', '/read/ingress_status'].includes(path)) return originalPost(path, body);
    const raw = await session.http.postRaw(path, body), value = JSON.parse(raw);
    if (path === '/update/submit_ingress_message') {
      assert.equal(submitted, false, 'Never resubmit an ingress operation'); submitted = true;
      await save(join(directory, 'submit.request.json'), body);
      await writeFile(join(directory, 'submit.response.json'), raw, {flag: 'wx'});
    } else if (value === null) pendingStatuses++;
    else {
      assert.equal(terminal, null, 'One terminal ingress status'); terminal = value;
      await save(join(directory, 'terminal.request.json'), body);
      await writeFile(join(directory, 'terminal.response.json'), raw, {flag: 'wx'});
    }
    return value;
  };
  try {
    const response = await session.pic.updateCall({canisterId, method, sender: Principal.anonymous(), arg: request});
    assert.ok(terminal && Object.hasOwn(terminal, 'Ok'), 'Retain successful raw ingress status');
    assert.deepEqual(Buffer.from(terminal.Ok, 'base64'), Buffer.from(response));
    await writeFile(join(directory, 'response.wire'), response, {flag: 'wx'});
    return {response, terminal, pendingStatuses};
  } catch (error) {
    error.ingressStatus = terminal; error.pendingStatuses = pendingStatuses; throw error;
  } finally {client.post = originalPost;}
}

export function validateSecurityReply(reply, row) {
  assert.equal(typeof reply.ok, 'boolean'); assert.equal(typeof reply.verified, 'boolean');
  assert.equal(reply.prior_call_preparation, false); assert.equal(reply.individual_checks, 0);
  assert.equal(reply.logical_operations, Math.floor(row.packed.length / PACKED_RECORD_BYTES));
  assert.equal(reply.proof_bytes, row.proof.length);
  if (row.expect === 'reject') {assert.equal(reply.verified, false, `Accepted malicious packet ${row.id}`); return;}
  assert.equal(reply.ok, true, reply.error); assert.equal(reply.verified, true, reply.error);
  assert.equal(reply.certificate_attempts, 1);
  const params = parameters(row.digitBits, row.challengeBits, row.windowBits);
  for (const [key, value] of Object.entries({digit_bits: row.digitBits, challenge_bits: row.challengeBits,
    window_bits: row.windowBits, columns: params.columns, coefficient_bits: params.coefficientBits})) assert.equal(reply[key], value);
  for (const [key, value] of Object.entries(workspaceShape(params, 0, row.records.length))) assert.equal(reply[`workspace_${key}`], value);
  assert.ok(BigInt(reply.workspace_bytes) > 0n);
}

export function isExpectedSdkTrap(terminal, measurement) {
  const rejection = terminal?.Err, summary = measurement?.summary, rows = measurement?.trace?.executions;
  if (!rejection || Object.hasOwn(terminal, 'Ok') || rejection.reject_code !== 'CanisterError' ||
    rejection.error_code !== 'CanisterCalledTrap' || rejection.certified !== true ||
    typeof rejection.reject_message !== 'string') return false;
  // This is the exact SDK argument-admission trap, not an arbitrary crypto
  // panic. The pinned server wraps that same message in its certified reject.
  const trapLine = "Canister called `ic0.trap` with message: 'invalid or excessive Wire arguments'";
  if (!/^Error from Canister [a-z0-9-]+: /.test(rejection.reject_message) ||
    rejection.reject_message.split('\n')[0].replace(/^Error from Canister [a-z0-9-]+: /, '') !== trapLine) return false;
  if (summary?.instructionTotalsComplete !== true || summary.memoryDetailsComplete !== true || summary.truncated !== false ||
    summary.runtimeCostsTruncated !== false || summary.subnetRuntimeCostsTruncated !== false ||
    summary.runtimeCostTotalsIncomplete !== false || summary.subnetRuntimeCostTotalsIncomplete !== false ||
    summary.droppedExecutions !== '0' || summary.droppedInstructions !== '0' || summary.droppedInstructionsIncomplete !== false ||
    summary.missingExecutionRows !== 0 || summary.cacheOrNoWasmExecution !== false || !Array.isArray(rows) || rows.length !== 1) return false;
  const row = rows[0];
  return row.api_type === 'update' && row.function === `canister_update ${CHECKPOINT_TRANSPORTS.packed.update}` &&
    row.outcome === 'error' && row.attempt?.status === 'completed' && row.disposition?.state === 'discarded' &&
    row.attempt.instructions_available === true && row.attempt.memory_details_available === true &&
    row.attempt.slice_details_truncated === false && row.detail_truncated === false &&
    typeof row.message === 'string' && row.message.split('\n')[0] === trapLine;
}

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {artifact: {type: 'string'}, out: {type: 'string'},
    'pocket-ic': {type: 'string'}, seed: {type: 'string', default: SECURITY_SEED},
    'expected-wasm': {type: 'string', default: SELECTED_R4_WASM}, help: {type: 'boolean'}}});
  if (opt.help) {console.log('node crypto/bench/radix-security.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY [--seed STRING] [--expected-wasm SHA256]\nActual installed-Wasm adversarial Wire updates only; no query, compilation or performance comparison. Default pins selected R4 a8992427. Unit fixtures: node --test crypto/bench/radix-security.test.mjs'); return;}
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'], 'Require --artifact, --out and --pocket-ic; use --help');
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], installations = [], history = []; let session;
  try {
    const artifact = await loadArtifact(opt.artifact);
    assert.equal(artifact.receipt.wasmSha256, opt['expected-wasm'], 'Explicit tested canonical Wasm identity');
    await save(join(output, 'artifact.json'), artifact.receipt);
    const git = path => {
      const result = spawnSync('git', ['-C', path, 'rev-parse', 'HEAD'], {encoding: 'utf8'});
      assert.equal(result.status, 0, result.stderr); return result.stdout.trim();
    };
    assert.equal(git(join(ROOT, 'cdk-rsx')), PINNED_SDK);
    assert.equal(JSON.parse(await readFile(resolve(HERE, '../../tests/pocketic/node_modules/@noble/curves/package.json'))).version, '1.9.7');
    const sources = Object.fromEntries(await Promise.all(['radix-security.mjs', 'radix-security.test.mjs', 'radix-checkpoints.mjs',
      'radix-proof-oracle.mjs', 'radix-packed.mjs', 'radix-vectors.mjs', 'schnorr-wire-vectors.mjs', 'radix.mjs', 'profile.mjs', 'artifacts.mjs',
      '../../bench/minima-graph/measurement.mjs', '../../bench/minima/measurement.mjs', '../../bench/minima/pic-http.mjs',
      '../../tests/pocketic/wire-client.mjs', '../../tests/pocketic/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-codec.mjs',
      '../../tests/pocketic/node_modules/@dfinity/pic/dist/pocket-ic-client.js',
      '../../tests/pocketic/node_modules/@dfinity/pic/dist/pocket-ic-client-types.js',
      '../../tests/pocketic/package.json', '../../tests/pocketic/package-lock.json', '../../tests/pocketic/binary.mjs',
      '../../tests/pocketic/node_modules/@noble/curves/package.json', '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/weierstrass.js'].map(async name => {
      const bytes = await readFile(resolve(HERE, name)); return [name, {bytes: bytes.length, sha256: sha(bytes)}];
    })));
    const plan = buildSecurityPlan(opt.seed);
    const descriptions = row => ({id: row.id, family: row.family, expect: row.expect, transport: row.transport,
      digitBits: row.digitBits, challengeBits: row.challengeBits, windowBits: row.windowBits,
      packedBytes: row.packed.length, proofBytes: row.proof.length, packedSha256: sha(row.packed), proofSha256: sha(row.proof),
      wireMutation: row.wireMutation ?? null, allowSdkTrap: row.allowSdkTrap === true, evidence: row.evidence ?? null});
    await save(join(output, 'plan.json'), {...plan, corpora: undefined, valid: plan.valid.map(descriptions), rejects: plan.rejects.map(descriptions)});
    await save(join(output, 'corpora.json'), plan.corpora);
    await save(join(output, 'host-receipt.json'), {argv, node: process.version, openssl: process.versions.openssl,
      factoryCommit: git(ROOT), sdkCommit: git(join(ROOT, 'cdk-rsx')), sources, seed: opt.seed, scope: plan.scope,
      queryCalls: 0, priorCallKeyPreparation: false, hostOnlyOracles: plan.oracles});
    await mkdir(join(output, 'wire'));
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const transport = gzipSync(artifact.wasm), targets = new Map();
    async function call(row, id, primer = false) {
      const {method, request} = primer ? {method: 'noop', request: encodeWireArgs(artifact.iface, 'noop', [])} : encodeSecurityCase(artifact.iface, row);
      const label = primer ? `${row.id}-excluded-noop` : row.id, directory = join(output, 'wire', label);
      await mkdir(directory); await writeFile(join(directory, 'request.wire'), request, {flag: 'wx'});
      let received, capture, callError;
      try {
        capture = await traceCall(session, {canisterId: id, label, profile: false, expectedCalls: 1, invoke: async () => {
          received = await wireUpdateWithStatus(session, id, method, request, directory);
          return decodeWireResponse(artifact.iface, method, received.response);
        }});
      } catch (error) {capture = error.measurement; callError = error;}
      assert.ok(capture?.summary.instructionTotalsComplete, `Complete execution trace required: ${label}: ${callError ?? ''}`);
      const executions = capture.trace.executions.filter(turn => /update/i.test(turn.api_type));
      assert.ok(executions.length > 0, `No actual Wasm update execution: ${label}`);
      assert.equal(capture.summary.groups.query.executions, 0);
      for (const turn of executions) {
        assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
        assert.ok(turn.function.includes(method), `Unexpected endpoint execution ${turn.function}`);
      }
      const terminal = received?.terminal ?? callError?.ingressStatus;
      const result = {label, method, canisterId: id.toText(), mode: 'update', queryCalls: 0,
        expectation: primer ? 'excluded noop' : row.expect, excludedNoop: primer, recovery: row.recovery === true,
        requestBytes: request.length, requestSha256: sha(request), responseBytes: received?.response.length ?? null,
        responseSha256: received ? sha(received.response) : null, terminal, reply: capture.value ?? null,
        pendingStatuses: received?.pendingStatuses ?? callError?.pendingStatuses ?? null,
        hostMillis: capture.hostMillis, cycleDebit: capture.metadata.cycleDebit, tracePath: capture.tracePath,
        traceSummary: capture.summary, executions: executions.map(turn => ({apiType: turn.api_type, function: turn.function,
          moduleHash: turn.module_hash, outcome: turn.outcome, instructions: turn.instructions,
          pageAccessInstructions: turn.page_access_instructions, attempt: turn.attempt, disposition: turn.disposition})),
        callError: callError ? String(callError.stack ?? callError) : null};
      history.push({label, canisterId: id.toText(), method, mode: 'update'});
      if (callError) {
        result.status = isExpectedSdkTrap(terminal, capture) ? row.allowSdkTrap ? 'sdk-trap' : 'unexpected-typed-trap' : 'unexpected-error';
        await save(join(directory, 'result.json'), result); rows.push(result);
        assert.ok(!primer && row.expect === 'reject' && row.allowSdkTrap && result.status === 'sdk-trap', `Unexpected call error ${label}: ${callError}`);
      } else {
        try {
          result.executionAccounting = execution(capture, method).executionAccounting;
          if (primer) assert.equal(capture.value, null); else validateSecurityReply(capture.value, row);
        } catch (error) {
          result.status = 'unexpected-reply'; result.validationError = String(error.stack ?? error);
          await save(join(directory, 'result.json'), result); rows.push(result); throw error;
        }
        result.status = primer ? 'excluded-noop' : row.expect === 'accept' ? 'accepted' : 'rejected';
        await save(join(directory, 'result.json'), result); rows.push(result);
      }
      console.log(`${result.status} ${label}`);
      return result;
    }
    for (const row of plan.valid) {
      const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
      await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
      const installed = await inspectCanister(session, id, {label: `${row.id}-installed`});
      assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
      targets.set(row.id, id);
      installations.push({case: row.id, canisterId: id.toText(), canonicalWasmSha256: artifact.receipt.wasmSha256,
        transportSha256: sha(transport), noPriorQuery: true, firstVerificationAfterExcludedNoop: true, installed});
      await call(row, id, true); await call(row, id);
      assert.deepEqual(history.filter(turn => turn.canisterId === id.toText()).map(turn => turn.method),
        ['noop', CHECKPOINT_TRANSPORTS[row.transport].update]);
    }
    const id = targets.get('valid-n100-b16-t128');
    const control = plan.valid.find(row => row.id === 'valid-n100-b16-t128');
    for (const row of plan.rejects) {
      await call(row, id);
      if (plan.recoveryAfter.includes(row.id)) await call({...control, id: `recovery-after-${row.id}`, recovery: true}, id);
    }
    const finished = await inspectCanister(session, id, {label: 'adversarial-finished'});
    assert.equal(history.length, plan.applicationCalls);
    assert.ok(history.every(turn => turn.mode === 'update' && !turn.method.includes('query')));
    const summary = {status: 'PASS', scope: plan.scope, canonicalWasmSha256: artifact.receipt.wasmSha256,
      serverBinarySha256: session.receipt.binarySha256, applicationCalls: history.length, excludedNoops: plan.valid.length,
      validUpdates: plan.valid.length, rejectedUpdates: plan.rejects.length,
      recoveryUpdates: plan.recoveryAfter.length,
      sdkTraps: rows.filter(row => row.status === 'sdk-trap').length, queryCalls: 0, queryExecutions: 0,
      freshness: 'Each accepted control is the first verification on its own fresh installation after one excluded noop. Adversarial updates reuse the full100 control canister, with no query or key preparation at any time.',
      outcomes: rows.filter(row => !row.excludedNoop).map(row => ({id: row.label, status: row.status,
        ok: row.reply?.ok ?? null, verified: row.reply?.verified ?? null, error: row.reply?.error ?? row.terminal?.Err ?? null}))};
    await save(join(output, 'results.json'), {...summary, installations, finished, callHistory: history, rows});
    await save(join(output, 'summary.json'), summary);
    console.log(`PASS ${plan.valid.length} valid controls and ${plan.rejects.length} adversarial updates; ${output}`);
  } catch (error) {await save(join(output, 'failure.json'), {status: 'FAIL', error: String(error.stack ?? error), installations, history, rows}); throw error;}
  finally {if (session) {
    await session.shutdown();
    const stopped = JSON.parse(await readFile(join(output, 'session/shutdown.json'))), binary = join(output, 'session/pocket-ic');
    if (stopped.exitCode === 0 && sha(await readFile(binary)) === session.receipt.binarySha256) {
      await unlink(binary); await save(join(output, 'session/closed-binary-removal.json'), {sha256: session.receipt.binarySha256, reason: 'Owned server stopped'});
    }
  }}
}
if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url)
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
