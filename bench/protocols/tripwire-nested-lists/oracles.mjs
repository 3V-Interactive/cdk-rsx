import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

export const COUNTS = Object.freeze([1, 8, 32, 128]);
export const KINDS = Object.freeze(['fixed', 'variable']);
export const PROFILES = Object.freeze(['full', 'reject']);
export const REPETITIONS = 8;
export const digest = bytes => ({bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex')});
const utf8 = new TextEncoder(), MASK = (1n << 64n) - 1n;
function integer(value, width) {
  value = BigInt(value);
  return Uint8Array.from({length: width}, () => {const byte = Number(value & 255n); value >>= 8n; return byte;});
}

/** Independent business oracle. Packet bytes are supplied by native Rust Args. */
export function evaluate(test) {
  const input = test.input;
  if (test.reject) return {accepted: false, code: 2, request_id: BigInt(input.request_id), count: 0,
    total: 0n, selected_sku: 0n, digest: 0n, units: 0n};
  let hash = 0xcbf29ce484222325n, units = 0n, total = 0n;
  const bytes = value => {for (const byte of value) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & MASK;};
  const field = value => {bytes(integer(value.length, 4)); bytes(value);};
  bytes(integer(input.address.postal_code, 4));
  field(utf8.encode(input.address.city)); field(utf8.encode(input.address.street));
  for (const item of input.items) {
    const line = BigInt(item.quantity) * BigInt(item.unit_price);
    total += line + (item.taxable ? line / 20n : 0n);
    units += BigInt(item.quantity);
    bytes(integer(item.sku, 8)); bytes(integer(item.quantity, 4)); bytes(integer(item.unit_price, 8));
    bytes([Number(item.taxable)]);
    field(test.kind === 'variable' ? utf8.encode(item.label) : []);
    field(test.kind === 'variable' ? item.note : []);
  }
  return {accepted: true, code: 0, request_id: BigInt(input.request_id), count: input.items.length,
    total, selected_sku: input.items.length ? BigInt(input.items[input.selected].sku) : 0n,
    digest: hash, units};
}

export function checkReply(test, report, state) {
  const expected = evaluate(test), {units, ...fields} = expected;
  for (const [key, value] of Object.entries(fields)) assert.deepEqual(report[key], value, `${test.name}: ${key}`);
  assert.equal(typeof report.body_instructions, 'bigint');
  assert.ok(report.body_instructions > 0n);
  if (expected.accepted) {
    state.revision++; state.units += units; state.total += expected.total; state.digest = expected.digest;
  }
  assert.equal(report.revision, state.revision);
  return expected;
}

export function statistics(values) {
  const items = values.map(BigInt), total = items.reduce((a, b) => a + b, 0n);
  assert.ok(items.length);
  return {samples: items.length, total, min: items.reduce((a, b) => a < b ? a : b),
    max: items.reduce((a, b) => a > b ? a : b), meanNumerator: total, meanDenominator: items.length};
}
