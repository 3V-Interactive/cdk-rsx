import assert from 'node:assert/strict';
import test from 'node:test';
import {matrix,options,selectedRows,blockedRows,PROXIMITY_PROGRAMS} from './matrix.mjs';
import {visible,proximity} from './oracle.mjs';
import {primaryArgs} from '../private-proximity/run.mjs';
test('expanded matrix retains six LOS/control IDs and appends three proximity circuits',()=>{
  const rows=matrix();assert.equal(rows.length,135);assert.equal(new Set(rows.map(r=>r.label)).size,135);
  assert.deepEqual([...new Set(rows.map(r=>r.batch))],[1,10,100]);
  assert.equal(selectedRows(options(['--cases','los64.garble'])).length,3);
  assert.equal(matrix([1000]).length,45);
  assert.deepEqual([...new Map(rows.map(r=>[r.program,r.program_id])).entries()],
    [['los0',0],['los4',1],['los16',2],['los64',3],['equality8',4],['selector256',5],['proximity1',6],['proximity2',7],['proximity4',8]]);
});
test('proximity entry selects actual N1/100 at every stage and the shared Equality8 comparator',()=>{
  const rows=selectedRows(options(primaryArgs([])));
  assert.equal(rows.length,40);
  assert.deepEqual([...new Set(rows.map(r=>r.batch))],[1,100]);
  assert.deepEqual(new Set(rows.map(r=>r.program)),new Set(PROXIMITY_PROGRAMS));
  for(const name of PROXIMITY_PROGRAMS){
    assert.equal(rows.filter(r=>r.program===name).length,10);
    assert.equal(new Set(rows.filter(r=>r.program===name).map(r=>r.stage)).size,5);
  }
  assert.equal(rows.filter(r=>r.scenario==='private-proximity-circuit-only').length,30);
  assert.deepEqual(selectedRows(options(primaryArgs(['--cases','proximity4.evaluate','--batches','100']))).map(r=>r.label),['proximity4-evaluate-n100']);
});
test('ordinary geometry includes endpoint touches and all position bytes',()=>{
  assert.equal(visible([],0,255),true);assert.equal(visible([[1,0,1,2]],0,1),false);
  assert.equal(visible([[1,1,1,2]],0,17),false);
  assert.equal(visible([[1,1,1,2]],255,255),true);
  for (let p=0;p<256;p++) assert.equal(visible([[1,1,1,2]],p,p),true);
});
test('proximity oracle uses axiswise signed abs with inclusive radius and no wrap',()=>{
  for(const r of [1,2,4]){
    for(const [alice,bob,answer] of [
      [0,0,true],[255,255,true],[0,255,false],[255,0,false],
      [0,r,true],[0,r+1,false],[0,16*r,true],[0,16*(r+1),false],
      [0,17*r,true],[0,17*(r+1),false],
      [255,255-r,true],[255,254-r,false],
      [255,255-16*r,true],[255,255-16*(r+1),false],
      [15,16,false],[16,15,false],
    ]){
      assert.equal(proximity(alice,bob,r),answer,`${alice},${bob},R${r}`);
      assert.equal(proximity(bob,alice,r),answer,`swapped ${alice},${bob},R${r}`);
    }
  }
});
test('OT remains unmeasured while declared and live counts differ',()=>{
  const rows=blockedRows([{name:'los0',bob_bits:8,live_bob_bits:0}],[100]);
  assert.equal(rows.length,2);assert.equal(rows[0].logical_ot_count,0);
  assert.equal(rows[0].actual_ot_cost,null);assert.equal(rows[0].base_ot_count,null);
});
