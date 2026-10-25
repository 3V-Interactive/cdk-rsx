import assert from 'node:assert/strict';
import test from 'node:test';
import {summarizeTrace} from '../minima/measurement.mjs';
import {logicalExecutions} from './executions.mjs';
const HASH='a'.repeat(64);
function entry(sequence,logical,{aborted=false,memory=true,instructions='200000',pages='160000'}={}) {
  return {sequence_number:String(sequence),api_type:'update',function:'canister_update exercise',module_hash:HASH,module_hash_kind:'installed_uncompressed_sha256',detail_truncated:false,
    instructions,page_access_instructions:pages,accessed_pages:memory?[['1','2']]:[],dirty_pages:memory?[['1','2']]:[],outcome:aborted?'aborted':'reply',
    attempt:{attempt_id:String(sequence),status:aborted?'aborted':'completed',instructions_available:true,memory_details_available:memory,slice_details_truncated:false,slice_count:'1',total_round_instructions:instructions,slices:[{slice_index:'0',instructions,event:aborted?'paused_instruction_budget':'finished'}]},
    disposition:{logical_execution_id:String(logical),state:aborted?'discarded':'committed'}};
}
function measurement(entries) {
  const trace={format_version:2,wasm_page_size:'65536',executions:entries,logical_executions:Object.fromEntries(entries.map(e=>[e.disposition.logical_execution_id,{kind:'ingress'}])),
    dropped_executions:'0',dropped_instructions:'0',dropped_instructions_incomplete:false,truncated:false};
  return {trace,summary:summarizeTrace(trace,{expectedCalls:32})};
}
const clean=()=>Array.from({length:32},(_,i)=>entry(i+1,i+1));
const analyze=x=>logicalExecutions(x,{method:'exercise',calls:32,moduleHash:HASH});
test('32 fresh ingresses retain complete call accounting',()=>{
  const result=analyze(measurement(clean()));assert.equal(result.perCall.length,32);assert.equal(result.attemptAccounting.physicalAttempts,32);assert.equal(result.attemptAccounting.totalInstructions,6400000n);assert.equal(result.attemptAccounting.abortedAttempts,0);
});
test('discarded attempt costs belong to its original successful logical call',()=>{
  const entries=clean();entries.splice(7,0,entry(7.5,8,{aborted:true,memory:false,instructions:'100000',pages:'80000'}));entries.forEach((e,i)=>{e.sequence_number=String(i+1);e.attempt.attempt_id=String(i+1)});
  const result=analyze(measurement(entries));assert.equal(result.perCall[7].instructions,300000n);assert.equal(result.perCall[7].heapPageFees,240000n);
  assert.equal(result.attemptAccounting.totalInstructions,6500000n);assert.equal(result.attemptAccounting.abortedMemoryDetailsUnavailable,1);
  assert.equal(result.attemptAccounting.aborted[0].accessedHeapRegions,null);assert.equal(result.perCall[7].accessedHeapRegions,1n);
});
test('missing committed memory details cannot be hidden by a successful reply',()=>{
  const entries=clean();entries[17].attempt.memory_details_available=false;assert.throws(()=>analyze(measurement(entries)),/committed memory ranges/);
});
test('orphan retries, duplicate replies and unexpected dispositions reject',()=>{
  const orphan=clean();orphan[31]=entry(32,32,{aborted:true,memory:false});assert.throws(()=>analyze(measurement(orphan)),/committed reply/);
  const duplicate=clean();duplicate[17].disposition.logical_execution_id='17';assert.throws(()=>analyze(measurement(duplicate)));
  const failed=clean();failed[17].attempt.status='failed';assert.throws(()=>analyze(measurement(failed)),/explicit discarded retries/);
});
