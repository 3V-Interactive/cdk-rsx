import assert from 'node:assert/strict';
import {ECDH, createHash, createPublicKey, verify} from 'node:crypto';
import {records} from './live-bulk-vectors.mjs';
import {ORDER} from './live-hint-vectors.mjs';

export const BACKENDS = Object.freeze({direct: 0, native: 1, 'native-call-reuse': 2,
  'native-jacobian': 3, 'native-window8': 4, 'native-constants': 5,
  'batch-native': 6, 'batch-jacobian': 7, 'batch-window8': 8,
  'packed-native': 9, 'packed-jacobian': 10, 'packed-window8': 11,
  'packed-gwindow8': 12, 'packed-gwindow10': 13, 'packed-gwindow12': 14,
  'packed-q3-g8': 16, 'packed-q4-g8': 17, 'packed-q5-g8': 18, 'packed-q6-g8': 19,
  'packed-simd4-fixed-g12': 20, 'packed-simd4-dense-g12': 21});

/** Recheck archived/reused client inputs independently before starting IC. */
export function validateCorpus(corpus, count, selected) {
  assert.equal(corpus.messageBytes, 256);
  const names = new Set();
  for (const population of corpus.populations) {assert.ok(!names.has(population.id)); names.add(population.id);}
  const keyObjects = new Map();
  for (const id of selected) {
    const population = corpus.populations.find(row => row.id === id); assert.ok(population);
    assert.ok(population.records.length >= count);
    const tuples = new Set(), messages = new Set(), signatures = new Set(), publicKeys = new Set();
    for (const row of population.records.slice(0, count)) {
      assert.ok(Number.isInteger(row.key_index) && row.key_index >= 0 && row.key_index < population.keys.length);
      assert.match(row.messageHex, /^[0-9a-f]{512}$/); assert.match(row.digestHex, /^[0-9a-f]{64}$/);
      assert.match(row.signatureHex, /^[0-9a-f]{128}$/); assert.match(row.hintHex, /^[0-9a-f]{64}$/);
      const encoded = Buffer.from(population.keys[row.key_index], 'hex');
      const publicBytes = ECDH.convertKey(encoded, 'secp256k1', undefined, undefined, 'uncompressed');
      const canonical = publicBytes.toString('hex'); publicKeys.add(canonical);
      if (!keyObjects.has(canonical)) keyObjects.set(canonical, createPublicKey({format: 'der', type: 'spki',
        key: Buffer.concat([Buffer.from('3056301006072a8648ce3d020106052b8104000a034200', 'hex'), publicBytes])}));
      const message = Buffer.from(row.messageHex, 'hex');
      assert.equal(createHash('sha256').update(message).digest('hex'), row.digestHex);
      assert.equal(verify('sha256', message, {key: keyObjects.get(canonical), dsaEncoding: 'ieee-p1363'},
        Buffer.from(row.signatureHex, 'hex')), true, 'Independent OpenSSL signature check');
      const s = BigInt('0x' + row.signatureHex.slice(64)), w = BigInt('0x' + row.hintHex);
      assert.ok(s > 0n && s <= ORDER / 2n && w > 0n && w < ORDER); assert.equal(s * w % ORDER, 1n);
      messages.add(row.messageHex); signatures.add(row.signatureHex);
      tuples.add(canonical + row.digestHex + row.signatureHex + row.hintHex);
    }
    if (id === 'many-keys-distinct') {assert.equal(publicKeys.size, count); assert.equal(messages.size, count); assert.equal(signatures.size, count);}
    if (id === 'one-key-distinct') {assert.equal(publicKeys.size, 1); assert.equal(messages.size, count); assert.equal(signatures.size, count);}
    if (id === 'same-tuple') {assert.equal(publicKeys.size, 1); assert.equal(tuples.size, 1);}
  }
}

export function freshRecords(population, count, hinted, pattern = 'valid', encoding = 'compressed') {
  assert.ok(['compressed', 'uncompressed'].includes(encoding));
  return records(population, count, hinted, pattern).map(row => ({
    public_key: Uint8Array.from(ECDH.convertKey(Buffer.from(population.keys[row.key_index], 'hex'),
      'secp256k1', undefined, undefined, encoding)), digest: row.digest, signature: row.signature, hint: row.hint,
  }));
}

export function validateFresh(reply, population, count, pattern, backend, {control = false} = {}) {
  assert.ok(Object.values(BACKENDS).includes(backend), 'known fresh backend');
  assert.equal(reply.ok, true, reply.error); assert.equal(reply.control, control); assert.equal(reply.backend, backend);
  assert.equal(reply.logical_operations, count); assert.equal(reply.verified.length, count); assert.equal(reply.item_errors.length, count);
  for (let index = 0; index < count; index++) {
    assert.equal(reply.verified[index], !control && (pattern === 'valid' || pattern === 'mixed' && index % 2 === 0), `record${index}`);
    assert.equal(reply.item_errors[index], !control && pattern === 'wrong-hint' ? 1 : 0, `record${index} error`);
  }
  const qwindow = backend >= 16 && backend <= 19;
  const simd4 = backend === 20 || backend === 21;
  const built = backend === 0 || control || (qwindow || simd4) && pattern === 'wrong-hint' ? 0
    : backend === 2 && population !== 'many-keys-distinct' ? 1 : count;
  assert.equal(reply.native_tables_built, built);
  assert.equal(reply.within_call_key_reuses, backend === 2 && !control && population !== 'many-keys-distinct' ? count - 1 : 0);
  const batch = backend >= 6 && !control;
  assert.equal(reply.fallback_used, batch && pattern === 'wrong-hint');
  assert.deepEqual(reply.batch_error_index, batch && pattern === 'wrong-hint' ? {some: 0} : null);
  assert.equal(reply.batch_error_code, batch && pattern === 'wrong-hint' ? 1 : 0);
  if (batch) {assert.ok(reply.batch_workspace_capacity >= Math.min(count, 100) && reply.batch_workspace_capacity <= 100); assert.ok(BigInt(reply.batch_workspace_bytes) > 0n);
    if (backend >= 12 && backend <= 15) assert.equal(reply.batch_workspace_capacity, 100, 'wide-G call-local scratch capacity');
    if (qwindow) assert.equal(reply.batch_workspace_capacity, 100, 'Q-window call-local scratch capacity');
    if (simd4) assert.equal(reply.batch_workspace_capacity, 100, 'SIMD call-local scratch capacity');
    assert.equal(reply.batch_completed_tiles, pattern === 'wrong-hint' ? 0 : Math.ceil(count / reply.batch_workspace_capacity));}
  else {assert.equal(reply.batch_workspace_capacity, 0); assert.equal(BigInt(reply.batch_workspace_bytes), 0n); assert.equal(reply.batch_completed_tiles, 0);}
}
