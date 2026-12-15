import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {constants} from 'node:fs';
import {access, readFile, realpath, stat} from 'node:fs/promises';
import {dirname, isAbsolute, relative, sep} from 'node:path';
import {extractPaperProfile} from '../minima-papers/profile.mjs';

const hashExecutable = async path => createHash('sha256').update(await readFile(path)).digest('hex');

let analyzer;
export function symbolizerReceipt() {
  return analyzer ??= selectAnalyzer();
}

async function selectAnalyzer() {
  const configured = process.env.CDK_RSX_CLI;
  if (!configured || !isAbsolute(configured)) {
    return {reason: 'Set CDK_RSX_CLI to the absolute path of a trusted cdk-rsx executable'};
  }
  try {
    const path = await realpath(configured);
    if (!(await stat(path)).isFile()) return {reason: 'CDK_RSX_CLI must point to a regular executable'};
    await access(path, constants.X_OK);
    return {path, sha256: await hashExecutable(path)};
  } catch (error) {
    return {reason: `Cannot read or execute CDK_RSX_CLI: ${error.message}`};
  }
}

export function execution(measurement, method) {
  assert.equal(measurement.summary.instructionTotalsComplete, true);
  const rows = measurement.trace.executions.filter(row => row.api_type.toLowerCase().includes('update'));
  const committed = rows.filter(row => row.attempt.status === 'completed' && row.disposition.state === 'committed');
  assert.equal(committed.length, 1, 'One endpoint invocation must have one committed execution');
  const row = committed[0];
  if (method !== undefined) assert.equal(row.function, 'canister_update ' + method, `Unexpected execution ${row.function}`);
  assert.ok(row.disposition.logical_execution_id != null && row.disposition.logical_execution_id !== '');
  const attempts = new Set(), sequences = new Set();
  for (const attempt of rows) {
    assert.ok(attempt.attempt.attempt_id != null && !attempts.has(attempt.attempt.attempt_id));
    assert.ok(attempt.sequence_number != null && !sequences.has(attempt.sequence_number));
    attempts.add(attempt.attempt.attempt_id); sequences.add(attempt.sequence_number);
    assert.equal(attempt.function, row.function);
    assert.equal(attempt.api_type, row.api_type);
    assert.equal(attempt.module_hash, row.module_hash);
    assert.equal(attempt.module_hash_kind, row.module_hash_kind);
    assert.equal(attempt.call_context_id, row.call_context_id);
    assert.equal(attempt.disposition.logical_execution_id, row.disposition.logical_execution_id);
    assert.equal(attempt.attempt.instructions_available, true);
    if (attempt !== row) {
      assert.equal(attempt.attempt.status, 'aborted');
      assert.equal(attempt.disposition.state, 'discarded');
      assert.equal(attempt.outcome, 'aborted');
    }
  }
  const discarded = rows.filter(attempt => attempt !== row);
  const sum = (attempts, field) => attempts.reduce((total, attempt) => total + BigInt(field(attempt)), 0n).toString();
  return {...row, executionAccounting: {
    physicalAttempts: rows.length,
    committedMessageInstructions: row.instructions,
    committedAttemptRoundInstructions: row.attempt.total_round_instructions,
    allAttemptRoundInstructions: sum(rows, attempt => attempt.attempt.total_round_instructions),
    discardedAttemptRoundInstructions: sum(discarded, attempt => attempt.attempt.total_round_instructions),
    allAttemptPageInstructions: sum(rows, attempt => attempt.page_access_instructions),
    allAttemptMemoryDetailsAvailable: rows.every(attempt => attempt.attempt.memory_details_available && !attempt.detail_truncated),
    discardedAttempts: discarded.map(attempt => ({attempt: attempt.attempt, disposition: attempt.disposition,
      instructions: attempt.instructions, pageAccessInstructions: attempt.page_access_instructions,
      outcome: attempt.outcome, sequenceNumber: attempt.sequence_number})),
  }};
}

const OS_PAGE_BYTES = 4096;
function counter(value) {
  // The trace and system-profile APIs preserve u64 counters as decimal strings.
  assert.ok(typeof value === 'string' && /^(0|[1-9][0-9]*)$/.test(value) &&
    Number.isSafeInteger(Number(value)), 'Missing or inexact profiler counter');
  return Number(value);
}

