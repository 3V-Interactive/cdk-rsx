import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {extractPaperProfile} from '../../bench/minima-papers/profile.mjs';

export function execution(measurement, method) {
  assert.equal(measurement.summary.instructionTotalsComplete, true);
  const rows = measurement.trace.executions.filter(row => row.api_type.toLowerCase().includes('update'));
  const committed = rows.filter(row => row.attempt.status === 'completed' && row.disposition.state === 'committed');
  assert.equal(committed.length, 1, 'One endpoint invocation must have one committed execution');
  const row = committed[0];
  if (method !== undefined) assert.ok(row.function.includes(method), `Unexpected execution ${row.function}`);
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
  if (!artifact.receipt.debugArtifacts) return {status: 'unavailable', reason: 'Artifact has no canonical DWARF/origin/source sidecars'};
  const script = fileURLToPath(new URL('../../cdk-rsx/ver1/tools/wasm-symbolize.py', import.meta.url));
  const args = [script, '--artifact', artifact.manifestPath, '--trace', tracePath, '--output', output];
  if (selection !== 'auto') args.push('--llvm-symbolizer', selection);
  const result = spawnSync('python3', args, {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
  if (result.status !== 0) return {status: 'unavailable', reason: result.stderr || String(result.error), exitCode: result.status};
  const report = JSON.parse(await readFile(output, 'utf8'));
  assert.equal(report.installed_sha256, artifact.receipt.wasmSha256);
  return {status: 'resolved', path: output, sourceCoverage: report.source_coverage,
    attribution: report.source_attribution};
}
