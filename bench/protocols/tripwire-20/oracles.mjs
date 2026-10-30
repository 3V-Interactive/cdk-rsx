import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

export const METHODS = Object.freeze(Array.from({length: 20}, (_, i) => `case${String(i + 1).padStart(2, '0')}`));
export const BOUNDARIES = Object.freeze([0n, 1n, 127n, 128n, 255n, 256n, 0xffff_ffffn, 0x8000_0000_0000_0000n, 0xffff_ffff_ffff_ffffn]);
export const ROW_COUNTS = Object.freeze([0, 1, 512, 1024, 4096]);
const MASK = (1n << 64n) - 1n;
const encoder = new TextEncoder();
export const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
export const u64 = value => BigInt(value) & MASK;
export function pattern(length, seed) {
  return Uint8Array.from({length}, (_, i) => (i * 17 + (i >> 8) * 29 + 3 + seed) & 255);
}
export function ascii(length, seed) {
  return Array.from({length}, (_, i) => String.fromCharCode(32 + (((i * 17 + (i >> 8) * 29 + 3 + seed) & 255) % 95))).join('');
}
export function fnv(bytes, nonce = 0n) {
  let result = 0xcbf29ce484222325n ^ u64(nonce);
  for (const byte of bytes) result = ((result ^ BigInt(byte)) * 0x100000001b3n) & MASK;
  return result;
}
function text8192(seed) {
  const prefix = "hé🦀:";
  return prefix + ascii(8192 - encoder.encode(prefix).length, seed);
}
export function packedRows(count) {
  const out = new Uint8Array(count * 32), view = new DataView(out.buffer);
  for (let row = 0; row < count; row++) {
    [BigInt(row), BigInt(row * 7 + 11), BigInt(row + 100), BigInt(row % 4)]
      .forEach((value, field) => view.setBigUint64(row * 32 + field * 8, value, true));
  }
  return out;
}
export function rowEntries(count) {
  return Array.from({length:count},(_,row)=>({id:BigInt(row),amount:BigInt(row*7+11),sequence:BigInt(row+100),flags:BigInt(row%4)}));
}

/** Additional row cohorts keep the guest schemas and ordinary controls intact. */
export function rowScenario(method, count, repetition) {
  assert.ok(['case13','case14'].includes(method)); assert.ok(ROW_COUNTS.includes(count));
  assert.ok(Number.isInteger(repetition) && repetition >= 0 && repetition < BOUNDARIES.length);
  const nonce=BOUNDARIES[repetition], salt=nonce^0xd6e8_feb8_6659_fd93n;
  const entries=Array.from({length:count},(_,index)=>{
    const row=BigInt(index);
    return {id:u64(salt+row),amount:u64((row*7n+11n)^salt),sequence:u64((row+100n)^salt),flags:u64(salt+row%4n)};
  });
  const rows=new Uint8Array(count*32),view=new DataView(rows.buffer);
  let total=0n;
  for(const [index,row] of entries.entries()) {
    for(const [field,key] of ['id','amount','sequence','flags'].entries()) view.setBigUint64(index*32+field*8,row[key],true);
    total=u64(total+row.amount);
  }
  const input={nonce,count,rows};
  const expected=method==='case13'?stats(rows,nonce,total):{accepted:count<=1024,id:nonce,total:0n};
  return {method,repetition,rowCount:count,rowValueRecipe:'boundary-xor-d6e8feb86659fd93-v1',numericBoundary:nonce.toString(),
    seed:repetition,seeds:{rowSalt:salt.toString()},input,tripwireInput:{nonce,rows:entries},expected};
}
const stats = (bytes, nonce = 0n, extra = 0n) => ({len: BigInt(bytes.length), checksum: fnv(bytes, nonce), extra});