function completePage(page, rows) {
  return page?.cursor === '0' && page.next_cursor === null && page.total === String(rows.length);
}

function isolatedSlices(profile) {
  const {coverage, pagination, rows, summary, detail_mode} = profile.rounds.rounds;
  assert.ok(detail_mode === 'full' && coverage.status === 'complete' && coverage.details_complete === true &&
    coverage.canister_selection_complete === true && coverage.boundary_crossing_rounds === '0' &&
    coverage.dropped_rounds === '0' && coverage.rejected_rounds === '0' &&
    counter(coverage.observed_rounds) === rows.length && counter(coverage.retained_rounds) === rows.length &&
    completePage(pagination, rows), 'Incomplete scheduler rounds');
  assert.ok(summary.heap_delta_bytes_complete === true && summary.heap_delta_unknown_rounds === '0' &&
    counter(summary.heap_delta_known_rounds) === rows.length && counter(summary.round_count) === rows.length &&
    summary.completed_messages === '1', 'Expected one completed message and complete round deltas');
  const slices = [], ids = new Set();
  let previous = -1;
  for (const round of rows) {
    const start = slices.length;
    assert.ok(round.id && !ids.has(round.id) && counter(round.round) > previous &&
      round.details_complete === true && round.details_omitted_by_query === false &&
      round.accounting_reconciles === true && round.omitted_iterations === '0', 'Ambiguous scheduler round');
    previous = counter(round.round);
    ids.add(round.id);
    let workers = 0, passes = 0;
    for (const iteration of round.iterations) {
      assert.equal(iteration.omitted_workers, '0');
      for (const worker of iteration.workers) {
        workers++;
        assert.equal(worker.omitted_canister_passes, '0');
        for (const pass of worker.canisters) {
          passes++;
          assert.ok(pass.canister_id === profile.canisterId && pass.omitted_slices === '0' &&
            counter(pass.slice_count) === pass.slices.length &&
            counter(pass.completed_messages) === pass.slices.filter(s => s.completed).length,
            'Unexpected canister or incomplete pass');
          for (const [index, slice] of pass.slices.entries()) {
            assert.equal(counter(slice.slice), index, 'Duplicate or missing slice within a pass');
            slices.push({round, slice});
          }
        }
      }
    }
    const retained = slices.slice(start);
    assert.ok(round.iterations.length === counter(round.retained_iteration_count) &&
      workers === counter(round.retained_worker_count) && passes === counter(round.retained_canister_pass_count) &&
      retained.length === counter(round.slice_count) &&
      retained.filter(({slice}) => slice.completed).length === counter(round.completed_messages) &&
      retained.reduce((total, {slice}) => total + counter(slice.heap_delta_bytes), 0) === counter(round.heap_delta_bytes),
      'Round totals disagree with slices');
  }
  assert.equal(slices.length, counter(summary.slice_count), 'Window slice count mismatch');
  return slices;
}

function trackerSplit(profile, trace, row, bytes) {
  const {events, quality, pagination} = profile.events;
  // An aborted DTS attempt may publish an unsuccessful attempt_finished with
  // the *same* call context. Account for each at most once and ignore its pages.
  const discarded = trace.executions.filter(e => e.attempt.status === 'aborted');
  let committed;
  for (const event of events) {
    if (event.component_id !== 'ic.execution.wasm' || event.operation !== 'attempt_finished') continue;
    const fields = event.attributes;
    assert.ok(fields.canister_id === profile.canisterId && fields.call_context_id === row.call_context_id,
      'Unmatched Wasm attempt');
    if (fields.success === 'false') {
      const index = discarded.findIndex(e => e.instructions === fields.attempt_instructions);
      assert.ok(index >= 0, 'Unmatched discarded attempt');
      discarded.splice(index, 1);
    } else {
      assert.ok(!committed && fields.success === 'true' && fields.attempt_instructions === row.instructions,
        'Ambiguous Wasm attempt counters');
      committed = fields;
    }
  }
  const unavailable = {heapBytes: null, stableBytes: null, crossChecked: false};
  if (committed?.heap_tracker_dirty_os_pages == null || committed.stable_tracker_dirty_os_pages == null) {
    return unavailable;
  }
  const heapBytes = counter(committed.heap_tracker_dirty_os_pages) * OS_PAGE_BYTES;
  const stableBytes = counter(committed.stable_tracker_dirty_os_pages) * OS_PAGE_BYTES;
  assert.equal(heapBytes + stableBytes, bytes, 'OS page counters disagree with scheduler delta');
  // Generic event loss need not imply loss of dedicated round snapshots.
  if (!completePage(pagination, events) || quality.dropped_events !== '0' ||
      quality.transport_dropped !== '0' || quality.filtered_components_complete !== true) return unavailable;
  return {heapBytes, stableBytes, crossChecked: true};
}

