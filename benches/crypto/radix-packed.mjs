import assert from 'node:assert/strict';

export const PACKED_RECORD_BYTES = 192;
export const PACKED_RECORD_ENCODING = 'publicX[32]||message[32]||signature[64]||publicY[32]||nonceY[32]';

function byteCarrier(value, label) {
  assert.ok(value instanceof Uint8Array || Array.isArray(value), `${label}: byte carrier`);
  assert.ok(value.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255), `${label}: byte range`);
  return Uint8Array.from(value);
}

function checkedCount(count, expectedCount) {
  assert.ok(Number.isInteger(count) && count >= 1 && count <= 105, 'Packed record count must be1..105');
  assert.equal(count, expectedCount, 'Exact packed record count');
}

/** One fixed borrowed record has five required public fields. No equation or
 * hint is trusted by this structural host encoder; the canister checks them. */
export function packRadixRecords(records, expectedCount = records.length) {
  assert.ok(Array.isArray(records)); checkedCount(records.length, expectedCount);
  const out = new Uint8Array(PACKED_RECORD_BYTES * records.length);
  for (const [i, row] of records.entries()) {
    let offset = i * PACKED_RECORD_BYTES;
    for (const [name, length, hinted] of [['public_x', 32, false], ['message', 32, false],
      ['signature', 64, false], ['public_y', 32, true], ['nonce_y', 32, true]]) {
      if (hinted) assert.ok(row[name] && Object.hasOwn(row[name], 'some'), `${name}: required public hint`);
      const bytes = byteCarrier(hinted ? row[name].some : row[name], `${name}${i}`);
      assert.equal(bytes.length, length, `${name}${i}: fixed length`);
      out.set(bytes, offset); offset += length;
    }
  }
  return out;
}

/** Decode a validation view outside IC timing. Slices own their bytes and leave
 * the actual packed reply carrier intact in measurement rows and wire files. */
export function unpackRadixRecords(bytes, expectedCount) {
  const raw = byteCarrier(bytes, 'Packed records');
  assert.equal(raw.length % PACKED_RECORD_BYTES, 0, 'Truncated packed record');
  const count = raw.length / PACKED_RECORD_BYTES;
  checkedCount(count, expectedCount ?? count);
  return Array.from({length: count}, (_, i) => {
    const offset = i * PACKED_RECORD_BYTES;
    return {public_x: raw.slice(offset, offset + 32), message: raw.slice(offset + 32, offset + 64),
      signature: raw.slice(offset + 64, offset + 128), public_y: {some: raw.slice(offset + 128, offset + 160)},
      nonce_y: {some: raw.slice(offset + 160, offset + 192)}};
  });
}
