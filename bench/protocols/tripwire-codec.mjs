import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

const enc = new TextEncoder(), dec = new TextDecoder('utf-8', {fatal: true});
const bytes = value => value instanceof Uint8Array ? value : Uint8Array.from(value);
const variable = field => field.kind === 'text' || field.kind === 'bytes';

function width(field) {
  if (field.kind === 'bool' || field.kind === 'u8') return 1;
  if (field.kind === 'u32') return 4;
  if (field.kind === 'u64') return 8;
  assert.match(field.kind, /^\[u8;\d+\]$/);
  return Number(field.kind.slice(4, -1));
}

/** Native metadata describes the fixed area; its identity is never on the wire. */
export function tripwireContract(record) {
  const contract = JSON.parse(record.descriptor), schema = Uint8Array.from(record.schema);
  assert.equal(contract.format, 'tripwire-compact-1');
  assert.ok(Number.isInteger(contract.fixed_len) && contract.fixed_len >= 0 && contract.fixed_len <= 2048);
  const digest = createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(record.descriptor).digest().subarray(0, 16);
  assert.deepEqual(schema, new Uint8Array(digest), 'Native descriptor/schema identity mismatch');
  assert.ok(Array.isArray(contract.fields));
  assert.equal(new Set(contract.fields.map(field => field.name)).size, contract.fields.length);
  let offset = 0, remaining = contract.fields.filter(variable).length;
  for (const field of contract.fields) {
    if (variable(field)) {
      assert.ok(Number.isInteger(field.bound) && field.bound >= 0);
      assert.ok(!Object.hasOwn(field, 'offset'));
      remaining--;
      assert.equal(field.boundary_offset, remaining === 0 ? null : offset);
      if (remaining !== 0) offset += 4;
    } else {
      assert.ok(!Object.hasOwn(field, 'boundary_offset'));
      assert.equal(field.offset, offset);
      offset += width(field);
    }
  }
  assert.equal(offset, contract.fixed_len);
  return contract;
}

export function encodeTripwire(contract, value) {
  assert.deepEqual(Object.keys(value).sort(), contract.fields.map(field => field.name).sort());
  const payloads = new Map();
  let length = contract.fixed_len;
  for (const field of contract.fields) {
    if (!variable(field)) continue;
    const data = field.kind === 'text' ? enc.encode(value[field.name]) : bytes(value[field.name]);
    assert.ok(data.length <= field.bound);
    payloads.set(field.name, data);
    length += data.length;
  }
  assert.ok(length <= 2 * 1024 * 1024);
  const output = new Uint8Array(length), view = new DataView(output.buffer);
  let tail = contract.fixed_len;
  for (const field of contract.fields) {
    const item = value[field.name], offset = field.offset;
    if (variable(field)) {
      const data = payloads.get(field.name);
      output.set(data, tail);
      tail += data.length;
      if (field.boundary_offset !== null) view.setUint32(field.boundary_offset, tail - contract.fixed_len, true);
    } else if (field.kind === 'u64') view.setBigUint64(offset, item, true);
    else if (field.kind === 'u32') view.setUint32(offset, item, true);
    else if (field.kind === 'u8') view.setUint8(offset, item);
    else if (field.kind === 'bool') {assert.equal(typeof item, 'boolean'); view.setUint8(offset, Number(item));}
    else {assert.equal(item.length, width(field)); output.set(item, offset);}
  }
  return output;
}

export function decodeTripwire(contract, raw) {
  const data = bytes(raw), view = new DataView(data.buffer, data.byteOffset, data.byteLength), result = {};
  assert.ok(data.length >= contract.fixed_len);
  const payloadLength = data.length - contract.fixed_len;
  let tail = 0;
  for (const field of contract.fields) {
    const offset = field.offset;
    if (variable(field)) {
      const end = field.boundary_offset === null ? payloadLength : view.getUint32(field.boundary_offset, true);
      assert.ok(end >= tail && end <= payloadLength && end - tail <= field.bound);
      const selected = data.slice(contract.fixed_len + tail, contract.fixed_len + end);
      tail = end;
      result[field.name] = field.kind === 'text' ? dec.decode(selected) : selected;
    } else if (field.kind === 'u64') result[field.name] = view.getBigUint64(offset, true);
    else if (field.kind === 'u32') result[field.name] = view.getUint32(offset, true);
    else if (field.kind === 'u8') result[field.name] = view.getUint8(offset);
    else if (field.kind === 'bool') {const item = view.getUint8(offset); assert.ok(item <= 1); result[field.name] = item === 1;}
    else result[field.name] = data.slice(offset, offset + width(field));
  }
  assert.equal(tail, payloadLength, 'Unexpected trailing Tripwire response bytes');
  return result;
}
