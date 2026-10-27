import assert from 'node:assert/strict';
import {createCipheriv, createHash} from 'node:crypto';
import {performance} from 'node:perf_hooks';
import {secp256k1, schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';

// Independent JavaScript oracle. This module imports no Rust/Wasm benchmark,
// batch preparation, SIMD, scalar recoding or certificate implementation.
export const ORDER = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
export const DIGIT_BITS = Object.freeze(Array.from({length: 25}, (_, i) => i + 8));
const TRANSCRIPT_DOMAIN = 'newstack/BIP340/batch-transcript/v1';
const Point = secp256k1.Point;
const mod = value => (value % ORDER + ORDER) % ORDER;
const number = bytes => BigInt('0x' + Buffer.from(bytes).toString('hex'));
const encode32 = value => Buffer.from(value.toString(16).padStart(64, '0'), 'hex');
const sha = bytes => createHash('sha256').update(bytes).digest();

function fixed(bytes, length, label) {
  assert.ok(bytes instanceof Uint8Array || Array.isArray(bytes), `${label}: byte carrier`);
  const out = Buffer.from(bytes); assert.equal(out.length, length, `${label}: length`); return out;
}

export function taggedHash(tag, ...parts) {
  const tagHash = sha(Buffer.from(tag, 'utf8'));
  const hash = createHash('sha256').update(tagHash).update(tagHash);
  for (const part of parts) hash.update(part);
  return hash.digest();
}

function rawRecords(records) {
  assert.ok(Array.isArray(records) && records.length >= 1 && records.length <= 500);
  return records.map((row, index) => {
    const publicX = fixed(row.public_x, 32, `P${index}`);
    const signature = fixed(row.signature, 64, `signature${index}`);
    const message = Buffer.from(row.message);
    assert.ok(message.length <= 1024 * 1024);
    return {row, publicX, signature, message};
  });
}

/** SHA256(tag||tag||u32LE(N)||P||u64LE(message.len)||message||signature...). */
export function transcriptHash(records) {
  const count = Buffer.alloc(4); count.writeUInt32LE(records.length);
  const tag = sha(Buffer.from(TRANSCRIPT_DOMAIN, 'utf8'));
  const hash = createHash('sha256').update(tag).update(tag).update(count);
  for (const row of rawRecords(records)) {
    const length = Buffer.alloc(8); length.writeBigUInt64LE(BigInt(row.message.length));
    hash.update(row.publicX).update(length).update(row.message).update(row.signature);
  }
  return hash.digest();
}

export function bip340Challenge(publicX, nonceX, message) {
  return number(taggedHash('BIP0340/challenge', fixed(nonceX, 32, 'R'), fixed(publicX, 32, 'P'), message)) % ORDER;
}

/** OpenSSL's zero 16-byte IV gives the same zero counter/nonce initial state as
 * IETF ChaCha20. All benchmark streams remain far below the 32-bit carry. */
export function chacha20Bytes(key, length, iv = Buffer.alloc(16)) {
  assert.ok(Number.isInteger(length) && length >= 0 && length < 2 ** 32);
  const cipher = createCipheriv('chacha20', fixed(key, 32, 'ChaCha key'), fixed(iv, 16, 'ChaCha IV'));
  return Buffer.concat([cipher.update(Buffer.alloc(length)), cipher.final()]);
}

export function sampleNonzero(next32) {
  for (let attempt = 0; attempt < 16; attempt++) {
    const scalar = number(fixed(next32(), 32, 'coefficient candidate'));
    if (scalar > 0n && scalar < ORDER) return scalar;
  }
  throw new Error('coefficient rejection sampling exhausted 16 candidates');
}

/** Full-width nonzero rejection sampling; the first weight is exactly one and
 * consumes no stream bytes. Candidate bytes are interpreted as big-endian. */
export function batchWeights(seed, count) {
  assert.ok(Number.isInteger(count) && count >= 1 && count <= 500);
  const cipher = createCipheriv('chacha20', fixed(seed, 32, 'batch seed'), Buffer.alloc(16));
  let draws = 0;
  const next32 = () => { draws++; return cipher.update(Buffer.alloc(32)); };
  const weights = [1n];
  for (let i = 1; i < count; i++) weights.push(sampleNonzero(next32));
  cipher.final();
  return {weights, draws};
}

function checkedPoint(x, hint, label) {
  const point = schnorr.utils.lift_x(number(x));
  const y = point.toAffine().y;
  assert.equal(y & 1n, 0n, `${label}: even lift`);
  if (hint != null) {
    assert.ok(Object.hasOwn(hint, 'some'), `${label}: hint carrier`);
    assert.deepEqual(fixed(hint.some, 32, `${label} Y`), encode32(y), `${label}: exact canonical hint`);
  }
  return point;
}

export function statementTerms(records) {
  const rows = rawRecords(records), transcript = transcriptHash(records);
  const {weights, draws} = batchWeights(transcript, records.length);
  const terms = [];
  let generator = 0n;
  for (let i = 0; i < rows.length; i++) {
    const {row, publicX, signature, message} = rows[i];
    const s = number(signature.subarray(32)); assert.ok(s < ORDER, `s${i}: canonical`);
    const publicPoint = checkedPoint(publicX, row.public_y, `P${i}`);
    const nonce = checkedPoint(signature.subarray(0, 32), row.nonce_y, `R${i}`);
    assert.equal(schnorr.verify(signature, message, publicX), true, `Independent BIP340 signature${i}`);
    const e = bip340Challenge(publicX, signature.subarray(0, 32), message), a = weights[i];
    terms.push({point: nonce, scalar: mod(-a)});
    terms.push({point: publicPoint, scalar: mod(-a * e)});
    generator = mod(generator + a * s);
  }
  terms.push({point: Point.BASE, scalar: generator});
  assert.equal(terms.length, 2 * records.length + 1);
  return {terms, transcript, weights, coefficientDraws: draws};
}

/** One ordinary Noble small-scalar multiplication per nonzero digit/base.
 * Canonical original scalars, unsigned least-significant radix columns. */
export function proofColumns(terms, digitBits) {
  assert.ok(DIGIT_BITS.includes(digitBits));
  for (const term of terms) assert.ok(term.scalar >= 0n && term.scalar < ORDER);
  const count = Math.ceil(256 / digitBits), mask = (1n << BigInt(digitBits)) - 1n;
  return Array.from({length: count}, (_, column) => {
    const shift = BigInt(column * digitBits);
    let sum = Point.ZERO;
    for (const term of terms) {
      const digit = term.scalar >> shift & mask;
      if (digit) sum = sum.add(term.point.multiplyUnsafe(digit));
    }
    return sum;
  });
}

export function encodeColumns(columns) {
  assert.ok(DIGIT_BITS.some(bits => Math.ceil(256 / bits) === columns.length));
  const bytes = Buffer.alloc(64 * columns.length + Math.ceil(columns.length / 8));
  for (let j = 0; j < columns.length; j++) {
    if (columns[j].is0()) bytes[64 * columns.length + (j >> 3)] |= 1 << (j & 7);
    else {
      const {x, y} = columns[j].toAffine();
      encode32(x).copy(bytes, 64 * j); encode32(y).copy(bytes, 64 * j + 32);
    }
  }
  return bytes;
}

export function reconstructColumns(columns, digitBits) {
  assert.ok(DIGIT_BITS.includes(digitBits));
  assert.equal(columns.length, Math.ceil(256 / digitBits));
  let sum = columns.at(-1);
  for (let j = columns.length - 2; j >= 0; j--) {
    for (let bit = 0; bit < digitBits; bit++) sum = sum.double();
    sum = sum.add(columns[j]);
  }
  return sum;
}

/** Host-only cache for one fixed accepted statement. Computing/validating the
 * columns always happens outside the PocketIC capture and host-latency window. */
export function createProofOracle(records) {
  const prepareStart = performance.now(), statement = statementTerms(records), cache = new Map();
  const preparationMillis = performance.now() - prepareStart;
  let checkedProofs = 0;
  const prepare = digitBits => {
    assert.ok(DIGIT_BITS.includes(digitBits));
    if (!cache.has(digitBits)) {
      const start = performance.now(), columns = proofColumns(statement.terms, digitBits);
      assert.equal(reconstructColumns(columns, digitBits).is0(), true, 'Independent original weighted equation');
      const proof = encodeColumns(columns);
      cache.set(digitBits, {proof, columns: columns.length, millis: performance.now() - start});
    }
    return cache.get(digitBits);
  };
  return Object.freeze({
    expectedProof: digitBits => Uint8Array.from(prepare(digitBits).proof),
    assertProof: (proof, digitBits) => {
      const expected = prepare(digitBits).proof;
      assert.deepEqual(Buffer.from(proof), expected, `Independent Noble radix b${digitBits} proof columns`);
      checkedProofs++;
      return {verified: true, digitBits, proofBytes: expected.length,
        proofSha256: sha(expected).toString('hex')};
    },
    receipt: () => ({implementation: 'Node OpenSSL SHA256/ChaCha20 and @noble/curves1.9.7 public small-scalar multiplication',
      scope: 'Exact canonical column bytes, full original ordered statement, unsigned radix digits and identity bitmap. No Rust/Wasm producer or verifier is imported. Host-only cache; no IC state or timing reuse.',
      logicalRecords: records.length, originalTerms: statement.terms.length, checkedProofs,
      transcriptSha256: statement.transcript.toString('hex'), coefficientDraws: statement.coefficientDraws,
      preparationMillis, expected: Object.fromEntries([...cache].map(([bits, value]) => [bits,
        {columns: value.columns, proofBytes: value.proof.length, proofSha256: sha(value.proof).toString('hex'),
          computationMillis: value.millis}]))}),
  });
}
