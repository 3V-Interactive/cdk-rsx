import assert from 'node:assert/strict';
import test from 'node:test';
import {matrix,options,selectedRows,blockedRows} from './matrix.mjs';
import {visible} from './oracle.mjs';
test('actual default matrix keeps five independent stages for six static circuits',()=>{
  const rows=matrix();assert.equal(rows.length,90);assert.equal(new Set(rows.map(r=>r.label)).size,90);
  assert.deepEqual([...new Set(rows.map(r=>r.batch))],[1,10,100]);
  assert.equal(selectedRows(options(['--cases','los64.garble'])).length,3);
  assert.equal(matrix([1000]).length,30);
});
test('ordinary geometry includes endpoint touches and all position bytes',()=>{
  assert.equal(visible([],0,255),true);assert.equal(visible([[1,0,1,2]],0,1),false);
  assert.equal(visible([[1,1,1,2]],0,17),false);
  assert.equal(visible([[1,1,1,2]],255,255),true);
  for (let p=0;p<256;p++) assert.equal(visible([[1,1,1,2]],p,p),true);
});
test('OT remains unmeasured while declared and live counts differ',()=>{
  const rows=blockedRows([{name:'los0',bob_bits:8,live_bob_bits:0}],[100]);
  assert.equal(rows.length,2);assert.equal(rows[0].logical_ot_count,0);
  assert.equal(rows[0].actual_ot_cost,null);assert.equal(rows[0].base_ot_count,null);
});
