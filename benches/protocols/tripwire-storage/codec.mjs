import assert from 'node:assert/strict';
import {tripwireContract, encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';

export function parseLayout(value) {
  assert.equal(value.format, 'tripwire-storage-layout-v1');
  const request = tripwireContract(value.request), response = tripwireContract(value.response);
  assert.deepEqual(request.fields.map(field => [field.name, field.kind]), [['request_id', 'u64'], ['user_id', 'u64'], ['body', 'bytes']]);
  assert.deepEqual(response.fields.map(field => [field.name, field.kind]), [['accepted', 'bool'], ['request_id', 'u64'], ['len', 'u64']]);
  return {request, response};
}

export function encodeUpload(layout, input) {
  return encodeTripwire(layout.request, input);
}

export function decodeAck(layout, raw) {
  return decodeTripwire(layout.response, raw);
}

export function pattern(length, seed) {
  return Uint8Array.from({length}, (_, index) => (index * 17 + (index >> 8) * 29 + 3 + seed) & 255);
}
