import assert from 'node:assert/strict';

/** One submitted ingress may have discarded DTS attempts before its reply.
 * Instructions and recorded page counters include every attempt. Heap ranges
 * used for the 32-call region statistics describe committed attempts only.
 */
export function logicalExecutions(measurement,{method,calls,moduleHash}) {
  const {trace,summary}=measurement;
  assert.equal(summary.instructionTotalsComplete,true,'complete instruction capture');
  assert.equal(summary.groups.query.executions,0);
  assert.equal(summary.groups.inspection.executions,0);
  assert.equal(trace.executions.length,summary.rows.length);
  const rows=new Map(summary.rows.map(row=>[String(row.sequence),row]));
  const groups=[],byLogical=new Map(),sequences=new Set(),attemptIds=new Set(),aborted=[];
  let previous=-1n;
  for(const execution of trace.executions) {
    const sequence=String(execution.sequence_number),attempt=execution.attempt,id=execution.disposition?.logical_execution_id;
    assert.ok(BigInt(sequence)>previous);previous=BigInt(sequence);
    assert.equal(sequences.has(sequence),false);sequences.add(sequence);
    assert.equal(attemptIds.has(attempt.attempt_id),false);attemptIds.add(attempt.attempt_id);
    assert.equal(execution.module_hash,moduleHash);
    assert.equal(execution.module_hash_kind,'installed_uncompressed_sha256');
    assert.equal(execution.function,`canister_update ${method}`);
    assert.equal(execution.api_type,'update');
    assert.equal(attempt.instructions_available,true);
    assert.equal(BigInt(attempt.total_round_instructions),BigInt(execution.instructions));
    assert.ok(BigInt(execution.instructions)>=0n&&BigInt(execution.page_access_instructions)>=0n);
    assert.ok(BigInt(execution.instructions)>=BigInt(execution.page_access_instructions),'recorded page charges are part of complete instructions');
    assert.equal(attempt.slice_details_truncated,false);
    assert.equal(BigInt(attempt.slice_count),BigInt(attempt.slices.length));
    assert.equal(attempt.slices.reduce((sum,slice)=>sum+BigInt(slice.instructions),0n),BigInt(execution.instructions));
    const logical=trace.logical_executions[id];assert.ok(logical);assert.equal(logical.kind,'ingress');
    let group=byLogical.get(id);
    if(!group) {
      assert.ok(groups.length===0||groups.at(-1).committed,'sequential awaited ingresses do not interleave');
      group={logicalExecutionId:id,instructions:0n,heapPageFees:0n,abortedInstructions:0n,abortedHeapPageFees:0n,sequences:[],committed:null};
      byLogical.set(id,group);groups.push(group);
    }
    assert.equal(group,groups.at(-1),'one contiguous attempt trajectory per ingress');
    assert.equal(group.committed,null,'no attempt follows a committed reply');
    group.instructions+=BigInt(execution.instructions);group.heapPageFees+=BigInt(execution.page_access_instructions);group.sequences.push(sequence);
    const row=rows.get(sequence);assert.ok(row);assert.equal(row.category,'replicated');
    if(attempt.status==='completed') {
      assert.equal(execution.disposition.state,'committed');assert.equal(execution.outcome,'reply');
      assert.equal(execution.detail_truncated,false);assert.equal(attempt.memory_details_available,true,'committed memory ranges are mandatory');
      assert.equal(row.memoryAvailable,true);assert.notEqual(row.accessedPages,null);assert.notEqual(row.dirtyPages,null);
      group.committed=row;
    } else {
      assert.equal(attempt.status,'aborted','only explicit discarded retries are admitted');
      assert.equal(execution.disposition.state,'discarded');assert.equal(execution.outcome,'aborted');
      group.abortedInstructions+=BigInt(execution.instructions);group.abortedHeapPageFees+=BigInt(execution.page_access_instructions);
      aborted.push({sequence,logicalExecutionId:id,instructions:execution.instructions,pageAccessInstructions:execution.page_access_instructions,
        memoryDetailsAvailable:row.memoryAvailable,accessedHeapRegions:row.memoryAvailable?row.accessedPages:null,dirtyHeapRegions:row.memoryAvailable?row.dirtyPages:null,
        detailTruncated:execution.detail_truncated,sliceCount:attempt.slice_count,disposition:execution.disposition});
    }
  }
  assert.equal(groups.length,calls,'exact submitted logical calls');
  assert.ok(groups.every(group=>group.committed),'every submitted ingress has one committed reply');
  const perCall=groups.map(group=>({logicalExecutionId:group.logicalExecutionId,sequences:group.sequences,committedSequence:group.committed.sequence,
    instructions:group.instructions,heapPageFees:group.heapPageFees,
    committedInstructions:BigInt(group.committed.instructions),abortedInstructions:group.abortedInstructions,
    committedHeapPageFees:BigInt(group.committed.pageAccessInstructions),abortedHeapPageFees:group.abortedHeapPageFees,
    accessedHeapRegions:BigInt(group.committed.accessedPages),dirtyHeapRegions:BigInt(group.committed.dirtyPages),attemptCount:group.sequences.length}));
  const total=key=>perCall.reduce((sum,call)=>sum+BigInt(call[key]),0n);
  assert.equal(total('instructions'),BigInt(summary.groups.replicated.instructions));
  return {perCall,committedRows:groups.map(group=>group.committed),attemptAccounting:{logicalCalls:calls,physicalAttempts:trace.executions.length,
    committedAttempts:calls,abortedAttempts:aborted.length,abortedMemoryDetailsUnavailable:aborted.filter(x=>!x.memoryDetailsAvailable).length,
    totalInstructions:total('instructions'),committedInstructions:total('committedInstructions'),abortedInstructions:total('abortedInstructions'),
    knownPageInstructionCounters:total('heapPageFees'),committedPageInstructionCounters:total('committedHeapPageFees'),abortedPageInstructionCounters:total('abortedHeapPageFees'),
    rangeQualifiedSummaryPageInstructions:summary.groups.replicated.pageAccessInstructions,
    aborted,scope:'All attempt instruction/page counters are retained. Accessed/dirty region statistics require complete committed ranges; unavailable discarded ranges remain null.'}};
}
