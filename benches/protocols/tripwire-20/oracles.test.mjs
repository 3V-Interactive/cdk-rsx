import assert from 'node:assert/strict';
import test from 'node:test';
import {BOUNDARIES, ROW_COUNTS, fnv, normalizeRecordPrototypes, packedRows, rowEntries, rowScenario, scenario, u64, validateResponse} from './oracles.mjs';
import {measurementSchedule} from './run.mjs';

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

test('row matrix covers all count limits and full-width values with exact independent totals',()=>{
  const hashes=new Set();
  for(const count of ROW_COUNTS) for(let repetition=0;repetition<BOUNDARIES.length;repetition++) {
    const test=rowScenario('case13',count,repetition),view=new DataView(test.input.rows.buffer);
    let total=0n;
    for(let index=0;index<count;index++) {
      const entry=test.tripwireInput.rows[index];
      for(const [field,key] of ['id','amount','sequence','flags'].entries()) assert.equal(entry[key],view.getBigUint64(index*32+field*8,true));
      total=u64(total+view.getBigUint64(index*32+8,true));
    }
    assert.equal(test.expected.extra,total); assert.equal(test.expected.checksum,fnv(test.input.rows,BOUNDARIES[repetition]));
    assert.equal(rowScenario('case14',count,repetition).expected.accepted,count<=1024);
    validateResponse(test,test.expected);
    if(count===512) hashes.add(test.expected.checksum.toString());
  }
  assert.equal(hashes.size,9);
});

test('matrix schedule records all smoke and row calls after only the common startup',()=>{
  const ordinary=measurementSchedule(),matrix=measurementSchedule(true);
  assert.equal(ordinary.length,180); assert.equal(ordinary.filter(row=>row.phase==='initial-suite').length,20);
  assert.equal(ordinary.filter(row=>row.phase==='steady').length,160);
  assert.equal(matrix.length,110); assert.equal(matrix.filter(row=>row.phase==='smoke').length,20);
  const rows=matrix.filter(row=>row.phase==='row-matrix'); assert.equal(rows.length,90);
  for(const index of [12,13]) for(const count of ROW_COUNTS) assert.deepEqual(rows.filter(row=>row.caseIndex===index&&row.rowCount===count).map(row=>row.repetition),[0,1,2,3,4,5,6,7,8]);
});
