import assert from 'node:assert/strict';
import test from 'node:test';
import {normalizeRecordPrototypes, packedRows, rowEntries, scenario, validateResponse} from './oracles.mjs';

test('complete null-prototype Ack and Profile replies match their values', () => {
  for (const method of ['case02', 'case11', 'case15']) {
    const sample = scenario(method, 0);
    const actual = Object.assign(Object.create(null), sample.expected);
    validateResponse(sample, actual);
    assert.throws(() => validateResponse(sample, {...actual, unexpected: 1n}));
    const changed = {...actual};
    if (method === 'case02') changed.total++;
    else if (method === 'case11') changed.name += '!';
    else changed.data = changed.data.slice(1);
    assert.throws(() => validateResponse(sample, changed));
  }
});

test('nested records retain all keys, arrays, BigInts and byte values', () => {
  const key = Symbol('extra');
  const actual = Object.assign(Object.create(null), {
    nested: [Object.assign(Object.create(null), {value: 0xffff_ffff_ffff_ffffn})],
    bytes: Buffer.from([0, 127, 255]),
    [key]: 9n,
  });
  Object.defineProperty(actual, 'hidden', {value: 7n});
  assert.deepEqual(normalizeRecordPrototypes(actual), {
    nested: [{value: 0xffff_ffff_ffff_ffffn}], bytes: new Uint8Array([0, 127, 255]), [key]: 9n, hidden: 7n,
  });
  const large = new Uint8Array(1048576);
  const normalized = normalizeRecordPrototypes(large);
  assert.equal(normalized.buffer, large.buffer);
  assert.equal(normalized.byteLength, large.byteLength);
});

test('typed row producer preserves every packed control word and logical scenario',()=>{
  for(const count of [0,1,512,1024,4096]) {
    const entries=rowEntries(count),raw=packedRows(count),view=new DataView(raw.buffer);
    for(const [index,row] of entries.entries()) for(const [field,key] of ['id','amount','sequence','flags'].entries())
      assert.equal(row[key],view.getBigUint64(index*32+field*8,true));
  }
  for(const method of ['case13','case14']) {
    const test=scenario(method,8); assert.equal(test.tripwireInput.rows.length,test.input.count);
    assert.equal(test.tripwireInput.nonce,test.input.nonce); validateResponse(test,test.expected);
  }
});
