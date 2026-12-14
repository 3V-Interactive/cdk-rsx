import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {committedDelta, execution, profile} from './profile.mjs';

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
  assert.throws(() => execution(fixture.measurement, 'set'), /Unexpected execution/);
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

// Pair the existing real DTS trace excerpt with small synthetic scheduler
// views. The local PocketIC test exercises the actual API and checkpoint.
function deltaFixture() {
  const m = structuredClone(fixture.measurement);
  const {trace} = m;
  const [discarded, committed] = trace.executions;
  const identity = 'ingress:0xaa';
  const server = {server_generation: 'server', server_binary_hash: 'binary'};
  Object.assign(trace, server, {truncated: false, dropped_executions: '0', dropped_instructions: '0',
    dropped_instructions_incomplete: false, runtime_costs_truncated: false, runtime_cost_totals_incomplete: false,
    logical_executions: {883: {kind: 'ingress', message_id: '0xaa', identity}},
    runtime_configurations: {subnet: {'memory.os_page_bytes': '4096'}}, runtime_costs: []});
  m.summary.expectedCalls = 1;
  m.metadata = {rawSha256: 'trace', label: 'setup', callError: null};
  const rows = trace.executions.flatMap(e => e.attempt.slices).map((detail, i) => {
    const round = String(500 + i), completed = i === 2;
    const totals = {completed_messages: completed ? '1' : '0', heap_delta_bytes: completed ? '12288' : '0',
      slice_count: '1'};
    const slice = {slice: '0', kind: 'ingress', method: 'setup', logical_execution_id: identity, completed,
      completed_message_instructions: completed ? committed.instructions : null,
      execution_round_instructions: detail.instructions, heap_delta_bytes: totals.heap_delta_bytes};
    const pass = {...totals, omitted_slices: '0', canister_id: 'canister', slices: [slice]};
    const worker = {omitted_canister_passes: '0', canisters: [pass]};
    trace.runtime_costs.push({rule_id: 'ic.scheduler.slice.v1', round, canister_id: 'canister', subnet_id: 'subnet'});
    return {...totals, id: 'round-' + i, round, subnet_id: 'subnet', details_complete: true, details_omitted_by_query: false,
      accounting_reconciles: true, omitted_iterations: '0', retained_iteration_count: '1', retained_worker_count: '1',
      retained_canister_pass_count: '1', iterations: [{omitted_workers: '0', workers: [worker]}]};
  });
  const view = {run_id: 'run', name: 'setup', status: 'stopped', scope: {instance_id: 0, metadata: server}};
  const rounds = {rows, detail_mode: 'full', pagination: {cursor: '0', total: '3', next_cursor: null},
    coverage: {status: 'complete', details_complete: true, canister_selection_complete: true, observed_rounds: '3',
      retained_rounds: '3', boundary_crossing_rounds: '0', dropped_rounds: '0', rejected_rounds: '0'},
    summary: {round_count: '3', completed_messages: '1', slice_count: '3', heap_delta_bytes_complete: true,
      heap_delta_known_rounds: '3', heap_delta_unknown_rounds: '0', heap_delta_bytes: '12288'}};
  const events = [discarded, committed].map(e => ({component_id: 'ic.execution.wasm', operation: 'attempt_finished',
    attributes: {attempt_instructions: e.instructions, success: String(e === committed), canister_id: 'canister',
      call_context_id: e.call_context_id, heap_tracker_dirty_os_pages: e === committed ? '2' : '77',
      stable_tracker_dirty_os_pages: '1'}}));
  m.systemProfile = {instanceId: 0, canisterId: 'canister', runId: 'run', traceSha256: 'trace',
    rounds: {...view, rounds}, events: {...view, events, pagination: {cursor: '0', total: '2', next_cursor: null},
      quality: {dropped_events: '0', transport_dropped: '0', filtered_components_complete: true}}};
  const pass = rows[2].iterations[0].workers[0].canisters[0];
  return {m, trace, rounds, rows, pass, slice: pass.slices[0], fields: events[1].attributes, events};
}

test('sum only committed slices, ignoring discarded counters and all aggregate copies', () => {
  const {m, trace, events} = deltaFixture();
  events.reverse();
  const turn = execution(m, 'setup');
  assert.equal(turn.executionAccounting.physicalAttempts, 2);
  assert.deepEqual(committedDelta(m, turn), {available: true, bytes: 12288, slices: 2,
    heapBytes: 8192, stableBytes: 4096, crossChecked: true, reason: null});
  assert.equal(committedDelta(m, trace.executions[0]).available, false);
  assert.equal(committedDelta(fixture.measurement, turn).bytes, null);
});

