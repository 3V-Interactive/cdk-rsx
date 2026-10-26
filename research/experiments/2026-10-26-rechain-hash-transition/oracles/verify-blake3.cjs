// Independent oracle verification only: no Cargo, Wasm, PocketIC or source edits.
const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const vectors = JSON.parse(fs.readFileSync(path.join(__dirname, 'vectors.json'), 'utf8'));
const oraclePath = process.argv[2];
assert(oraclePath, 'Pass the pinned @noble/hashes 1.8.0 blake3.js path');
const sourceHash = createHash('sha256').update(fs.readFileSync(oraclePath)).digest('hex');
assert.equal(sourceHash, vectors.blake3_oracle.source_sha256, 'independent oracle source pin');
const { blake3 } = require(path.resolve(oraclePath));
const mod251 = length => Buffer.from(Uint8Array.from({ length }, (_, i) => i % 251));
const digest = bytes => Buffer.from(blake3(bytes));
const be64 = value => {
  const out = Buffer.alloc(8);
  out.writeBigUInt64BE(BigInt(value));
  return out;
};
const framed = bytes => Buffer.concat([be64(bytes.length), bytes]);
const optionNumber = value => value === null
  ? Buffer.from([0])
  : Buffer.concat([Buffer.from([1]), be64(value)]);
const block = (parent, payload) => digest(Buffer.concat([
  Buffer.from('rc'), Buffer.from([parent === null ? 0 : 1]),
  ...(parent === null ? [] : [parent]), payload,
]));
for (const row of vectors.blocks) {
  const parent = row.parent_hex === null ? null : Buffer.from(row.parent_hex, 'hex');
  assert.equal(block(parent, mod251(row.payload_mod251_length)).toString('hex'), row.expected_hex);
}
let parent = null;
for (const row of vectors.chain) {
  parent = block(parent, mod251(row.payload_mod251_length));
  assert.equal(parent.toString('hex'), row.expected_hex);
}
assert.equal(vectors.fingerprint_domain, 'rechain:idempotency:blake3:v1');
for (const row of vectors.fingerprints) {
  const memo = row.memo_hex === null ? null : Buffer.from(row.memo_hex, 'hex');
  const bytes = Buffer.concat([
    Buffer.from(vectors.fingerprint_domain),
    framed(Buffer.from(row.caller_hex, 'hex')),
    ...(memo === null ? [Buffer.from([0])] : [Buffer.from([1]), framed(memo)]),
    optionNumber(row.created_at_time), optionNumber(row.expire_at),
    framed(mod251(row.identity_mod251_length)),
  ]);
  assert.equal(digest(bytes).toString('hex'), row.expected_hex);
}
console.log(JSON.stringify({ independent_blake3_vectors_verified:
  vectors.blocks.length + vectors.chain.length + vectors.fingerprints.length,
  oracle: '@noble/hashes 1.8.0', oracle_source_sha256: sourceHash,
  builds_executed: 0 }, null, 2));