// Join the scheduler's ingress identity to the trace dictionary, then match
// each physical attempt's slices in order. Pauses and aborted attempts cannot
// commit a delta. Never add parent aggregates or whole-message instructions.
function checkDelta(measured, turn) {
  const {trace, summary, metadata, systemProfile: profile} = measured;
  assert.ok(profile, 'No system profile for this update');
  assert.ok(summary.expectedCalls === 1 && metadata.callError === null && trace.truncated === false &&
    trace.dropped_executions === '0' && trace.dropped_instructions === '0' &&
    trace.dropped_instructions_incomplete === false && trace.runtime_costs_truncated === false &&
    trace.runtime_cost_totals_incomplete === false, 'Incomplete or non-isolated trace');
  const row = execution(measured);
  assert.ok(row.sequence_number === turn.sequence_number && row.attempt.attempt_id === turn.attempt.attempt_id &&
    turn.attempt.status === 'completed' && turn.disposition.state === 'committed' &&
    row.disposition.logical_execution_id === turn.disposition.logical_execution_id &&
    row.function === turn.function && row.call_context_id && row.call_context_id === turn.call_context_id &&
    row.module_hash && row.module_hash === turn.module_hash && row.instructions === turn.instructions &&
    row.function.startsWith('canister_update ') && row.outcome === 'reply' &&
    trace.executions.every(e => e.api_type === 'update' && e.detail_truncated === false) &&
    trace.executions.at(-1).sequence_number === row.sequence_number, 'Expected one isolated committed update');
  const logical = trace.logical_executions[row.disposition.logical_execution_id];
  assert.ok(logical?.kind === 'ingress' && logical.message_id &&
    logical.identity === 'ingress:' + logical.message_id, 'Missing ingress identity');
  assert.ok(profile.traceSha256 && profile.traceSha256 === metadata.rawSha256 &&
    profile.runId && profile.canisterId && Number.isSafeInteger(profile.instanceId) &&
    trace.server_generation && trace.server_binary_hash, 'Unbound system profile');
  for (const view of [profile.rounds, profile.events]) {
    assert.ok(view.run_id === profile.runId && view.status === 'stopped' && view.name === metadata.label &&
      view.scope.instance_id === profile.instanceId && view.scope.metadata.server_binary_hash === trace.server_binary_hash &&
      view.scope.metadata.server_generation === trace.server_generation, 'System profile does not match trace');
  }
  counter(row.instructions);
  const slices = isolatedSlices(profile);
  const costs = trace.runtime_costs.filter(c => c.rule_id === 'ic.scheduler.slice.v1');
  assert.equal(costs.length, slices.length, 'Scheduler cost coverage mismatch');
  let bytes = 0, index = 0;
  for (const {attempt} of trace.executions) {
    assert.ok(attempt.slice_details_truncated === false && attempt.slices.length > 0 &&
      attempt.slices.length === counter(attempt.slice_count), 'Incomplete attempt slices');
    let instructions = 0;
    for (const [i, detail] of attempt.slices.entries()) {
      assert.ok(index < slices.length, 'Missing scheduler slice');
      const {round, slice} = slices[index], cost = costs[index++];
      const completed = attempt.status === 'completed' && i === attempt.slices.length - 1;
      assert.ok(cost.canister_id === profile.canisterId && cost.round === round.round &&
        cost.subnet_id === round.subnet_id && round.subnet_id &&
        counter(trace.runtime_configurations[round.subnet_id]['memory.os_page_bytes']) === OS_PAGE_BYTES &&
        slice.kind === 'ingress' &&
        slice.logical_execution_id === logical.identity && 'canister_update ' + slice.method === row.function,
        'Unmatched scheduler slice');
      assert.ok(counter(detail.slice_index) === i && detail.instruction_kind === 'round_instructions' &&
        detail.instructions === slice.execution_round_instructions && slice.completed === completed &&
        slice.completed_message_instructions === (completed ? row.instructions : null) &&
        (completed ? detail.event === 'finished' : ['paused_instruction_budget', 'paused_dirty_page_copy'].includes(detail.event)),
        'Inconsistent attempt completion or slice work');
      instructions += counter(detail.instructions);
      const delta = counter(slice.heap_delta_bytes);
      assert.ok(delta % OS_PAGE_BYTES === 0 && (completed || delta === 0), 'Unexpected uncommitted or partial page delta');
      if (attempt.status === 'completed') bytes += delta;
    }
    assert.equal(instructions, counter(attempt.total_round_instructions), 'Attempt work mismatch');
  }
  assert.equal(index, slices.length, 'Extra scheduler slices');
  assert.equal(bytes, counter(profile.rounds.rounds.summary.heap_delta_bytes), 'Scheduler delta mismatch');

  return {available: true, bytes, slices: row.attempt.slices.length,
    ...trackerSplit(profile, trace, row, bytes), reason: null};
}

