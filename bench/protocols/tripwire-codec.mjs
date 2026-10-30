import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

const enc = new TextEncoder(), dec = new TextDecoder('utf-8', {fatal: true});
const DOMAIN = 'cdk-rsx-tripwire-compact-message-v1\0', U32_MAX = 0xffff_ffff;
const compiled = new WeakMap();
const variable = field => ['text', 'bytes', 'nested', 'list'].includes(field.kind);
const hash = bytes => createHash('sha256').update(DOMAIN).update(bytes).digest().subarray(0, 16);
const bounded = (value, maximum = U32_MAX) => Number.isInteger(value) && value >= 0 && value <= maximum;
function bytes(value) {
  if (value instanceof Uint8Array) return value;
  assert.ok(Array.isArray(value) && value.every(byte => bounded(byte, 255)), 'Expected byte values');
  return Uint8Array.from(value);
}
function scalar(field) {
  if (field.kind === 'bool') return {width: 1, boolean: true};
  const integer = /^([ui])(8|16|32|64|128)$/.exec(field.kind);
  if (integer) return {width: Number(integer[2]) / 8, signed: integer[1] === 'i', integer: true};
  assert.match(field.kind, /^\[u8;\d+\]$/);
  const width = Number(field.kind.slice(4, -1));
  assert.ok(bounded(width, 2048));
  return {width, array: true};
}
function listSchema(maximum, item) {
  const input = Buffer.alloc(36);
  input.write('tripwire-list-1\0'); input.writeUInt32LE(maximum, 16);
  if (item !== null) Buffer.from(item, 'hex').copy(input, 20);
  return hash(input).toString('hex');
}

