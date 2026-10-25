// Offline primary qualification after the unchanged strict profiler rejects its
// known module-origin-map cap. No guest call is repeated and raw FAIL stays.
import assert from 'node:assert/strict';
import {readFile, mkdir, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import {dirname, join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {operationRows, exerciseOracle} from '../minima/bench/minima/operations.mjs';
import {expected, profileDetails} from '../minima/bench/minima/run.mjs';
import {json} from '../minima/bench/minima/measurement.mjs';
import {verifyBuild} from '../minima/rrt/bench/chat-rsx/scripts/verify-build.mjs';
const HERE = dirname(fileURLToPath(import.meta.url)), run = join(HERE, 'candidate-gate/operations-run');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const failureBytes = await readFile(join(run, 'failure.json')), failure = JSON.parse(failureBytes), receipt = JSON.parse(await readFile(join(run, 'host-receipt.json')));
assert.ok(failure.error.includes('run.mjs:225:12')); assert.ok(failure.error.includes('profileDetails'));
assert.equal(failure.rows.length, 37); assert.deepEqual(failure.rows.map(row => row.label), operationRows().map(row => row.label));
for (const source of receipt.provenance) { const bytes = await readFile(source.path); assert.equal(sha(bytes), source.sha256); }
await verifyBuild(receipt.artifact.manifestPath);
let calls = 0;
for (const row of failure.rows) {
  assert.equal(row.samples, 32); assert.equal(row.replies.length, 32); assert.equal(row.oracles.length, 32);
  for (let at = 0; at < 32; at++) {
    const oracle = row.method === 'exercise' ? exerciseOracle(row, BigInt(row.starts[at])) : expected(row, BigInt(row.starts[at])), reply = row.replies[at];
    assert.deepEqual(JSON.parse(JSON.stringify(oracle, json)), row.oracles[at]);
    if (row.method === 'exercise') { for (const [name, value] of Object.entries(oracle)) assert.equal(BigInt(reply[name]), value); assert.ok(BigInt(reply.temporary_blocks) > 0n); } else { assert.equal(BigInt(reply.checksum), oracle.checksum); assert.equal(BigInt(reply.found), oracle.found); assert.equal(BigInt(reply.exact_lookups), BigInt(row.count)); } assert.ok(BigInt(reply.body_instructions) > 0n);
  }
  const trace = JSON.parse(gunzipSync(await readFile(row.tracePath))); assert.equal(trace.truncated, false); assert.equal(Number(trace.dropped_executions), 0); assert.equal(BigInt(trace.dropped_instructions), 0n); assert.equal(trace.executions.length, 32);
  for (const execution of trace.executions) {
    assert.equal(execution.detail_truncated, false); assert.equal(execution.attempt.status, 'completed'); assert.equal(execution.disposition.state, 'committed');
    assert.equal(execution.attempt.instructions_available, true); assert.equal(execution.attempt.memory_details_available, true); assert.equal(execution.attempt.slice_details_truncated, false); assert.equal(execution.function, `canister_update ${row.method}`);
  }
  assert.equal(trace.executions.reduce((sum, row) => sum + BigInt(row.instructions), 0n), BigInt(row.instructions.total));
  assert.equal(trace.executions.reduce((sum, row) => sum + BigInt(row.page_access_instructions), 0n), BigInt(row.heapPageFees.total)); calls += 32;
}
const profilePath = join(run, 'traces/profile-slot-get-many-neighbor-32/trace.json.gz'), profileBytes = await readFile(profilePath), trace = JSON.parse(gunzipSync(profileBytes));
assert.equal(trace.truncated, false); assert.equal(Number(trace.dropped_executions), 0); assert.equal(BigInt(trace.dropped_instructions), 0n);
const executions = trace.executions.filter(row => row.instruction_profile); assert.equal(executions.length, 1);
const execution = executions[0], profile = execution.instruction_profile, module = trace.modules[execution.module_hash];
assert.equal(profile.truncated, false); assert.equal(profile.page_details_truncated, false); assert.equal(profile.stack_details_truncated, true);
assert.equal(profile.budget_events.length, 0); assert.ok(profile.stacks.every(stack => stack.truncated === false));
assert.equal(profile.ledger.reconciled, true); assert.equal(BigInt(profile.ledger.unexplained_instructions), 0n); assert.equal(BigInt(profile.ledger.reported_instructions), BigInt(execution.instructions));
assert.equal(Buffer.from(module.module_sha256).toString('hex'), execution.module_hash); assert.equal(module.origin_map_truncated, true); assert.equal(module.instrumented_ranges.length, 262_144);
assert.throws(() => profileDetails({trace}), error => error instanceof assert.AssertionError && error.actual === true && error.expected === false);
const output = join(HERE, 'candidate-gate/operations-primary'); await mkdir(output);
await writeFile(join(output, 'results.json'), JSON.stringify({status: 'PRIMARY_PASS_DIAGNOSTIC_FAILED', rawRunStatus: 'FAIL', primaryQualification: 'PASS', diagnosticQualification: 'FAILED_MODULE_ORIGIN_MAP_CAP',
  rawFailure: {path: join(run, 'failure.json'), sha256: sha(failureBytes)}, rows: failure.rows, profiles: [], artifact: receipt.artifact, provenance: receipt.provenance,
  population: receipt.population, samples: receipt.samples, starts: receipt.starts, actualPrimaryCalls: calls,
  failedDiagnostic: {path: profilePath, sha256: sha(profileBytes), moduleOriginMapCap: 262_144, physicalAttributionComplete: false, ledger: profile.ledger},
  unrunChecks: ['Final operations-finished capacity observer', 'Remaining five bounded diagnostic profile pairs'], sourceEndCheck: 'Rechecked offline against exact start receipt',
  scope: 'All37 primary rows and1184 exact guest replies were already completed. Rechecked each oracle and raw complete instruction/page ledger; original strict profiler remains FAIL. No guest calls retried, no KEEP or rollback claim from this supplemental lane, no physical-attribution claim.'}, json, 2) + '\n', {flag: 'wx'});
console.log(JSON.stringify({status: 'PRIMARY_PASS_DIAGNOSTIC_FAILED', rows: 37, primaryCalls: calls, rawFailurePreserved: true, guestCallsRepeated: 0}));
