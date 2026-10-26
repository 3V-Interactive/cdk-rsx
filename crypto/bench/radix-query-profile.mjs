import assert from 'node:assert/strict';
import {extractPaperProfile} from '../../bench/minima-papers/profile.mjs';

/** Query executions have no committed state; keep their ledger separate. */
export function queryExecution(measurement, method, moduleHash) {
  assert.equal(measurement.summary.instructionTotalsComplete, true);
  assert.equal(measurement.summary.observedExecutions, 1);
  assert.equal(measurement.summary.groups.query.executions, 1);
  assert.equal(measurement.summary.groups.replicated.executions, 0);
  assert.equal(measurement.trace.executions.length, 1, 'A cached reply cannot qualify as a measured query');
  const row = measurement.trace.executions[0];
  assert.equal(row.api_type, 'non replicated query');
  assert.equal(row.function, `canister_query ${method}`);
  assert.equal(row.attempt.status, 'completed');
  assert.equal(row.attempt.instructions_available, true);
  assert.equal(row.attempt.memory_details_available, true);
  assert.equal(row.detail_truncated, false);
  assert.equal(row.disposition.state, 'not_applicable');
  assert.equal(row.outcome, 'reply');
  assert.equal(row.dirty_pages_tracked, false, 'IC non-replicated queries ignore modification tracking');
  assert.equal(row.module_hash_kind, 'installed_uncompressed_sha256');
  if (moduleHash !== undefined) assert.equal(row.module_hash, moduleHash);
  assert.ok(BigInt(row.instructions) > 0n);
  assert.ok(BigInt(row.page_access_instructions) >= 0n);
  return {...row, executionAccounting: {
    physicalAttempts: 1,
    queryInstructions: row.instructions,
    queryRoundInstructions: row.attempt.total_round_instructions,
    queryPageInstructions: row.page_access_instructions,
    stateDisposition: row.disposition.state,
    dirtyPagesTracked: false,
    scope: 'One completed non-replicated query. Query reads incur page access charges; update dirty-write charges do not apply.',
  }};
}

export function queryProfile(measurement, method, moduleHash) {
  const row = queryExecution(measurement, method, moduleHash);
  assert.ok(row.instruction_profile, 'The actual query execution must carry its profile');
  const result = extractPaperProfile({...measurement, trace: {...measurement.trace, executions: [row]}});
  return {...result, moduleHash: row.module_hash,
    moduleOriginMapTruncated: row.instruction_profile.module_origin_map_truncated ?? null,
    moduleOriginMapUnavailable: row.instruction_profile.module_origin_map_unavailable ?? null,
    sourceScope: 'Non-replicated query complete charge ledger; bounded physical source stacks retain separate completeness.'};
}
