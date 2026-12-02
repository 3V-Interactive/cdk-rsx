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
