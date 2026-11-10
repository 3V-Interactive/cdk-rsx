import assert from 'node:assert/strict';

// The pinned observer bounds physical stack attribution independently of its
// complete block/API/page instruction ledger. Preserve that distinction.
export function extractPaperProfile(measurement) {
  const executions=measurement.trace.executions.filter(row=>row.instruction_profile);
  assert.equal(executions.length,1,'Exactly one execution must have a bounded profile');
  const row=executions[0],profile=row.instruction_profile,ledger=profile.ledger;
  assert.equal(profile.version,1);
  assert.equal(profile.truncated,false,'Incomplete block/charge profile cannot qualify');
  assert.equal(profile.page_details_truncated,false,'Incomplete page details cannot qualify');
  assert.equal(typeof profile.stack_details_truncated,'boolean');
  assert.ok(ledger&&typeof ledger==='object','Complete instruction ledger is required');
  assert.equal(ledger.reconciled,true);
  const nonnegative=value=>{const n=BigInt(value);assert.ok(n>=0n);return n;};
  const sum=(entries,field='instructions')=>{assert.ok(Array.isArray(entries));return entries.reduce((total,item)=>total+nonnegative(item[field]),0n);};
  assert.equal(nonnegative(ledger.reported_instructions),nonnegative(row.instructions));
  assert.equal(nonnegative(ledger.unexplained_instructions),0n);
  const categories=['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'];
  assert.equal(categories.reduce((total,name)=>total+nonnegative(ledger[name]),0n),nonnegative(ledger.raw_instructions));
  assert.equal(nonnegative(ledger.raw_instructions)+BigInt(ledger.adjustment),nonnegative(ledger.reported_instructions));
  assert.equal(sum(profile.blocks),nonnegative(ledger.static_instructions));
  assert.ok(Array.isArray(profile.api_calls));
  assert.equal(profile.api_calls.reduce((total,call)=>total+nonnegative(call.base_instructions)+nonnegative(call.byte_instructions)+nonnegative(call.direct_instructions),0n),nonnegative(ledger.api_instructions));
  assert.ok(Array.isArray(profile.page_charges));
  for(const page of profile.page_charges)assert.ok(['heap','stable'].includes(page.memory));
  for(const memory of ['heap','stable'])assert.equal(sum(profile.page_charges.filter(page=>page.memory===memory)),nonnegative(ledger[`${memory}_page_instructions`]));
  assert.equal(sum(profile.rules),nonnegative(ledger.raw_instructions));
  for(const name of ['dynamic_charges','stacks','stack_charges','limitations'])assert.ok(Array.isArray(profile[name]));
  return {sequence:row.sequence_number,instructions:row.instructions,ledger,
    blocks:profile.blocks,dynamicCharges:profile.dynamic_charges,rules:profile.rules,
    apiCalls:profile.api_calls,pageCharges:profile.page_charges,limitations:profile.limitations,
    truncated:profile.truncated,pageDetailsTruncated:profile.page_details_truncated,
    stackDetailsTruncated:profile.stack_details_truncated,
    stackAttribution:profile.stack_details_truncated?'partial':'complete',
    capturedStacks:profile.stacks.length,capturedStackCharges:profile.stack_charges.length,
    stackScope:'Bounded physical Wasm stack attribution only; partial stack details do not omit the complete reconciled instruction/block/API/page ledger. Raw bounded stack evidence remains in the trace.'};
}