test('measured zero survives even with dirty region ranges', () => {
  const {m, rounds, rows, pass, slice, fields} = deltaFixture();
  for (const item of [rounds.summary, rows[2], pass, slice]) item.heap_delta_bytes = '0';
  fields.heap_tracker_dirty_os_pages = fields.stable_tracker_dirty_os_pages = '0';
  assert.deepEqual(committedDelta(m, execution(m)), {available: true, bytes: 0, slices: 2,
    heapBytes: 0, stableBytes: 0, crossChecked: true, reason: null});
});

test('complete scheduler data can stand alone without a reliable OS-page split', () => {
  for (const mutate of [
    ({fields}) => {delete fields.heap_tracker_dirty_os_pages;},
    ({fields}) => {fields.stable_tracker_dirty_os_pages = null;},
    ({events}) => {events.pop();},
    ({m}) => {m.systemProfile.events.quality.dropped_events = '2';},
    ({m}) => {m.systemProfile.events.pagination.next_cursor = '2';},
  ]) {
    const input = deltaFixture();
    mutate(input);
    assert.deepEqual(committedDelta(input.m, execution(input.m)), {available: true, bytes: 12288,
      heapBytes: null, stableBytes: null, slices: 2, crossChecked: false, reason: null});
  }
});

test('missing, contradictory and ambiguous evidence fails closed with serializable nulls', () => {
  for (const mutate of [
    ({m}) => {delete m.systemProfile;},
    ({m}) => {m.summary.expectedCalls = null;},
    ({m}) => {m.metadata.rawSha256 = 'another';},
    ({m}) => {m.systemProfile.events.run_id = 'stale';},
    ({trace}) => {trace.dropped_executions = '1';},
    ({trace}) => {trace.executions[1].detail_truncated = true;},
    ({trace}) => {trace.executions[1].function = 'canister_update setup_other';},
    ({trace}) => {trace.runtime_costs.pop();},
    ({trace}) => {trace.runtime_costs[0].round = '501';},
    ({trace}) => {trace.runtime_configurations.subnet['memory.os_page_bytes'] = '65536';},
    ({trace}) => {trace.executions.push({...trace.executions[1], api_type: 'reply callback'});},
    ({trace}) => {trace.executions[0].attempt.slice_details_truncated = true;},
    ({trace}) => {trace.executions[1].attempt.slices[0].slice_index = '1';},
    ({rounds}) => {rounds.coverage.status = 'partial';},
    ({rounds}) => {delete rounds.coverage.dropped_rounds;},
    ({rounds}) => {rounds.coverage.boundary_crossing_rounds = '1';},
    ({rounds}) => {rounds.pagination.next_cursor = '3';},
    ({rounds}) => {rounds.summary.heap_delta_bytes_complete = false;},
    ({rounds}) => {rounds.summary.completed_messages = '2';},
    ({rows}) => {rows[1] = structuredClone(rows[0]);},
    ({rows}) => {rows[1].details_omitted_by_query = true;},
    ({rows}) => {rows[1].iterations[0].workers[0].canisters[0].slices[0].heap_delta_bytes = '4096';},
    ({rows}) => {rows[2].iterations[0].omitted_workers = '1';},
    ({pass}) => {pass.canister_id = 'unrelated';},
    ({pass}) => {pass.omitted_slices = '1';},
    ({pass}) => {pass.slices.push({...pass.slices[0]});},
    ({slice}) => {slice.logical_execution_id = 'ingress:0xbb';},
    ({slice}) => {slice.method = 'other';},
    ({slice}) => {slice.kind = 'callback';},
    ({slice}) => {slice.completed = false;},
    ({slice}) => {slice.execution_round_instructions = slice.completed_message_instructions;},
    ({slice}) => {slice.heap_delta_bytes = null;},
    ({slice}) => {slice.heap_delta_bytes = '9007199254740992';},
    ({fields}) => {fields.heap_tracker_dirty_os_pages = '1';},
    ({fields}) => {fields.stable_tracker_dirty_os_pages = '-1';},
    ({fields}) => {fields.call_context_id = 'other';},
    ({events}) => {events.push(structuredClone(events[1]));},
    ({events}) => {events.push(structuredClone(events[0]));},
  ]) {
    const input = deltaFixture(), turn = execution(input.m);
    mutate(input);
    const result = JSON.parse(JSON.stringify(committedDelta(input.m, turn)));
    assert.ok(result.reason, String(mutate));
    assert.deepEqual(result, {available: false, bytes: null, heapBytes: null, stableBytes: null,
      slices: null, crossChecked: false, reason: result.reason}, String(mutate));
  }
});