/** One independent logical input/result, reused identically across all codecs. */
export function scenario(method, repetition) {
  assert.ok(METHODS.includes(method));
  assert.ok(Number.isInteger(repetition) && repetition >= 0 && repetition <= 8);
  const index = Number(method.slice(4)), value = BOUNDARIES[repetition], seed = (index + repetition) & 255;
  let input, expected;
  switch (index) {
    case 1: input = value; expected = u64(value + 1n); break;
    case 2:
      input = {from: 7n, to: 11n, amount: value, nonce: value};
      expected = {accepted: input.amount > 0n && input.from !== input.to, id: input.nonce, total: u64(input.from + input.to + input.amount)}; break;
    case 3: {
      input = {nonce: value, digest: pattern(32, seed)};
      const nonce = new Uint8Array(8); new DataView(nonce.buffer).setBigUint64(0, value, true);
      expected = input.digest.map((byte, i) => byte ^ nonce[i % 8]); break;
    }
    case 4: input = `hé🦀:${value}`; expected = input; break;
    case 5: input = text8192(seed); expected = stats(encoder.encode(input)); break;
    case 6: case 7: case 8: case 9: case 19: case 20: {
      const length = index === 6 || index === 19 ? 32768 : index === 20 ? 262144 : 1048576;
      input = {user_id: index === 8 ? 0n : 42n, nonce: value, data: pattern(length, seed)};
      expected = index === 8 ? {accepted: false, id: value, total: 0n} : index === 9 ? stats(input.data.subarray(0, 256), value) :
        index === 19 || index === 20 ? {data: input.data} : stats(input.data, value); break;
    }
    case 10:
      input = {nonce: value, first: pattern(262144, seed), middle: pattern(262144, (seed + 1) & 255), last: pattern(262144, (seed + 2) & 255)};
      expected = stats(input.middle.subarray(131071, 135167), value); break;
    case 11: case 12: {
      input = {user_id: 42n, flags: index === 11 ? 1 : 128, name: `user-${repetition}:é`, bio: text8192(11 + repetition), avatar: pattern(262144, 12 + repetition)};
      const selected = encoder.encode(input.name + input.bio);
      expected = index === 12 ? {accepted: false, id: input.user_id, total: 0n} :
        {user_id: input.user_id, flags: input.flags, name: input.name, bio_len: BigInt(encoder.encode(input.bio).length), checksum: fnv(selected)}; break;
    }
    case 13: case 14: {
      const count = index === 13 ? 512 : 4096;
      input = {nonce: value, count, rows: packedRows(count)};
      expected = index === 14 ? {accepted: false, id: value, total: 0n} :
        stats(input.rows, value, BigInt(count) * 11n + 7n * BigInt(count) * BigInt(count - 1) / 2n); break;
    }
    case 15: case 17: case 18:
      input = value; expected = {data: pattern(index === 15 ? 32 : index === 17 ? 65536 : 1048576, Number(value & 255n))}; break;
    case 16: input = value; expected = ascii(4096, Number(value & 255n)); break;
    default: throw new Error(`Unknown method ${method}`);
  }
  const seeds = index === 10 ? {first: 10 + repetition, middle: 11 + repetition, last: 12 + repetition} :
    index === 11 || index === 12 ? {bio: 11 + repetition, avatar: 12 + repetition} :
    index >= 15 && index <= 18 ? {reply: Number(value & 255n)} : {body: seed};
  return {method, repetition, seed, seeds, numericBoundary: value.toString(), input, expected,
    ...([13,14].includes(index)?{tripwireInput:{nonce:input.nonce,rows:rowEntries(input.count)}}:{})};
}

/** Compact audit data; large byte/text content is represented by size and SHA. */
export function describe(value) {
  if (typeof value === 'bigint') return {u64: value.toString()};
  if (typeof value === 'string') {const bytes = encoder.encode(value); return {utf8Bytes: bytes.length, sha256: sha256(bytes)};}
  if (value instanceof Uint8Array) return {bytes: value.length, sha256: sha256(value)};
  if (Array.isArray(value)) return value.map(describe);
  if (value !== null && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, describe(item)]));
  return value;
}
export function normalize(method, value) {
  const index = Number(method.slice(4));
  if (index === 3) return Uint8Array.from(value);
  if ([15, 17, 18, 19, 20].includes(index)) return {...value, data: Uint8Array.from(value.data)};
  return value;
}
/** Compare complete decoded records independently of codec-created prototypes. */
export function normalizeRecordPrototypes(value) {
  if (value === null || typeof value !== 'object') return value;
  // Canonicalize the byte-view type without enumerating a megabyte of indices.
  if (value instanceof Uint8Array) return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  const output = Array.isArray(value) ? new Array(value.length) : {};
  for (const key of Reflect.ownKeys(value)) {
    if (Array.isArray(value) && key === 'length') continue;
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    assert.ok(Object.hasOwn(descriptor, 'value'), 'Decoded values must have data properties');
    Object.defineProperty(output, key, {value: normalizeRecordPrototypes(descriptor.value), enumerable: true, writable: true, configurable: true});
  }
  return output;
}
export function validateResponse(test, actual) {
  assert.deepEqual(normalizeRecordPrototypes(normalize(test.method, normalizeRecordPrototypes(actual))), normalizeRecordPrototypes(test.expected), `${test.method} repetition ${test.repetition}: full semantic response mismatch`);
}
