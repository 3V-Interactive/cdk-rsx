import assert from 'node:assert/strict';
import test from 'node:test';
import {blockedRows,csv,matrix,median,options,p95,xofCohorts,secretBatchCohorts,rowProfile,GAME_PROFILES,SUITE} from './matrix.mjs';
test('requested primitive, PRG and equality populations are actual rows',()=>{
  const rows=matrix();assert.equal(rows.length,91);
  for (const id of ['xor','gf-double','aes-setup','aes-block','gate-hash','and-garble','and-evaluate',
    'prg-init','prg-session-init','prg-session-stream','prg-secret32']) {
    assert.deepEqual(rows.filter(row=>row.case_id===id).map(row=>row.batch),[1,100,1000]);
  }
  assert.deepEqual(rows.filter(row=>row.case_id==='prg-fill').map(row=>row.prg_bytes),[16,128,1024,65536,1048576]);
  for (const stage of ['garble','evaluate']) assert.deepEqual(rows.filter(row=>row.case_id===`eq8-${stage}-gate-only`).map(row=>row.batch),[1,10,100,1000]);
});
test('different application PRGs never claim the frozen GC suite identity',()=>{
  for (const profile of GAME_PROFILES) {
    const rows=matrix().filter(row=>row.profile_id===profile);assert.equal(rows.length,11);
    for (const row of rows) {assert.equal(rowProfile(row).suite_id,null);assert.equal(rowProfile(row).profile_id,profile);assert.equal(rowProfile(row).gc_suite_compatible,false)}
  }
  assert.equal(rowProfile({case_id:'gate-hash'}).suite_id,SUITE);
  for (const row of matrix().filter(row=>row.scenario==='aes128-general-key')) assert.ok([1,2,4].includes(row.blocks_per_invocation));
});
test('bytewise XOF cohorts preserve every case under the encoded output cap',()=>{
  const cases=Array.from({length:64},(_,i)=>({output_len:[0,1,257,4097][i%4]}));
  const cohorts=xofCohorts(cases);assert.ok(cohorts.length>1);
  assert.deepEqual(cohorts.flat().map(entry=>entry.index),Array.from({length:64},(_,i)=>i));
  for (const cohort of cohorts) {
    assert.ok(cohort.length<=64);assert.ok(cohort.reduce((sum,item)=>sum+item.record.output_len,0)<=24*1024);
  }
});
test('missing OT and protocol contexts remain explicit planned rows',()=>{
  const rows=blockedRows();assert.equal(rows.length,52);
  for (const party of ['Alice','Bob']) for (const count of [8,80,800,8000]) for (const scenario of ['cold','warm','preprocessed']) {
    assert.ok(rows.some(row=>row.party===party&&row.logical_ot_count===count&&row.scenario===scenario&&row.stage==='chosen-ot'));
    assert.ok(rows.some(row=>row.party===party&&row.logical_ot_count===count&&row.scenario===scenario&&row.stage==='full-protocol'));
  }
});
test('instrumented images cannot become primary runs',()=>{
  assert.throws(()=>options(['--instrumented']),/correctness-only/);
  assert.equal(options(['--correctness-only','--instrumented']).instrumented,true);
  assert.throws(()=>options(['--samples','1']),/2 or3/);
});
test('cost aggregation preserves large counters and CSV null measurements',()=>{
  assert.equal(median(['9007199254740993','9007199254740995']),'9007199254740994');
  assert.equal(p95(['1','8','3']),'8');
  const text=csv([{benchmark:'blocked,"OT"',raw_cost:null,sent_payload_bytes:null}]);
  assert.ok(text.includes('"blocked,""OT"""'));
  assert.ok(!text.includes('null'));assert.ok(!text.includes('undefined'));
  const nested=csv([{benchmark:'measured',samples:[{checksum:9007199254740993n}]}]);
  assert.ok(nested.includes('9007199254740993'));
});

test('independent-secret batches append nine rows without changing prior labels',()=>{
  const rows=matrix(),added=rows.slice(79,88);
  assert.equal(added.length,9);
  assert.deepEqual(added.map(row=>row.label),Array.from({length:9},(_,i)=>`g${String(i+79).padStart(3,'0')}`));
  for (const profile of GAME_PROFILES) {
    assert.deepEqual(added.filter(row=>row.case_id===`${profile}.batch-secret32`).map(row=>row.batch),[1,100,1000]);
  }
  assert.equal(rows[78].case_id,'aes32-four');assert.equal(rows[78].batch,1000);
});
test('secret-batch cohorts bound bytes and count without losing partial tails',()=>{
  const cases=Array.from({length:67},(_,i)=>({count:[0,1,2,3,4,5,128][i%7]}));
  const cohorts=secretBatchCohorts(cases);
  assert.ok(cohorts.length>1);
  assert.deepEqual(cohorts.flat().map(item=>item.index),cases.map((_,i)=>i));
  for (const cohort of cohorts) {
    assert.ok(cohort.length<=64);
    assert.ok(cohort.reduce((sum,item)=>sum+item.record.count*32,0)<=24*1024);
  }
  assert.throws(()=>secretBatchCohorts([{count:129}]));
  assert.throws(()=>secretBatchCohorts([{count:-1}]));
});

test('frozen BLAKE3 GC batch secrets append only g088..g090',()=>{
  const rows=matrix(),added=rows.slice(88);
  assert.equal(added.length,3);
  assert.deepEqual(added.map(row=>row.label),['g088','g089','g090']);
  assert.deepEqual(added.map(row=>row.batch),[1,100,1000]);
  for (const row of added) {
    assert.equal(row.case_id,'prg-batch-secret32');
    assert.equal(rowProfile(row).suite_id,SUITE);
    assert.equal(rowProfile(row).profile_id,SUITE);
    assert.equal(rowProfile(row).gc_suite_compatible,true);
    assert.equal(row.profile_id,undefined);
  }
});
