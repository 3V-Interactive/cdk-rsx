import assert from 'node:assert/strict';
import {ECDH, createECDH, createHash, createPrivateKey, createPublicKey, diffieHellman, randomBytes, sign, verify} from 'node:crypto';
import {schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';

export const LENGTHS = [0, 1, 31, 32, 63, 64, 65, 127, 128, 129, 512, 2048];
export const ORDER = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
export const bytes = hex => Uint8Array.from(Buffer.from(hex, 'hex'));
export const hex = value => Buffer.from(value).toString('hex');
export const digest = value => createHash('sha256').update(value).digest();
const num = value => BigInt('0x' + hex(value));
const scalarBytes = value => Buffer.from(value.toString(16).padStart(64, '0'), 'hex');
const PREFIX = {ed25519: '302e020100300506032b657004220420', x25519: '302e020100300506032b656e04220420'};
const SPKI = {ed25519: '302a300506032b6570032100', x25519: '302a300506032b656e032100'};
export function privateKey(algorithm, seed) {
  return createPrivateKey({key: Buffer.concat([Buffer.from(PREFIX[algorithm], 'hex'), Buffer.from(seed)]), format: 'der', type: 'pkcs8'});
}
export function publicKey(algorithm, raw) {
  return createPublicKey({key: Buffer.concat([Buffer.from(SPKI[algorithm], 'hex'), Buffer.from(raw)]), format: 'der', type: 'spki'});
}
export function rawPublic(key) {return createPublicKey(key).export({format: 'der', type: 'spki'}).subarray(-32);}
function secpKeys(seed) {
  const ec = createECDH('secp256k1'); ec.setPrivateKey(seed);
  const raw = ec.getPublicKey(null, 'uncompressed');
  const key = createPrivateKey({key: Buffer.concat([Buffer.from('30740201010420', 'hex'), seed,
    Buffer.from('a00706052b8104000aa144034200', 'hex'), raw]), format: 'der', type: 'sec1'});
  return {key, public: ec.getPublicKey(null, 'compressed')};
}
export function ecdsaPublic(raw) {
  const full = ECDH.convertKey(raw, 'secp256k1', undefined, undefined, 'uncompressed');
  return createPublicKey({key: Buffer.concat([Buffer.from('3056301006072a8648ce3d020106052b8104000a034200', 'hex'), full]), format: 'der', type: 'spki'});
}
function randomSeed() {
  for (;;) {const seed = randomBytes(32); if (num(seed) > 0n && num(seed) < ORDER) return seed;}
}
function makeRow(length) {
  const seed = randomSeed(), auxiliary = randomBytes(32), message = randomBytes(length);
  const ec = secpKeys(seed), signature = sign('sha256', message, {key: ec.key, dsaEncoding: 'ieee-p1363'});
  const s = num(signature.subarray(32)); if (s > ORDER / 2n) signature.set(scalarBytes(ORDER - s), 32);
  const ed = privateKey('ed25519', seed);
  return {seed: hex(seed), auxiliary: hex(auxiliary), message: hex(message),
    schnorr: {public: hex(schnorr.getPublicKey(seed)), signature: hex(schnorr.sign(message, seed, auxiliary))},
    ecdsa: {public: hex(ec.public), signature: hex(signature)},
    ed25519: {public: hex(rawPublic(ed)), signature: hex(sign(null, message, ed))}};
}
export function makeCorpus(count = 500) {
  assert.ok(count >= 1 && count <= 500);
  const dh = Array.from({length: count}, () => {
    const a = randomBytes(32), b = randomBytes(32), ak = privateKey('x25519', a), bk = privateKey('x25519', b);
    return {a: hex(a), b: hex(b), publicA: hex(rawPublic(ak)), publicB: hex(rawPublic(bk)),
      shared: hex(diffieHellman({privateKey: ak, publicKey: createPublicKey(bk)}))};
  });
  return {schema: 'crypto-live-interop-v1', publicLaboratorySecrets: true, createdAt: new Date().toISOString(),
    generation: 'Node crypto.randomBytes at startup; exact bytes retained; never account keys',
    references: {node: process.version, openssl: process.versions.openssl, schnorr: '@noble/curves1.9.7'},
    rows: Array.from({length: count}, (_, i) => makeRow(LENGTHS[i % LENGTHS.length])),
    fixed32: Array.from({length: count}, () => makeRow(32)), dh};
}
export function independentVerify(algorithm, publicBytes, message, signature) {
  try {
    if (algorithm === 'schnorr') return schnorr.verify(signature, message, publicBytes);
    if (algorithm === 'ecdsa') return verify('sha256', message, {key: ecdsaPublic(publicBytes), dsaEncoding: 'ieee-p1363'}, signature);
    return verify(null, message, publicKey('ed25519', publicBytes), signature);
  } catch {return false;}
}
export function validateCorpus(corpus, count) {
  assert.equal(corpus.schema, 'crypto-live-interop-v1'); assert.equal(corpus.publicLaboratorySecrets, true);
  for (const rows of [corpus.rows, corpus.fixed32]) {
    assert.ok(rows.length >= count);
    const seeds = new Set();
    for (const row of rows) {
      assert.match(row.seed, /^[0-9a-f]{64}$/); assert.match(row.auxiliary, /^[0-9a-f]{64}$/);
      seeds.add(row.seed); const message = bytes(row.message); assert.ok(message.length <= 2048);
      for (const algorithm of ['schnorr', 'ecdsa', 'ed25519']) {
        assert.ok(independentVerify(algorithm, bytes(row[algorithm].public), message, bytes(row[algorithm].signature)), algorithm);
      }
      assert.equal(hex(schnorr.sign(message, bytes(row.seed), bytes(row.auxiliary))), row.schnorr.signature);
      assert.equal(hex(sign(null, message, privateKey('ed25519', bytes(row.seed)))), row.ed25519.signature);
    }
    assert.equal(seeds.size, rows.length);
  }
  assert.ok(corpus.dh.length >= count);
  for (const row of corpus.dh) {
    for (const [seed, expected] of [[row.a, row.publicA], [row.b, row.publicB]])
      assert.equal(hex(rawPublic(privateKey('x25519', bytes(seed)))), expected);
    const a = privateKey('x25519', bytes(row.a)), b = privateKey('x25519', bytes(row.b));
    assert.equal(hex(diffieHellman({privateKey: a, publicKey: createPublicKey(b)})), row.shared);
    assert.equal(hex(diffieHellman({privateKey: b, publicKey: createPublicKey(a)})), row.shared);
  }
}
const ALG = {schnorr: 0, ecdsa: 1, ed25519: 2};
export const algorithmId = algorithm => ALG[algorithm];
function mutationIndex(count) {return Math.floor(count / 2);}
export function signatureRequest(rows, algorithm, count, mutation = 'valid') {
  return rows.slice(0, count).map((row, i) => {
    const out = {seed: bytes(row.seed), auxiliary: bytes(row.auxiliary), message: bytes(row.message),
      reference_key: bytes(row[algorithm].public), reference_signature: bytes(row[algorithm].signature)};
    if (i === mutationIndex(count) && mutation !== 'valid') {
      if (mutation === 'message') {if (out.message.length) out.message[0] ^= 1; else out.message = Uint8Array.of(1);}
      else if (mutation === 'signature') out.reference_signature[0] ^= 1;
      else if (mutation === 'key') out.reference_key.fill(0);
      else throw Error('Unknown signature mutation');
    }
    return out;
  });
}
export function checkSignatures(reply, request, rows, algorithm, mutation) {
  assert.equal(reply.ok, true, reply.error); assert.equal(reply.rows.length, request.length);
  for (let i = 0; i < request.length; i++) {
    const out = reply.rows[i], input = request[i], expected = mutation === 'valid' || i !== mutationIndex(request.length);
    assert.equal(out.reference_valid, expected, `${algorithm} reference->ours row${i}`);
    assert.equal(hex(out.public_key), rows[i][algorithm].public);
    assert.ok(independentVerify(algorithm, out.public_key, input.message, out.signature), `${algorithm} ours->reference row${i}`);
    const changedMessage = Uint8Array.from([...input.message, 2]);
    assert.equal(independentVerify(algorithm, out.public_key, changedMessage, out.signature), false);
    const changedSignature = Uint8Array.from(out.signature); changedSignature[0] ^= 1;
    assert.equal(independentVerify(algorithm, out.public_key, input.message, changedSignature), false);
    assert.equal(independentVerify(algorithm, new Uint8Array(out.public_key.length), input.message, out.signature), false);
    if (algorithm === 'schnorr') assert.equal(hex(out.signature), hex(schnorr.sign(input.message, input.seed, input.auxiliary)));
    if (algorithm === 'ed25519') assert.equal(hex(out.signature), hex(sign(null, input.message, privateKey('ed25519', input.seed))));
  }
  if (algorithm === 'ed25519') {
    assert.deepEqual(reply.ed_fixed, reply.rows.map(r => r.reference_valid));
    assert.deepEqual(reply.ed_dense, reply.rows.map(r => r.reference_valid));
  }
}
export function dhRequest(rows, count, swap, zero = false) {
  return rows.slice(0, count).map((row, i) => ({seed: bytes(swap ? row.b : row.a),
    peer: zero && i === mutationIndex(count) ? new Uint8Array(32) : bytes(swap ? row.publicA : row.publicB)}));
}
export function checkDh(reply, request, rows, swap, zero) {
  assert.equal(reply.ok, true, reply.error); assert.equal(reply.rows.length, request.length);
  for (let i = 0; i < request.length; i++) {
    const row = rows[i], out = reply.rows[i], valid = !zero || i !== mutationIndex(request.length);
    assert.equal(out.valid, valid); assert.equal(hex(out.public_key), swap ? row.publicB : row.publicA);
    const shared = valid ? row.shared : '00'.repeat(32);
    assert.equal(hex(out.shared), shared);
    if (valid) assert.equal(hex(diffieHellman({privateKey: privateKey('x25519', bytes(swap ? row.a : row.b)),
      publicKey: publicKey('x25519', out.public_key)})), shared, 'mixed-party OpenSSL agreement');
    else assert.throws(() => diffieHellman({privateKey: privateKey('x25519', request[i].seed), publicKey: publicKey('x25519', request[i].peer)}));
    for (const prefix of ['global', 'per_four']) {
      assert.equal(reply[`${prefix}_valid`][i], valid);
      assert.equal(hex(reply[`${prefix}_shared`].slice(i * 32, (i + 1) * 32)), shared);
      assert.equal(hex(reply[`${prefix}_public`].slice(i * 32, (i + 1) * 32)), hex(out.public_key));
    }
  }
}
export function inverse(value) {
  let a = ORDER, b = value, x = 0n, y = 1n;
  while (b) {const q = a / b; [a, b] = [b, a - q * b]; [x, y] = [y, x - q * y];}
  return (x % ORDER + ORDER) % ORDER;
}
export function pipelineRows(rows, algorithm, count, mutation = 'valid') {
  return rows.slice(0, count).map((row, i) => {
    const signature = bytes(row[algorithm].signature), bad = mutation === 'invalid' || mutation === 'mixed' && i % 2 === 1;
    if (algorithm === 'schnorr') {
      const message = bytes(row.message); assert.equal(message.length, 32); if (bad) message[0] ^= 1;
      const y = x => scalarBytes(schnorr.utils.lift_x(num(x)).toAffine().y);
      const out = {public_x: bytes(row.schnorr.public), message, signature,
        public_y: {some: y(bytes(row.schnorr.public))}, nonce_y: {some: y(signature.slice(0, 32))}};
      if (mutation === 'wrong-hint' && i === mutationIndex(count)) out.public_y.some.fill(0);
      if (mutation === 'key' && i === mutationIndex(count)) out.public_x.fill(255);
      return out;
    }
    const dg = digest(bytes(row.message)); if (bad) dg[0] ^= 1;
    const hint = scalarBytes(inverse(num(signature.slice(32))));
    if (mutation === 'wrong-hint' && i === mutationIndex(count)) hint.fill(0);
    const publicBytes = bytes(row.ecdsa.public); if (mutation === 'key' && i === mutationIndex(count)) publicBytes.fill(0);
    return {public_key: publicBytes, digest: dg, signature, hint: {some: hint}};
  });
}
