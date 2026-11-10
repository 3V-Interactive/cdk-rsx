import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {tripwireContract, encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';

const MASK = (1n << 64n) - 1n, INITIAL = 0xcbf29ce484222325n;
const encoder = new TextEncoder();
export const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
export const digest = bytes => ({bytes: bytes.length, sha256: sha256(bytes)});
export const REPRESENTATIVE = Object.freeze([1, 5, 10, 50, 80, 90, 100]);
const integerBits = kind => Number(/^[ui](8|16|32|64|128)$/.exec(kind)?.[1]);
const arrayWidth = kind => Number(/^\[u8;(\d+)\]$/.exec(kind)?.[1]);

export function contracts(manifest) {
  assert.equal(manifest.format, 'tripwire-methods-layout-v1');
  assert.ok([0, 1, 10, 100].includes(manifest.method_count));
  assert.equal(manifest.request_limit, 8192);
  assert.equal(manifest.methods.length, manifest.method_count);
  const output = new Map(), shapes = new Set();
  for (const [index, record] of manifest.methods.entries()) {
    assert.equal(record.method, `method${String(index + 1).padStart(3, '0')}`);
    assert.equal(record.ordinal, index + 1);
    const request = tripwireContract(record.request), response = tripwireContract(record.response);
    const shape = JSON.stringify(request.fields.map(field => [field.kind, field.bound]));
    assert.ok(!shapes.has(shape), 'request ordered carrier layouts must differ'); shapes.add(shape);
    output.set(record.method, {...record, request, response});
  }
  return output;
}

export function input(record, repetition = 0) {
  return Object.fromEntries(record.request.fields.map((field, position) => {
    const seed = record.ordinal * 17 + position * 31 + repetition;
    const bits = integerBits(field.kind), width = arrayWidth(field.kind);
    let value;
    if (bits) {
      const wide = field.kind.startsWith('i') ? -(1n << BigInt(bits - 2)) + BigInt(seed % 17)
        : ((1n << BigInt(bits)) - 1n) ^ BigInt(seed % 127);
      value = bits > 32 ? wide : Number(wide);
    } else if (field.kind === 'bool') value = seed % 2 === 0;
    else if (width) value = Uint8Array.from({length: width}, (_, index) => (seed + index * 23) & 255);
    else if (field.kind === 'bytes') value = Uint8Array.from({length: seed % Math.min(field.bound + 1, 24)}, (_, index) => (seed + index * 23) & 255);
    else if (field.kind === 'text') value = `m${record.ordinal}:f${position}:é🦀`;
    else throw new Error(`Unsupported field kind ${field.kind}`);
    return [field.name, value];
  }));
}

function integerBytes(value, bits) {
  let item = BigInt.asUintN(bits, BigInt(value));
  return Uint8Array.from({length: bits / 8}, () => {const byte = Number(item & 255n); item >>= 8n; return byte;});
}

export function checksum(record, value) {
  let hash = INITIAL ^ BigInt(record.ordinal);
  for (const field of record.request.fields) {
    const item = value[field.name], bits = integerBits(field.kind);
    const bytes = bits ? integerBytes(item, bits) : field.kind === 'bool' ? [Number(item)] : field.kind === 'text' ? encoder.encode(item) : item;
    for (const byte of bytes) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & MASK;
  }
  return hash;
}

export function expected(record, value) {
  const hash = checksum(record, value);
  return Object.fromEntries(record.response.fields.map(field => {
    let item;
    if (field.name === 'checksum') item = hash;
    else if (field.name === 'code') item = record.ordinal;
    else if (field.name === 'marker') item = new Uint8Array(arrayWidth(field.kind)).fill(record.ordinal - 1);
    else if (field.name === 'sample') item = integerBytes(hash, 64);
    else if (field.name === 'label') item = hash.toString(16).padStart(16, '0');
    else if (field.name === 'accepted') item = hash % 2n === 0n;
    else if (field.name === 'negative') item = -BigInt(record.ordinal);
    else if (field.name === 'total') item = (hash << 64n) | BigInt(record.ordinal);
    else throw new Error(`Unsupported reply field ${field.name}`);
    return [field.name, item];
  }));
}

export function assertRoundtrip(record, repetition = 0) {
  const value = input(record, repetition), encoded = encodeTripwire(record.request, value);
  assert.ok(encoded.length <= 8192);
  assert.deepEqual(decodeTripwire(record.request, encoded), value);
  const reply = expected(record, value);
  assert.deepEqual(decodeTripwire(record.response, encodeTripwire(record.response, reply)), reply);
  return {value, encoded, reply};
}

export function validate(record, value, raw) {
  assert.deepEqual(decodeTripwire(record.response, raw), expected(record, value), record.method);
}