export function committedDelta(measured, turn) {
  try {
    return checkDelta(measured, turn);
  } catch (error) {
    return {available: false, bytes: null, heapBytes: null, stableBytes: null, slices: null,
      crossChecked: false, reason: error.message};
  }
}

export function profile(measurement) {
  const row = execution(measurement);
  assert.ok(row.instruction_profile, 'The committed attempt was not profiled; a discarded profile cannot substitute for it');
  const result = extractPaperProfile({...measurement, trace: {...measurement.trace, executions: [row]}});
  const detail = row.instruction_profile;
  return {...result,
    moduleOriginMapTruncated: detail.module_origin_map_truncated ?? null,
    moduleOriginMapUnavailable: detail.module_origin_map_unavailable ?? null,
    moduleHash: row.module_hash,
    sourceScope: 'Boundary source locations and inline compiler frames; prepaid block cost is not assigned to one source line.'};
}
export async function symbolize(artifact, tracePath, output, selection) {
  if (selection === 'none') return {status: 'disabled'};
  if (!artifact.receipt.debugArtifacts) return {status: 'unavailable', reason: 'Artifact has no canonical DWARF bundle'};
  const tool = await symbolizerReceipt();
  if (tool.reason) return {status: 'unavailable', reason: tool.reason};
  const directory = dirname(await realpath(artifact.manifestPath));
  const location = relative(directory, await realpath(tool.path));
  if (!isAbsolute(location) && location !== '..' && !location.startsWith('..' + sep)) {
    return {status: 'unavailable', reason: 'CDK_RSX_CLI must be outside the artifact directory'};
  }
  assert.equal(await hashExecutable(tool.path), tool.sha256, 'CDK_RSX_CLI changed before symbolization');
  const args = ['profile', 'symbolize', '--artifact', artifact.manifestPath, '--trace', tracePath, '--output', output];
  if (selection !== 'auto') args.push('--llvm-symbolizer', selection);
  const result = spawnSync(tool.path, args, {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
  assert.equal(await hashExecutable(tool.path), tool.sha256, 'CDK_RSX_CLI changed during symbolization');
  if (result.status !== 0) return {status: 'unavailable', reason: result.stderr || String(result.error), exitCode: result.status};
  const report = JSON.parse(await readFile(output, 'utf8'));
  assert.equal(report.installed_sha256, artifact.receipt.wasmSha256);
  assert.equal(report.analyzer_sha256, tool.sha256);
  return {status: 'resolved', path: output, sourceCoverage: report.source_coverage,
    attribution: report.source_attribution};
}