/** Bind only frozen native descriptors; schema references are never wire bytes. */
export function tripwireContract(record, schemas = {}) {
  const cache = new Map(), visiting = new Set();
  function build(selected, expected) {
    const schema = bytes(selected.schema);
    assert.equal(schema.length, 16);
    const identity = Buffer.from(schema).toString('hex');
    if (expected !== undefined) assert.equal(identity, expected, 'Native child schema key mismatch');
    assert.ok(Buffer.from(schema).equals(hash(selected.descriptor)), 'Native descriptor/schema identity mismatch');
    if (cache.has(identity)) return cache.get(identity);
    assert.ok(!visiting.has(identity), 'Cyclic native schema references'); visiting.add(identity);
    const contract = JSON.parse(selected.descriptor), fields = [];
    assert.equal(contract.format, 'tripwire-compact-1');
    assert.ok(bounded(contract.fixed_len, 2048));
    assert.ok(Array.isArray(contract.fields));
    assert.equal(new Set(contract.fields.map(field => field.name)).size, contract.fields.length);
    let offset = 0, remaining = contract.fields.filter(variable).length;
    let maximum = contract.fixed_len, fixed = contract.fixed_len;
    const child = identity => {
      assert.match(identity, /^[0-9a-f]{32}$/);
      const value = schemas instanceof Map ? schemas.get(identity) : schemas[identity];
      assert.ok(value, `Missing native child descriptor ${identity}`);
      return build(value, identity);
    };
    for (const field of contract.fields) {
      assert.equal(typeof field.name, 'string');
      const info = {field};
      if (variable(field)) {
        assert.ok(bounded(field.bound)); assert.ok(!Object.hasOwn(field, 'offset'));
        remaining--; assert.equal(field.boundary_offset, remaining === 0 ? null : offset);
        if (remaining !== 0) offset += 4;
        let width = null;
        if (field.kind === 'nested') {
          info.child = child(field.schema);
          const nested = compiled.get(info.child);
          assert.ok(field.bound <= nested.maximum);
          width = nested.fixed;
          if (width !== null) assert.ok(width <= field.bound);
        } else if (field.kind === 'list') {
          assert.ok(bounded(field.max_count));
          if (field.max_count === 0) {
            assert.equal(field.item_schema, null); assert.equal(field.item_fixed_len, null);
          } else {
            info.child = child(field.item_schema);
            assert.equal(field.item_fixed_len, compiled.get(info.child).fixed, 'Native child stride differs from its complete encoded width');
          }
          assert.equal(field.schema, listSchema(field.max_count, field.max_count === 0 ? null : field.item_schema));
          const item = info.child && compiled.get(info.child);
          const directory = field.max_count === 0 || field.item_fixed_len !== null ? 0 : 4 * (field.max_count - 1);
          const expectedBound = Math.min(U32_MAX, 4 + directory + (item ? item.maximum * field.max_count : 0));
          assert.equal(field.bound, expectedBound);
          if (field.max_count === 0 || field.item_fixed_len === 0) width = 4;
        } else if (field.bound === 0) width = 0;
        maximum = Math.min(U32_MAX, maximum + field.bound);
        fixed = fixed === null || width === null || fixed + width > U32_MAX ? null : fixed + width;
      } else {
        info.scalar = scalar(field);
        assert.ok(!Object.hasOwn(field, 'boundary_offset')); assert.equal(field.offset, offset);
        offset += info.scalar.width;
      }
      fields.push(info); Object.freeze(field);
    }
    assert.equal(offset, contract.fixed_len);
    Object.freeze(contract.fields); Object.freeze(contract);
    compiled.set(contract, {fields, maximum, fixed}); cache.set(identity, contract); visiting.delete(identity);
    return contract;
  }
  return build(record);
}
function info(contract) {
  const value = compiled.get(contract); assert.ok(value, 'Bind the native contract before use'); return value;
}
function integerValue(value, shape) {
  if (shape.width <= 4) {assert.ok(Number.isSafeInteger(value)); value = BigInt(value);}
  else assert.equal(typeof value, 'bigint');
  const bits = BigInt(shape.width * 8), minimum = shape.signed ? -(1n << (bits - 1n)) : 0n;
  const maximum = shape.signed ? (1n << (bits - 1n)) - 1n : (1n << bits) - 1n;
  assert.ok(value >= minimum && value <= maximum, 'Integer outside its compiled domain');
  return BigInt.asUintN(Number(bits), value);
}
function plan(contract, value) {
  const metadata = info(contract), parts = [];
  assert.deepEqual(Object.keys(value).sort(), contract.fields.map(field => field.name).sort());
  let length = contract.fixed_len;
  for (const item of metadata.fields) {
    const {field} = item, selected = value[field.name]; let payload;
    if (item.scalar) {
      if (item.scalar.boolean) {assert.equal(typeof selected, 'boolean'); payload = Number(selected);}
      else if (item.scalar.array) {payload = bytes(selected); assert.equal(payload.length, item.scalar.width);}
      else payload = integerValue(selected, item.scalar);
      parts.push({item, payload}); continue;
    }
    if (field.kind === 'text') {assert.equal(typeof selected, 'string'); payload = enc.encode(selected);}
    else if (field.kind === 'bytes') payload = bytes(selected);
    else if (field.kind === 'nested') payload = plan(item.child, selected);
    else {
      assert.ok(Array.isArray(selected)); assert.ok(selected.length <= field.max_count);
      const children = Array.from({length: selected.length}, (_, index) => plan(item.child, selected[index]));
      payload = {children, length: 4 + (field.item_fixed_len === null ? Math.max(0, children.length - 1) * 4 : 0)
        + children.reduce((total, child) => total + child.length, 0)};
    }
    assert.ok(payload.length <= field.bound);
    length += payload.length; parts.push({item, payload});
  }
  assert.ok(length <= 2 * 1024 * 1024);
  return {contract, parts, length};
}
function write(planned, output) {
  const view = new DataView(output.buffer, output.byteOffset, output.byteLength);
  let tail = planned.contract.fixed_len;
  for (const {item, payload} of planned.parts) {
    const {field} = item;
    if (item.scalar) {
      if (item.scalar.array) output.set(payload, field.offset);
      else if (item.scalar.boolean) view.setUint8(field.offset, payload);
      else {let value = payload; for (let i = 0; i < item.scalar.width; i++) {output[field.offset + i] = Number(value & 255n); value >>= 8n;}}
      continue;
    }
    const destination = output.subarray(tail, tail + payload.length);
    if (field.kind === 'bytes' || field.kind === 'text') destination.set(payload);
    else if (field.kind === 'nested') write(payload, destination);
    else {
      const count = payload.children.length, header = new DataView(destination.buffer, destination.byteOffset, destination.byteLength);
      header.setUint32(0, count, true);
      const directory = field.item_fixed_len === null ? Math.max(0, count - 1) * 4 : 0;
      let end = 0;
      for (const [index, child] of payload.children.entries()) {
        write(child, destination.subarray(4 + directory + end, 4 + directory + end + child.length));
        end += child.length;
        if (field.item_fixed_len === null && index + 1 < count) header.setUint32(4 + index * 4, end, true);
      }
    }
    tail += payload.length;
    if (field.boundary_offset !== null) view.setUint32(field.boundary_offset, tail - planned.contract.fixed_len, true);
  }
  assert.equal(tail, output.length);
}
/** Preflight all arguments, then write typed children into one final output. */
export function encodeTripwire(contract, value) {
  const selected = plan(contract, value), output = new Uint8Array(selected.length);
  write(selected, output); return output;
}
function decodeList(item, data) {
  const {field} = item;
  assert.ok(data.length >= 4);
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength), count = view.getUint32(0, true);
  assert.ok(count <= field.max_count);
  if (count === 0) {assert.equal(data.length, 4); return [];}
  const fixed = field.item_fixed_len;
  if (fixed !== null) {
    assert.equal(data.length, 4 + count * fixed);
    return Array.from({length: count}, (_, index) => decodeTripwire(item.child, data.subarray(4 + index * fixed, 4 + (index + 1) * fixed)));
  }
  const start = 4 + (count - 1) * 4; assert.ok(start <= data.length);
  const maximum = info(item.child).maximum, ranges = []; let previous = 0;
  for (let index = 0; index < count; index++) {
    const end = index + 1 === count ? data.length - start : view.getUint32(4 + index * 4, true);
    assert.ok(end >= previous && end <= data.length - start && end - previous <= maximum);
    ranges.push([start + previous, start + end]); previous = end;
  }
  return ranges.map(([start, end]) => decodeTripwire(item.child, data.subarray(start, end)));
}
export function decodeTripwire(contract, raw) {
  const metadata = info(contract), data = bytes(raw), result = [];
  assert.ok(data.length >= contract.fixed_len && data.length <= 2 * 1024 * 1024);
  if (metadata.fixed !== null) assert.equal(data.length, metadata.fixed);
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength); let tail = 0;
  for (const item of metadata.fields) {
    const {field} = item; let value;
    if (!item.scalar) {
      const end = field.boundary_offset === null ? data.length - contract.fixed_len : view.getUint32(field.boundary_offset, true);
      assert.ok(end >= tail && end <= data.length - contract.fixed_len && end - tail <= field.bound);
      const selected = data.subarray(contract.fixed_len + tail, contract.fixed_len + end); tail = end;
      value = field.kind === 'bytes' ? new Uint8Array(selected) : field.kind === 'text' ? dec.decode(selected)
        : field.kind === 'nested' ? decodeTripwire(item.child, selected) : decodeList(item, selected);
    } else if (item.scalar.boolean) {value = view.getUint8(field.offset); assert.ok(value <= 1); value = value === 1;}
    else if (item.scalar.array) value = new Uint8Array(data.subarray(field.offset, field.offset + item.scalar.width));
    else {
      value = 0n;
      for (let index = item.scalar.width - 1; index >= 0; index--) value = (value << 8n) | BigInt(data[field.offset + index]);
      if (item.scalar.signed) value = BigInt.asIntN(item.scalar.width * 8, value);
      if (item.scalar.width <= 4) value = Number(value);
    }
    result.push([field.name, value]);
  }
  assert.equal(tail, data.length - contract.fixed_len, 'Unexpected trailing Tripwire response bytes');
  return Object.fromEntries(result);
}
