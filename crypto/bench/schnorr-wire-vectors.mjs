import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';

export const ORDER = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
export const FIELD = 0xfffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2fn;
export const BACKENDS = Object.freeze({individual: 0, 'pippenger-w5': 1,
  'jacobian-w6': 2, 'jacobian-w7': 3, 'jacobian-glv-w7': 4, 'jacobian-glv-w8': 5,
  'simd-jacobian-glv-w7': 6, 'simd-jacobian-glv-w8': 7, 'simd-jacobian-w6': 8});
export const HINTS = Object.freeze(['none', 'public-y', 'public-and-nonce-y']);
export const PATTERNS = Object.freeze(['valid', 'invalid', 'mixed', 'invalid-s',
  'wrong-public-y', 'wrong-nonce-y', 'odd-public-y', 'odd-nonce-y',
  'noncanonical-public-y', 'noncanonical-nonce-y']);
const hex32 = value => value.toString(16).padStart(64, '0');
const bytes = value => Uint8Array.from(Buffer.from(value, 'hex'));
const number = value => BigInt('0x' + value);
const hash = value => createHash('sha256').update(value).digest();

export function evenY(xHex) {
  return hex32(schnorr.utils.lift_x(number(xHex)).toAffine().y);
}

export function makeSchnorrRecord(seed, keyIndex, messageIndex) {
  assert.ok(Number.isInteger(keyIndex) && keyIndex >= 0 && Number.isInteger(messageIndex) && messageIndex >= 0);
  const secret = bytes(hex32(number(hash(`${seed}/secret/${keyIndex}`).toString('hex')) % (ORDER - 1n) + 1n));
  const message = hash(`${seed}/message/${messageIndex}`);
  const aux = hash(`${seed}/aux/${keyIndex}/${messageIndex}`);
  const publicKey = Buffer.from(schnorr.getPublicKey(secret)).toString('hex');
  const signature = Buffer.from(schnorr.sign(message, secret, aux)).toString('hex');
  assert.equal(schnorr.verify(bytes(signature), message, bytes(publicKey)), true);
  return {publicX: publicKey, message: message.toString('hex'), signature,
    publicY: evenY(publicKey), nonceY: evenY(signature.slice(0, 64))};
}

export function makeCorpus(count, seed = 'schnorr-wire-2026-10-25') {
  assert.ok(Number.isInteger(count) && count >= 1 && count <= 500);
  const distinct = Array.from({length: count}, (_, i) => makeSchnorrRecord(seed, i, i));
  const oneKey = Array.from({length: count}, (_, i) => makeSchnorrRecord(seed, 0, i));
  return {schema: 'schnorr-wire-v1', signer: '@noble/curves1.9.7 Schnorr BIP340', messageBytes: 32,
    seed, populations: [{id: 'many-keys-distinct', records: distinct},
      {id: 'one-key-distinct', records: oneKey}, {id: 'same-tuple', records: Array(count).fill(distinct[0])}]};
}

export function validateSchnorrRecords(rows) {
  assert.ok(Array.isArray(rows) && rows.length);
  const keys = new Map(), messages = new Set(), sigs = new Set(), nonces = new Set(), tuples = new Set();
  for (const row of rows) {
    for (const key of ['publicX', 'message', 'publicY', 'nonceY']) assert.match(row[key], /^[0-9a-f]{64}$/);
    assert.match(row.signature, /^[0-9a-f]{128}$/);
    for (const [xHex, yHex] of [[row.publicX, row.publicY], [row.signature.slice(0, 64), row.nonceY]]) {
      const x = number(xHex), y = number(yHex);
      assert.ok(x < FIELD && y < FIELD && (y & 1n) === 0n);
      assert.equal(y * y % FIELD, (x * x % FIELD * x + 7n) % FIELD);
      assert.equal(evenY(xHex), yHex);
    }
    assert.ok(number(row.signature.slice(64)) < ORDER);
    assert.equal(schnorr.verify(bytes(row.signature), bytes(row.message), bytes(row.publicX)), true,
      'Independent noble BIP340 reverification of every selected record');
    keys.set(row.publicX, (keys.get(row.publicX) ?? 0) + 1);
    messages.add(row.message); sigs.add(row.signature); nonces.add(row.signature.slice(0, 64));
    tuples.add(row.publicX + row.message + row.signature + row.publicY + row.nonceY);
  }
  return {records: rows.length, uniquePublicKeys: keys.size, uniqueMessages: messages.size,
    uniqueSignatures: sigs.size, uniqueNonces: nonces.size, uniqueTuples: tuples.size,
    keyMultiplicities: [...keys.values()].sort((a, b) => b - a)};
}

export function validateCorpus(corpus, count, selected = ['many-keys-distinct']) {
  assert.equal(corpus.schema, 'schnorr-wire-v1'); assert.equal(corpus.messageBytes, 32);
  assert.ok(Array.isArray(corpus.populations));
  assert.equal(new Set(corpus.populations.map(p => p.id)).size, corpus.populations.length);
  for (const id of selected) {
    const pop = corpus.populations.find(p => p.id === id); assert.ok(pop && pop.records.length >= count);
    const stats = validateSchnorrRecords(pop.records.slice(0, count));
    if (id === 'many-keys-distinct') {assert.equal(stats.uniquePublicKeys, count); assert.equal(stats.uniqueMessages, count); assert.equal(stats.uniqueSignatures, count);}
    else if (id === 'one-key-distinct') {assert.equal(stats.uniquePublicKeys, 1); assert.equal(stats.uniqueMessages, count); assert.equal(stats.uniqueSignatures, count);}
    else {assert.equal(id, 'same-tuple'); assert.equal(stats.uniquePublicKeys, 1); assert.equal(stats.uniqueTuples, 1);}
  }
}

