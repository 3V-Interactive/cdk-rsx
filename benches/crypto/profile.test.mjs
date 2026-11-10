import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {execution, profile} from './profile.mjs';

const fixture = JSON.parse(await readFile(new URL('./fixtures/dts-aborted-then-committed.json', import.meta.url), 'utf8'));

test('actual DTS replay keeps committed message and discarded physical work separate', () => {
  const row = execution(fixture.measurement, 'setup');
  assert.equal(row.instructions, '2203652523');
  assert.equal(row.attempt.slice_count, '2');
  assert.equal(row.page_access_instructions, '2080000');
  assert.equal(row.executionAccounting.physicalAttempts, 2);
  assert.equal(row.executionAccounting.committedMessageInstructions, '2203652523');
  assert.equal(row.executionAccounting.allAttemptRoundInstructions, '4203652597');
  assert.equal(row.executionAccounting.discardedAttemptRoundInstructions, '2000000074');
  assert.equal(row.executionAccounting.allAttemptPageInstructions, '3520000');
  assert.equal(row.executionAccounting.allAttemptMemoryDetailsAvailable, false);
  assert.equal(row.executionAccounting.discardedAttempts[0].attempt.memory_details_available, false);
});

test('one completed attempt already includes its slices and is never summed twice', () => {
  const measurement = structuredClone(fixture.measurement);
  measurement.trace.executions.shift();
  const row = execution(measurement, 'setup');
  assert.equal(row.executionAccounting.physicalAttempts, 1);
  assert.equal(row.executionAccounting.allAttemptRoundInstructions, '2203652523');
  assert.equal(row.executionAccounting.discardedAttemptRoundInstructions, '0');
});

test('unrelated or incomplete executions cannot be folded into an endpoint', () => {
  for (const mutate of [
    m => {m.summary.instructionTotalsComplete = false;},
    m => {m.trace.executions[0].disposition.logical_execution_id = 'other';},
    m => {m.trace.executions[0].call_context_id = 'other';},
    m => {m.trace.executions[0].function = 'canister_update unrelated';},
    m => {m.trace.executions[0].module_hash = 'other';},
    m => {m.trace.executions[0].attempt.instructions_available = false;},
    m => {m.trace.executions[0].attempt.status = 'completed';},
    m => {m.trace.executions.forEach(row => {row.disposition.logical_execution_id = null;});},
    m => {m.trace.executions[0].outcome = 'reply';},
    m => {m.trace.executions[0].module_hash_kind = 'other';},
    m => {m.trace.executions.push({...structuredClone(m.trace.executions[0]), sequence_number: 'other'});},
    m => {m.trace.executions.push(structuredClone(m.trace.executions[1]));},
  ]) {
    const measurement = structuredClone(fixture.measurement);
    mutate(measurement);
    assert.throws(() => execution(measurement, 'setup'));
  }
});

test('message limits and slice-accounted work remain independent counters', () => {
  const measurement = structuredClone(fixture.measurement);
  measurement.trace.executions.shift();
  const raw = measurement.trace.executions[0];
  raw.instructions = '500'; raw.attempt.total_round_instructions = '44850';
  const row = execution(measurement, 'setup');
  assert.equal(row.executionAccounting.committedMessageInstructions, '500');
  assert.equal(row.executionAccounting.allAttemptRoundInstructions, '44850');
});

test('profiles belong to the committed attempt, never a discarded retry', () => {
  const measurement = structuredClone(fixture.measurement);
  for (const row of measurement.trace.executions) {
    const pages = BigInt(row.page_access_instructions), total = BigInt(row.instructions);
    const code = (total - pages).toString();
    row.instruction_profile = {
      version: 1, truncated: false, page_details_truncated: false, stack_details_truncated: true,
      ledger: {reconciled: true, reported_instructions: row.instructions, unexplained_instructions: '0',
        static_instructions: code, dynamic_instructions: '0', api_instructions: '0', stable_api_instructions: '0',
        heap_page_instructions: pages.toString(), stable_page_instructions: '0', other_known_instructions: '0',
        raw_instructions: row.instructions, adjustment: '0'},
      blocks: [{instructions: code}], rules: [{instructions: row.instructions}],
      page_charges: [{memory: 'heap', instructions: pages.toString()}], api_calls: [],
      dynamic_charges: [], stacks: [], stack_charges: [], limitations: [],
    };
  }
  const result = profile(measurement);
  assert.equal(result.sequence, '883');
  assert.equal(result.instructions, '2203652523');
  delete measurement.trace.executions[1].instruction_profile;
  assert.throws(() => profile(measurement), /committed attempt was not profiled/);
});
