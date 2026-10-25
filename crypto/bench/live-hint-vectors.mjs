import assert from 'node:assert/strict';

export const ORDER = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
export const scalar = bytes => BigInt('0x' + Buffer.from(bytes).toString('hex'));
export const scalarBytes = value => Uint8Array.from(Buffer.from(value.toString(16).padStart(64, '0'), 'hex'));

/** Public client computation, independent of the Rust inverse implementations. */
export function inverse(value) {
  assert.ok(value > 0n && value < ORDER);
  let remainder = ORDER, next = value, coefficient = 0n, nextCoefficient = 1n;
  while (next) {
    const quotient = remainder / next;
    [remainder, next] = [next, remainder - quotient * next];
    [coefficient, nextCoefficient] = [nextCoefficient, coefficient - quotient * nextCoefficient];
  }
  assert.equal(remainder, 1n);
  return (coefficient % ORDER + ORDER) % ORDER;
}

export function vectors(text, count = 32) {
  const lines = text.trim().split(/\r?\n/);
  assert.equal(lines.shift(), 'id,key,digest,signature,expected');
  const selected = [], seen = new Set();
  for (const line of lines) {
    const [id, key, digest, signature, expected] = line.split(',');
    if (expected !== 'true' || !/^(02|03)[0-9a-f]{64}$/.test(key) || !/^[0-9a-f]{64}$/.test(digest) || !/^[0-9a-f]{128}$/.test(signature)) continue;
    const s = BigInt('0x' + signature.slice(64));
    if (s <= 0n || s > ORDER / 2n || seen.has(signature)) continue;
    seen.add(signature);
    selected.push({id, key: Uint8Array.from(Buffer.from(key, 'hex')), digest: Uint8Array.from(Buffer.from(digest, 'hex')),
      signature: Uint8Array.from(Buffer.from(signature, 'hex')), s});
    if (selected.length === count) break;
  }
  assert.equal(selected.length, count, 'Insufficient independent, distinct, low-S compressed-key equations');
  return selected;
}
