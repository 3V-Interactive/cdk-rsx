import assert from 'node:assert/strict';
import test from 'node:test';
import {SAMPLES,FAMILIES,STARTS,check,expected,matrix,selfTest} from './oracles.mjs';
import {compare} from './compare.mjs';
test('all families have unique explicit complete-write cases',()=>{
  assert.equal(selfTest().status,'PASS');assert.equal(FAMILIES.length,26);assert.equal(STARTS.length,SAMPLES);
  const rows=matrix();assert.equal(rows.length,156);for(const family of FAMILIES)assert.deepEqual(new Set(rows.filter(x=>x.family===family).map(x=>x.count)),new Set([1,32,256,1024]));
  for(const kind of [2,15,23])assert.deepEqual(new Set(rows.filter(x=>x.kind===kind&&x.mode===1).map(x=>x.count)),new Set([1,32,256,1024]));
});
test('DDS weighted rank truth bounds reject distorted quantiles',()=>{
  const row=matrix([1]).find(x=>x.kind===20),start=17n;
  const reply={...expected(row,start),body_instructions:1n,reserved_blocks:1n,work:0n,estimate:17};
  check(reply,row,start);assert.throws(()=>check({...reply,estimate:34},row,start));
});
test('matched comparison rejects semantic drift and permits changed physical work',()=>{
  const metric={total:'32',mean:'1',samples:32};
  const row={label:'case',family:'FixedVec',kind:0,mode:0,count:1,samples:32,starts:STARTS.map(String),replies:Array.from({length:32},()=>({checksum:'36',items:1,verified:1,estimate:0,work:'0',reserved_blocks:'1',body_instructions:'1'})),...Object.fromEntries(['instructions','bodyCounter0','heapPageFees','accessedHeapRegions','dirtyHeapRegions','work','reservedBlocks','committedInstructions','abortedInstructions','committedHeapPageFees','abortedHeapPageFees','attemptCounts'].map(k=>[k,{...metric}]))};
  const before={status:'PASS',samples:32,rows:[row],artifacts:{normal:{wasmSha256:'before'}}};
  const after=structuredClone(before);after.artifacts.normal.wasmSha256='after';after.rows[0].instructions.total='16';after.rows[0].work.total='64';
  assert.equal(compare(before,after).rows[0].metrics.instructions.percent,-50);
  after.rows[0].replies[17].checksum='37';assert.throws(()=>compare(before,after));
  after.rows[0].replies[17].checksum='36';after.rows[0].replies[17].unknown='1';assert.throws(()=>compare(before,after));
});
test('oracle rejects lost business work and empty reservations',()=>{
  const row=matrix([32])[0],start=17n,model=expected(row,start);
  const reply={...model,body_instructions:1n,reserved_blocks:1n,work:0n,estimate:0};
  check(reply,row,start);assert.throws(()=>check({...reply,checksum:reply.checksum+1n},row,start));
  assert.throws(()=>check({...reply,verified:31n},row,start));assert.throws(()=>check({...reply,reserved_blocks:0n},row,start));
});

test('explicit modes support equivalent scalar and new bulk fixture cohorts',()=>{
  const defaults=matrix();assert.equal(defaults.length,156);
  const slots=matrix(undefined,[0,1]).filter(x=>x.family==='SlotArena');assert.equal(slots.length,8);
  assert.deepEqual(new Set(slots.map(x=>x.mode)),new Set([0,1]));
  for(const bad of [[],[0,0],[2],[-1],[NaN]])assert.throws(()=>matrix(undefined,bad));
});
