import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
export const METHODS = Object.freeze(['compute', 'reject', 'prefix16']);
const enc = new TextEncoder(), dec = new TextDecoder('utf-8', {fatal:true});
const bytes = value => value instanceof Uint8Array ? value : Uint8Array.from(value);
export function layoutContracts(manifest) {
  assert.equal(manifest.format, 'tripwire-path-layout-v1');
  assert.deepEqual(manifest.methods, METHODS);
  const result = {};
  for (const direction of ['request','response']) {
    const record = manifest[direction], descriptor = JSON.parse(record.descriptor), schema = bytes(record.schema);
    assert.equal(descriptor.format, 'tripwire-1');
    assert.ok(descriptor.header_len >= 24 && descriptor.header_len <= 2048);
    assert.equal(schema.length, 16);
    const expected = createHash('sha256').update('cdk-rsx-tripwire-message-v1\0').update(record.descriptor).digest().subarray(0,16);
    assert.deepEqual(schema, new Uint8Array(expected));
    result[direction] = {...descriptor, schema};
  }
  return result;
}
function width(field) {
  if (field.kind === 'bool' || field.kind === 'u8') return 1;
  if (field.kind === 'u32') return 4;
  if (field.kind === 'u64' || field.kind === 'text' || field.kind === 'bytes') return 8;
  assert.match(field.kind, /^\[u8;\d+\]$/);
  return Number(field.kind.slice(4, -1));
}
function checkedField(contract, field) {
  assert.ok(Number.isInteger(field.offset) && field.offset >= 24);
  assert.ok(field.offset + width(field) <= contract.header_len);
}
export function encodeTripwire(contract, value) {
  const fields = contract.fields, payloads = new Map(); let length = contract.header_len;
  assert.deepEqual(Object.keys(value).sort(), fields.map(field => field.name).sort());
  for (const field of fields) {
    checkedField(contract, field);
    if (field.kind === 'text' || field.kind === 'bytes') {
      const data = field.kind === 'text' ? enc.encode(value[field.name]) : bytes(value[field.name]);
      assert.ok(data.length <= field.bound); payloads.set(field.name, data); length += data.length;
    }
  }
  assert.ok(length <= 2 * 1024 * 1024);
  const out = new Uint8Array(length), view = new DataView(out.buffer);
  out.set([84, 80, 87, 49]); view.setUint32(4, contract.header_len, true); out.set(contract.schema, 8);
  let tail = contract.header_len;
  for (const field of fields) {
    const offset = field.offset, item = value[field.name];
    if (field.kind === 'text' || field.kind === 'bytes') {const data = payloads.get(field.name); view.setUint32(offset, tail, true); view.setUint32(offset + 4, data.length, true); out.set(data, tail); tail += data.length;}
    else if (field.kind === 'u64') view.setBigUint64(offset, item, true);
    else if (field.kind === 'u32') view.setUint32(offset, item, true);
    else if (field.kind === 'u8') view.setUint8(offset, item);
    else if (field.kind === 'bool') {assert.equal(typeof item, 'boolean'); view.setUint8(offset, Number(item));}
    else {assert.equal(item.length, width(field)); out.set(item, offset);}
  }
  return out;
}
export function decodeTripwire(contract, raw) {
  const data = bytes(raw), view = new DataView(data.buffer, data.byteOffset, data.byteLength), result = {};
  assert.ok(data.length >= contract.header_len); assert.deepEqual(Array.from(data.subarray(0, 4)), [84, 80, 87, 49]);
  assert.equal(view.getUint32(4, true), contract.header_len); assert.deepEqual(data.subarray(8, 24), contract.schema);
  let tail = contract.header_len;
  for (const field of contract.fields) {
    checkedField(contract, field); const offset = field.offset;
    if (field.kind === 'bytes' || field.kind === 'text') {
      const start = view.getUint32(offset, true), length = view.getUint32(offset + 4, true);
      assert.equal(start, tail); assert.ok(length <= field.bound && start + length <= data.length);
      const selected = data.slice(start, start + length); tail += length;
      result[field.name] = field.kind === 'text' ? dec.decode(selected) : selected;
    } else if (field.kind === 'u64') result[field.name] = view.getBigUint64(offset, true);
    else if (field.kind === 'u32') result[field.name] = view.getUint32(offset, true);
    else if (field.kind === 'u8') result[field.name] = view.getUint8(offset);
    else if (field.kind === 'bool') {const item = view.getUint8(offset); assert.ok(item <= 1); result[field.name] = item === 1;}
    else result[field.name] = data.slice(offset, offset + width(field));
  }
  assert.equal(tail, data.length, 'Unexpected trailing Tripwire response bytes');
  return result;
}
export function codecs(iface, manifest, runtime) {
  assert.equal(typeof runtime.createMethodCodec, 'function');
  const methods = new Map(iface.methods.map(method => [method.name,runtime.createMethodCodec(method,iface.types)]));
  const layout = layoutContracts(manifest);
  return {
    wire: {encode:(method,input)=>methods.get(method).encodeRequest([input]), decode:(method,raw)=>methods.get(method).decodeResponse(raw)},
    tripwire: {encode:(_method,input)=>encodeTripwire(layout.request,input), decode:(_method,raw)=>decodeTripwire(layout.response,raw)},
  };
}
