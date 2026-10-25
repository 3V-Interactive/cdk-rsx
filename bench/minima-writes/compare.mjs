#!/usr/bin/env node
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {resolve} from 'node:path';
import {BUSINESS_FIELDS,checkReplyFields} from './oracles.mjs';
const json=(_,x)=>typeof x==='bigint'?x.toString():x;
export function compare(before,after){
  assert.equal(before.status,'PASS');assert.equal(after.status,'PASS');assert.equal(before.samples,32);assert.equal(after.samples,32);
  assert.equal(before.rows.length,after.rows.length);
  const rows=before.rows.map((b,i)=>{
    const a=after.rows[i];for(const k of ['label','family','kind','mode','count','samples'])assert.equal(a[k],b[k]);
    assert.deepEqual(a.starts,b.starts);assert.equal(a.replies.length,32);assert.equal(b.replies.length,32);
    for(let j=0;j<32;j++){
      checkReplyFields(a.replies[j]);checkReplyFields(b.replies[j]);
      for(const key of BUSINESS_FIELDS)assert.equal(a.replies[j][key],b.replies[j][key],`${a.label} sample ${j}: business output ${key}`);
    }
    const metrics={};
    for(const key of ['instructions','bodyCounter0','heapPageFees','accessedHeapRegions','dirtyHeapRegions','work','reservedBlocks','committedInstructions','abortedInstructions','committedHeapPageFees','abortedHeapPageFees','attemptCounts']){
      const av=BigInt(a[key].total),bv=BigInt(b[key].total);
      metrics[key]={before:b[key],after:a[key],deltaTotal:(av-bv).toString(),percent:bv===0n?null:100*Number(av-bv)/Number(bv)};
    }
    return {label:a.label,family:a.family,kind:a.kind,mode:a.mode,count:a.count,metrics};
  });
  return {status:'PASS',rows,beforeArtifact:before.artifacts.normal,afterArtifact:after.artifacts.normal,
    scope:'Exact same inputs and all known business output fields required; unknown fields reject. Logical-call instruction/page counters include every attempt. Committed memory ranges are mandatory; discarded unavailable ranges remain explicit. Work, owner reservations and physical attempt counts can differ. Temporary lifecycle metrics do not isolate one mutation API. Source/build qualification remains in the referenced canonical artifacts.'};
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
  const [before,after,out]=process.argv.slice(2);assert.ok(before&&after&&out,'compare.mjs BEFORE_RESULT AFTER_RESULT NEW_OUTPUT');
  const result=compare(JSON.parse(await readFile(before,'utf8')),JSON.parse(await readFile(after,'utf8')));await writeFile(out,JSON.stringify(result,json,2)+'\n',{flag:'wx'});
  console.log(JSON.stringify({status:result.status,rows:result.rows.length}));
}
