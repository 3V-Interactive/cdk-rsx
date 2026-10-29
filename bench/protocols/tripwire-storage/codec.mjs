import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

function contract(record) {
  const value = JSON.parse(record.descriptor), schema = Uint8Array.from(record.schema);
  assert.equal(value.format, 'tripwire-1');
  assert.ok(value.header_len >= 24 && value.header_len <= 2048);
  assert.deepEqual(schema, new Uint8Array(createHash('sha256').update('cdk-rsx-tripwire-message-v1\0').update(record.descriptor).digest().subarray(0, 16)));
  return {...value, schema};
}

export function parseLayout(value) {
  assert.equal(value.format, 'tripwire-storage-layout-v1');
  const request = contract(value.request), response = contract(value.response);
  assert.deepEqual(request.fields.map(field => [field.name, field.kind]), [['request_id', 'u64'], ['user_id', 'u64'], ['body', 'bytes']]);
  assert.deepEqual(response.fields.map(field => [field.name, field.kind]), [['accepted', 'bool'], ['request_id', 'u64'], ['len', 'u64']]);
  return {request, response};
}

export function encodeUpload(layout, input) {
  const selected = layout.request, body = input.body, output = new Uint8Array(selected.header_len + body.length);
  const view = new DataView(output.buffer);
  output.set([84, 80, 87, 49]); view.setUint32(4, selected.header_len, true); output.set(selected.schema, 8);
  for (const field of selected.fields) {
    assert.ok(field.offset >= 24 && field.offset + 8 <= selected.header_len);
    if (field.kind === 'u64') view.setBigUint64(field.offset, input[field.name], true);
    else {
      assert.ok(body.length <= field.bound);
      view.setUint32(field.offset, selected.header_len, true);
      view.setUint32(field.offset + 4, body.length, true);
      output.set(body, selected.header_len);
    }
  }
  assert.ok(output.length <= 2 * 1024 * 1024);
  return output;
}

export function decodeAck(layout, raw) {
  const selected = layout.response, bytes = new Uint8Array(raw), view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  assert.equal(bytes.length, selected.header_len);
  assert.deepEqual(Array.from(bytes.subarray(0, 4)), [84, 80, 87, 49]);
  assert.equal(view.getUint32(4, true), selected.header_len);
  assert.deepEqual(bytes.subarray(8, 24), selected.schema);
  return Object.fromEntries(selected.fields.map(field => {
    assert.ok(field.offset >= 24 && field.offset + (field.kind === 'bool' ? 1 : 8) <= selected.header_len);
    if (field.kind === 'bool') {const value = view.getUint8(field.offset); assert.ok(value <= 1); return [field.name, value === 1];}
    return [field.name, view.getBigUint64(field.offset, true)];
  }));
}

export function pattern(length, seed) {
  return Uint8Array.from({length}, (_, index) => (index * 17 + (index >> 8) * 29 + 3 + seed) & 255);
}