export function applicable(pattern, hintMode) {
  if (pattern.endsWith('public-y')) return hintMode !== 'none';
  if (pattern.endsWith('nonce-y')) return hintMode === 'public-and-nonce-y';
  return true;
}

export function records(population, count, hintMode, pattern = 'valid') {
  assert.ok(HINTS.includes(hintMode) && PATTERNS.includes(pattern) && applicable(pattern, hintMode));
  assert.ok(population.records.length >= count);
  return population.records.slice(0, count).map((row, index) => {
    const out = {public_x: bytes(row.publicX), message: bytes(row.message), signature: bytes(row.signature),
      public_y: hintMode === 'none' ? null : {some: bytes(row.publicY)},
      nonce_y: hintMode === 'public-and-nonce-y' ? {some: bytes(row.nonceY)} : null};
    if (pattern === 'invalid' || pattern === 'mixed' && index % 2) out.message[0] ^= 1;
    if (pattern === 'invalid-s') out.signature.set(bytes(hex32(ORDER)), 32);
    if (pattern === 'wrong-public-y') out.public_y.some.fill(0);
    if (pattern === 'wrong-nonce-y') out.nonce_y.some.fill(0);
    if (pattern === 'odd-public-y') out.public_y.some = bytes(hex32(FIELD - number(row.publicY)));
    if (pattern === 'odd-nonce-y') out.nonce_y.some = bytes(hex32(FIELD - number(row.nonceY)));
    if (pattern === 'noncanonical-public-y') out.public_y.some = bytes(hex32(FIELD));
    if (pattern === 'noncanonical-nonce-y') out.nonce_y.some = bytes(hex32(FIELD));
    return out;
  });
}

export function validateReply(reply, count, pattern, backend, hintMode, {control = false} = {}) {
  assert.equal(reply.ok, true, reply.error); assert.equal(reply.control, control); assert.equal(reply.backend, backend);
  assert.equal(reply.logical_operations, count); assert.equal(reply.verified.length, count); assert.equal(reply.item_errors.length, count);
  const expectedVerdicts = Array.from({length: count}, (_, i) =>
    !control && (pattern === 'valid' || pattern === 'mixed' && i % 2 === 0));
  const aggregateAccepted = expectedVerdicts.every(Boolean);
  for (let i = 0; i < count; i++) {
    assert.equal(reply.verified[i], expectedVerdicts[i], `record${i}`);
    assert.equal(reply.item_errors[i], control || ['valid', 'invalid', 'mixed'].includes(pattern) ? 0 : pattern === 'invalid-s' ? 2 : 1);
  }
  assert.equal(reply.individual_checks, control ? 0 : backend === 0 || !aggregateAccepted ? count : 0);
  assert.equal(reply.aggregate_attempts, !control && backend !== 0 ? 1 : 0);
  assert.deepEqual(reply.aggregate_accepted, control || backend === 0 ? null : {some: aggregateAccepted});
  assert.equal(reply.fallback_used, !control && backend !== 0 && !aggregateAccepted);
  const admission = !control && backend !== 0 && !['valid', 'invalid', 'mixed'].includes(pattern);
  assert.equal(reply.aggregate_error_code, admission ? pattern === 'invalid-s' ? 2 : 1 : 0);
  assert.deepEqual(reply.aggregate_error_index, admission ? {some: 0} : null);
  assert.equal(reply.supplied_public_hints, hintMode === 'none' ? 0 : count);
  assert.equal(reply.supplied_nonce_hints, hintMode === 'public-and-nonce-y' ? count : 0);
  assert.equal(reply.prior_call_preparation, false);
  if (!control && backend !== 0) {
    assert.equal(reply.workspace_terms, 2 * count + 1);
    assert.equal(reply.workspace_encodings, (2 * count + 1) * ([4, 5, 6, 7].includes(backend) ? 2 : 1));
    assert.equal(reply.workspace_buckets, {1: 31, 2: 32, 3: 64, 4: 64, 5: 128, 6: 64, 7: 128, 8: 32}[backend]);
    assert.ok(BigInt(reply.workspace_bytes) > 0n);
  } else {
    assert.equal(reply.workspace_terms, 0); assert.equal(reply.workspace_encodings, 0);
    assert.equal(reply.workspace_buckets, 0);
    // Independent SIMD scratch is call-local and never aggregate work. Older
    // captures and scalar-only builds report zero for the same endpoint.
    const bytes = BigInt(reply.workspace_bytes);
    assert.ok(bytes >= 0n && bytes <= 0xffffffffffffffffn);
    if (control || count < 4 || hintMode !== 'public-and-nonce-y') assert.equal(bytes, 0n);
  }
}
