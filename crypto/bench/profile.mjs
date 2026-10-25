import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {extractPaperProfile} from '../../bench/minima-papers/profile.mjs';

export function execution(measurement, method) {
  assert.equal(measurement.summary.instructionTotalsComplete, true);
  const rows = measurement.trace.executions.filter(row => row.api_type.toLowerCase().includes('update'));
  assert.equal(rows.length, 1, 'One endpoint invocation must produce one complete physical execution');
  const row = rows[0];
  assert.ok(row.function.includes(method), `Unexpected execution ${row.function}`);
  assert.equal(row.attempt.instructions_available, true);
  assert.equal(row.attempt.status, 'completed');
  assert.equal(row.disposition.state, 'committed');
  return row;
}
export function profile(measurement) {
  const result = extractPaperProfile(measurement);
  const row = measurement.trace.executions.find(row => row.instruction_profile);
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
