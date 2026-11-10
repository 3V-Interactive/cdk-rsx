import {test} from 'node:test';
import assert from 'node:assert/strict';
import {Oracle,checkDifference,checkGraphCandidate,matrix,selfTest} from './oracles.mjs';
test('independent hash, set, weighted, sampling and graph models',()=>{assert.equal(selfTest().status,'PASS');});
test('all thirteen actual collection families have bounded scenarios',()=>{
  const rows=matrix();assert.equal(rows.length,32);assert.equal(new Set(rows.map(x=>x.kind)).size,13);
  assert.ok(rows.every(x=>x.count>=1&&x.count<=32));
});
test('graph sampling never interprets inconclusive as empty',()=>{
  assert.deepEqual(checkGraphCandidate({found:0,checksum:0n},7n,{extra:true}),{inconclusive:true});
  assert.throws(()=>checkGraphCandidate({found:1,checksum:7n},7n));
});
test('weighted truth and exact sample model respond to one fresh immutable ID',()=>{
  const base=new Oracle(),changed=new Oracle({extra:true});assert.equal(changed.indices.length,base.indices.length+1);
  assert.ok(changed.weight>base.weight);for(let i=0;i<64;i++)assert.ok(changed.omni(i).truth>=base.omni(i).truth);
  assert.throws(()=>checkDifference([{id:0n,sign:1n}]));
});
