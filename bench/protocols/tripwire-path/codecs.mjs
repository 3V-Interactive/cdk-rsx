import assert from 'node:assert/strict';
import {tripwireContract, encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';
export {encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';
export const METHODS = Object.freeze(['compute', 'reject', 'prefix16']);
export function layoutContracts(manifest) {
  assert.equal(manifest.format, 'tripwire-path-layout-v1');
  assert.deepEqual(manifest.methods, METHODS);
  const result = {};
  for (const direction of ['request','response']) {
    result[direction] = tripwireContract(manifest[direction]);
  }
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
