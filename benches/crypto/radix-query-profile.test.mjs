import assert from 'node:assert/strict';
import test from 'node:test';
import {queryExecution, queryProfile} from './radix-query-profile.mjs';

function measurement() {
  return {summary: {instructionTotalsComplete: true, observedExecutions: 1,
    groups: {query: {executions: 1}, replicated: {executions: 0}}}, trace: {executions: [{
    api_type: 'non replicated query', function: 'canister_query fresh_schnorr_radix_query',
    sequence_number: '17', instructions: '1000', page_access_instructions: '400',
    module_hash_kind: 'installed_uncompressed_sha256', module_hash: 'a'.repeat(64),
    attempt: {status: 'completed', instructions_available: true, memory_details_available: true,
      total_round_instructions: '1000'}, disposition: {state: 'not_applicable'},
    outcome: 'reply', dirty_pages_tracked: false, detail_truncated: false,
  }]}};
}

test('actual query ledger is separate from committed updates and retains query page costs', () => {
  const row = queryExecution(measurement(), 'fresh_schnorr_radix_query', 'a'.repeat(64));
  assert.equal(row.instructions, '1000');
  assert.equal(row.executionAccounting.queryPageInstructions, '400');
  assert.equal(row.executionAccounting.dirtyPagesTracked, false);
  assert.equal(row.executionAccounting.stateDisposition, 'not_applicable');
});

test('cached, incomplete, committed or unrelated query traces cannot qualify', () => {
  for (const mutate of [
    m => {m.trace.executions = [];},
    m => {m.summary.instructionTotalsComplete = false;},
    m => {m.summary.observedExecutions = 0;},
    m => {m.trace.executions[0].api_type = 'update';},
    m => {m.trace.executions[0].attempt.status = 'aborted';},
    m => {m.trace.executions[0].attempt.instructions_available = false;},
    m => {m.trace.executions[0].attempt.memory_details_available = false;},
    m => {m.trace.executions[0].detail_truncated = true;},
    m => {m.trace.executions[0].disposition.state = 'committed';},
    m => {m.trace.executions[0].outcome = 'trap';},
    m => {m.trace.executions[0].module_hash = 'b'.repeat(64);},
    m => {m.trace.executions[0].dirty_pages_tracked = true;},
  ]) {
    const fake = measurement(); mutate(fake);
    assert.throws(() => queryExecution(fake, 'fresh_schnorr_radix_query', 'a'.repeat(64)));
  }
});

test('query profiles require a complete reconciled instruction ledger', () => {
  const captured = measurement(), row = captured.trace.executions[0];
  row.instruction_profile = {version: 1, truncated: false, page_details_truncated: false,
    stack_details_truncated: true, ledger: {reconciled: true, reported_instructions: '1000',
      unexplained_instructions: '0', static_instructions: '600', dynamic_instructions: '0',
      api_instructions: '0', stable_api_instructions: '0', heap_page_instructions: '400',
      stable_page_instructions: '0', other_known_instructions: '0', raw_instructions: '1000', adjustment: '0'},
    blocks: [{instructions: '600'}], rules: [{instructions: '1000'}],
    page_charges: [{memory: 'heap', instructions: '400'}], api_calls: [],
    dynamic_charges: [], stacks: [], stack_charges: [], limitations: []};
  const result = queryProfile(captured, 'fresh_schnorr_radix_query', 'a'.repeat(64));
  assert.equal(result.instructions, '1000'); assert.equal(result.stackAttribution, 'partial');
  row.instruction_profile.ledger.reconciled = false;
  assert.throws(() => queryProfile(captured, 'fresh_schnorr_radix_query'));
});
