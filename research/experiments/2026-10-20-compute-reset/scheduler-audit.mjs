// Audit an ordinary candidate using the run's archived, trusted trace loader.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import {execFileSync} from 'node:child_process';
import {resolve, join, basename} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const [runArg, buildArg] = process.argv.slice(2);
assert.ok(runArg && buildArg, 'usage: node scheduler-audit.mjs RUN_DIR BUILD_EVIDENCE_DIR');
const runDir = resolve(runArg), buildDir = resolve(buildArg);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const load = async path => JSON.parse(await readFile(path, 'utf8'));
const launch = await load(join(runDir, 'launch.json'));
const receipt = await load(join(runDir, 'process-receipt.json'));
assert.equal(receipt.returncode, 0);
assert.equal(receipt.source_unchanged, true);
assert.deepEqual(receipt.changed_inputs, []);
const {readdir} = await import('node:fs/promises');
const names = (await readdir(runDir)).filter(name => name.startsWith('heavy-') && name.endsWith('.json'));
assert.equal(names.length, 1);
const resultBytes = await readFile(join(runDir, names[0]));
const packet = JSON.parse(resultBytes), run = packet.runs[0];
assert.equal(packet.runs.length, 1);
assert.equal(run.instructionProfile, null);
const recordedLoader = packet.manifest.harness.find(row => row.path.endsWith('/native-memory-trace.mjs'));
assert.ok(recordedLoader);
for (const row of packet.manifest.harness) {
  assert.equal(sha(Buffer.from(row.source)), row.sha256);
  assert.equal(Buffer.byteLength(row.source), row.bytes);
  if (row.path in launch.source_before) assert.equal(launch.source_before[row.path], row.sha256);
}
const {summarizeTrace} = await import(`data:text/javascript;base64,${Buffer.from(recordedLoader.source).toString('base64')}`);
const manifestBytes = await readFile(join(buildDir, 'fourcans/manifest.json')).catch(async () => readFile(join(buildDir, 'manifest.json')));
const manifest = JSON.parse(manifestBytes);
assert.equal(sha(manifestBytes), launch.manifest_sha256);
const staticRoot = manifest.format === 'srrt-static-root-artifacts-v1';
const typedRoot = manifest.format === 'srrt-typed-root-artifacts-v2';
const nativeRoot = staticRoot || typedRoot;
assert.equal((nativeRoot ? manifest.features : manifest.canonicalBuild.features).length, 0);
const artifact = manifest.outputs.find(row => basename(row.path) === 'reactor_cell.wasm');
assert.equal(artifact.sha256, launch.wasm_sha256);
assert.equal(launch.wasm_sha256, packet.manifest.wasmSha256);
assert.equal(manifest.server.sha256, launch.server_sha256);
let candidate;
if (nativeRoot) {
  assert.equal(manifest.implementation, typedRoot ? 'srrt-typed-native-module-tree' : 'srrt-closed-native-root');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.wasmSha256, launch.wasm_sha256);
  assert.equal(manifest.publicWireEqual, true);
  if (typedRoot) assert.deepEqual(manifest.lifecycle, {
    closedCompiledCatalogRequired: true, explicitVersionConversionRequired: true,
    fullBusinessAndTransportDrainRequired: true, registeredTransientRootsRequired: true,
    arbitraryRustPrivateLayoutsRejected: true, persistentModuleOwnership: 'move-only tree'});
  else assert.deepEqual(manifest.lifecycle, {sameRawArtifactKeepOnly: true,
    fullBusinessAndTransportDrainRequired: true, nativeRustLayoutIsNotAnUpgradeAbi: true,
    unreachableTransientAllocationsLeakOnKeep: true});
  const sourceBytes = await readFile(join(buildDir, 'source-before.json'));
  const savedSources = manifest.outputs.find(row => basename(row.path) === 'source-before.json');
  assert.equal(sha(sourceBytes), savedSources.sha256);
  assert.equal(sourceBytes.length, savedSources.bytes);
  const sourceRows = JSON.parse(sourceBytes);
  assert.deepEqual(sourceRows, manifest.sources);
  candidate = JSON.parse(gunzipSync(await readFile(join(buildDir, 'source-archive.json.gz'))));
  assert.equal(candidate.commit, manifest.commit);
  assert.deepEqual(candidate.files.map(row => ({path: candidate.recorded_build_root + row.path,
    sha256: row.sha256, bytes: row.bytes})), sourceRows);
  const wireBytes = await readFile(join(buildDir, 'reactor_cell.wire.json'));
  assert.equal(sha(wireBytes), manifest.publicWireReference.sha256);
  assert.equal(sha(wireBytes), manifest.outputs.find(row => basename(row.path) === 'reactor_cell.wire.json').sha256);
  const memoryBytes = await readFile(join(buildDir, 'reactor_cell.memory.json'));
  assert.equal(sha(memoryBytes), manifest.outputs.find(row => basename(row.path) === 'reactor_cell.memory.json').sha256);
  const memory = JSON.parse(memoryBytes);
  const raw = manifest.outputs.find(row => basename(row.path) === 'reactor_cell.raw.wasm');
  assert.ok(raw);
  if (typedRoot) {
    assert.equal(memory.static_root, undefined);
    assert.equal(memory.typed_root.contract, 'srrt-closed-catalog-v1');
    assert.equal(memory.typed_root.admission_hook, '__srrt_abi_admit');
    assert.equal(memory.typed_root.digest_check, 'after-new-static-replay-before-retained-pointers');
    assert.equal(memory.typed_root.target_publication, 'root-lifecycle-after-successful-conversion');
    assert.equal(memory.startup, 'guard-bootstrap-and-clean-then-static-replay-then-catalog-admission');
    assert.equal(memory.upgrade_option, 'wasm_memory_persistence=keep');
  } else {
    assert.equal(memory.static_root.same_raw_artifact_only, true);
    assert.equal(memory.static_root.raw_sha256, raw.sha256);
    assert.equal(Buffer.from(memory.static_root.digest).toString('hex'), raw.sha256);
  }
  assert.equal(memory.memory64, true);
  assert.equal(memory.pointer_width, 64);
  assert.equal(memory.raw_methods.reactor_turn, 'update');
  assert.equal(memory.raw_methods['<cdk-rsx internal> timer_executor'], 'update');
  assert.equal(manifest.wasmProfile.optLevel, 3);
  assert.equal(manifest.wasmProfile.lto, 'thin');
  assert.equal(manifest.wasmProfile.codegenUnits, 1);
  assert.equal(manifest.wasmProfile.panic, 'abort');
  assert.equal(manifest.wasmProfile.debugAssertions, false);
} else {
  const buildReceipt = await load(join(buildDir, 'source-build-receipt.json'));
  assert.equal(buildReceipt.returncode, 0);
  assert.equal(buildReceipt.source_unchanged_during_build, true);
  assert.equal(buildReceipt.server_unchanged, true);
  assert.deepEqual(buildReceipt.changed_inputs, []);
  assert.equal(buildReceipt.wasm_sha256, launch.wasm_sha256);
  const snapshot = await readFile(join(buildDir, 'source-before.json.gz'));
  assert.equal(sha(snapshot), buildReceipt.source_snapshot_sha256);
  candidate = JSON.parse(gunzipSync(snapshot));
}
const controlPacket = await load(join(root, 'research/experiments/2026-10-20-motoko-current/summary.json'));
const control = controlPacket.rsx;
const oldSources = JSON.parse(gunzipSync(await readFile(join(root, 'research/experiments/2026-10-20-motoko-current/rsx/build/source-before.json.gz'))));
const oldByPath = new Map(oldSources.files.map(row => [row.path, row.sha256]));
const changed = [], added = [];
for (const row of candidate.files) {
  assert.equal(sha(Buffer.from(row.contents_base64, 'base64')), row.sha256);
  if (!oldByPath.has(row.path)) added.push(row.path);
  else if (oldByPath.get(row.path) !== row.sha256) changed.push(row.path);
}
const candidateByPath = new Map(candidate.files.map(row => [row.path, row.sha256]));
const removed = oldSources.files.map(row => row.path).filter(path => !candidateByPath.has(path));
const completionCoalesced = candidate.commit === 'b0c6aa7222da523b003d456d281ea6b7de35133d';
const reviewedCompletionReactor = new Map(completionCoalesced ? [
  ['rrt/crates/cdk-rsx-reactor/README.md', '0738114e3b0ae0822233afa8a06b46974abc0156d499a5c7478cdc32754724bd'],
  ['rrt/crates/cdk-rsx-reactor/src/transport.rs', 'ad500c46fe4e3bd42669b1bbb65435e53b76d663a5709a8202e0f1cdaf8db6d3'],
] : []);
const inventoryOmissions = [];
for (const path of nativeRoot ? [] : removed) {
  // The region's serial coordinator intentionally does not inventory the old
  // parallel coordinator. This is not permission to omit executable inputs:
  // verify the exact unused file from the frozen commit and report the gap.
  assert.equal(path, 'ver1/research/experiments/build-parallel/build-parallel.py',
    `Unreviewed source-inventory omission: ${path}`);
  const buildLaunch = await load(join(buildDir, 'launch.json'));
  assert.equal(buildLaunch.command[0], 'python3');
  assert.equal(buildLaunch.command[1], 'ver1/tools/build-app.py');
  assert.ok(!buildLaunch.command.includes(path));
  const supplement = await load(join(buildDir, 'source-inventory-supplement.json')).catch(error => {
    if (error.code !== 'ENOENT') throw error;
    return null;
  });
  let committed;
  if (supplement) {
    assert.equal(supplement.format, 'audited-unused-build-coordinator-v1');
    assert.equal(supplement.source_commit, candidate.commit);
    assert.equal(supplement.path, path);
    assert.equal(supplement.original_build_guarded_input, false);
    committed = Buffer.from(supplement.contents_base64, 'base64');
    assert.equal(sha(committed), supplement.sha256);
  } else {
    committed = execFileSync('git', ['show', `${candidate.commit}:${path}`], {cwd: root});
  }
  assert.equal(sha(committed), oldByPath.get(path), 'Omitted coordinator changed');
  inventoryOmissions.push({path, sha256: sha(committed),
    evidence: 'Unchanged in frozen Git commit; not invoked by the recorded serial canonical build.'});
}
let matchedGraphs = 0;
for (const [path, digest] of oldByPath) {
  if (nativeRoot && path.startsWith('rrt/bench/fourcans/') && path.endsWith('.takt.json')) {
    const replacement = path.replace('rrt/bench/fourcans/',
      'research/experiments/2026-10-20-minimal-runtime/prototype/bench/fourcans/');
    assert.equal(candidateByPath.get(replacement), digest, `Unchanged rewritten graph: ${path}`);
    matchedGraphs++;
  } else if (!nativeRoot && (path.endsWith('.takt.json') || path.startsWith('rrt/crates/cdk-rsx-reactor/'))) {
    // Exactly the independently reviewed mailbox mapper and its documentation
    // change in this frozen candidate; every other Reactor file stays pinned.
    assert.equal(candidateByPath.get(path), reviewedCompletionReactor.get(path) ?? digest,
      `Pinned graph/Reactor source: ${path}`);
  }
}
if (nativeRoot) assert.equal(matchedGraphs, 7);
for (const [key, expected] of Object.entries(controlPacket.matched_settings)) {
  assert.deepEqual(packet.manifest.configuration[key], expected, key);
}
const expectedWork = {ingressSubmitted: 18000, ingressRejected: 0, rootWorkflows: 18000,
  childWorkflows: 1200, totalWorkflows: 19200, workflowSteps: 594000, taskAttempts: 202800,
  processedEndpointMessages: 180000, dispatches: 27600, wireItems: 360000,
  reofferedFrames: 0, verifiedCanonicalBlocks: 1024, traps: 0};
for (const [key, value] of Object.entries(expectedWork)) assert.equal(Number(run[key]), value, key);
assert.equal(run.perCanister.length, 16);
for (const row of run.perCanister) {
  assert.equal(row.retryBytesMatch, true);
  assert.equal(row.reclaimPending, false);
  for (const key of ['rejected', 'queuedRequests', 'pending', 'eventWaits']) assert.equal(Number(row[key]), 0);
  for (const key of ['outgoing', 'incoming', 'completions', 'activeCalls']) assert.equal(Number(row.transport[key]), 0);
  for (const key of ['ready', 'callbackUnits', 'permits', 'immediateArmed']) assert.equal(Number(row.scheduler[key]), 0);
  assert.equal(Number(row.workflow.failed), 0);
  assert.equal(Number(row.workflow.failedExecutions), 0);
  assert.equal(Number(row.metrics.callFailures), 0);
  assert.equal(Number(row.metrics.duplicateFrames), 0);
}
const fleet = path => run.perCanister.reduce((n, row) => n + Number(path.reduce((v, key) => v[key], row)), 0);
for (const [path, expected] of [[['admitted'], 18000], [['workflow', 'succeeded'], 19200],
  [['workflow', 'completed'], 594000], [['workflow', 'attempts'], 202800],
  [['metrics', 'acceptedFrames'], 360000], [['total'], 27600]]) assert.equal(fleet(path), expected);
for (const field of ['sentBatches', 'receivedBatches', 'acknowledgements']) assert.equal(fleet(['metrics', field]), Number(run.physicalCalls));
assert.equal(run.maintenanceTail.finished, true);
if (run.maintenanceTail.samples.length) {
  assert.deepEqual(run.maintenanceTail.samples.at(-1).quiescent, Array(16).fill(true));
} else {
  // Already published and quiescent at primary drain: the unchanged harness
  // intentionally advances no round. Prove that zero tail, rather than assume it.
  const tail = run.maintenanceTail;
  for (const key of ['rounds', 'simulatedMillis', 'cyclesCharged']) assert.equal(Number(tail[key]), 0);
  assert.equal(tail.timeAfter, tail.timeBefore);
  assert.deepEqual(tail.balancesAfter, tail.balancesBefore);
  assert.deepEqual(tail.certifiedThroughBefore.map(Number), Array(16).fill(1724));
  assert.deepEqual(tail.storeReclamationBefore, Array(16).fill(false));
  assert.deepEqual(tail.perCanisterBefore, run.perCanister);
  assert.deepEqual(tail.perCanister, run.perCanister);
}
assert.deepEqual(run.maintenanceTail.traps, []);
assert.deepEqual(run.maintenanceTail.certifiedThrough.map(Number), Array(16).fill(1724));
assert.deepEqual(run.maintenanceTail.storeReclamationAfter, Array(16).fill(false));
const fields = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors'];
const blank = () => Object.fromEntries(fields.map(key => [key, 0]));
const sum = (a, b) => {for (const key of fields) a[key] += b[key];};
const phases = ['primary', 'completed'];
const traceDir = join(runDir, 'memory-trace/1000load-1024batch');
const indexes = Object.fromEntries(await Promise.all(phases.map(async phase => [phase, await load(join(traceDir, phase, 'index.json'))])));
const totals = Object.fromEntries(phases.map(phase => [phase, {replicated: blank(), discarded: blank()}]));
const functions = {}, seen = new Set();
for (let i = 0; i < 16; i++) {
  const file = indexes.completed.files[i], prior = indexes.primary.files[i];
  assert.equal(file.canisterId, prior.canisterId);
  const compressed = await readFile(join(traceDir, 'completed', basename(file.path)));
  const raw = gunzipSync(compressed);
  assert.equal(sha(compressed), file.gzipSha256);
  assert.equal(sha(raw), file.rawSha256);
  assert.equal(raw.length, file.rawBytes);
  const trace = JSON.parse(raw);
  for (const row of trace.executions) {
    assert.ok(!seen.has(row.sequence_number)); seen.add(row.sequence_number);
    for (const [start, end] of [...row.accessed_pages, ...row.dirty_pages]) assert.ok(start >= 0 && end <= row.wasm_memory_size);
    for (const [start, end] of row.dirty_pages) assert.ok(row.accessed_pages.some(([a, b]) => a <= start && end <= b));
    const count = ranges => ranges.reduce((n, [a, b]) => n + b - a, 0);
    assert.equal(row.page_access_instructions, 80000 * (count(row.accessed_pages) + count(row.dirty_pages)));
    assert.ok(row.page_access_instructions <= row.instructions);
    if (row.dirty_pages_tracked && !row.api_type.includes('query') && !row.api_type.includes('inspect')) {
      sum(functions[row.function] ??= blank(), summarizeTrace({wasm_page_size: 65536, executions: [row]}).replicated);
    }
  }
  for (const phase of phases) {
    const selected = phase === 'completed' ? trace : {...trace, executions: trace.executions.filter(row => row.sequence_number <= prior.lastSequence)};
    const summary = summarizeTrace(selected), expected = indexes[phase].files[i];
    for (const bucket of ['replicated', 'discarded']) {
      assert.deepEqual(summary[bucket], expected[bucket]);
      sum(totals[phase][bucket], summary[bucket]);
    }
  }
}
for (const phase of phases) for (const bucket of ['replicated', 'discarded']) assert.deepEqual(totals[phase][bucket], indexes[phase][bucket]);
const tail = Object.fromEntries(fields.map(key => [key, totals.completed.replicated[key] - totals.primary.replicated[key]]));
assert.deepEqual(tail, run.nativeMemoryTrace.tail);
assert.equal(totals.completed.replicated.errors, 0);
const memory = Object.fromEntries(['wasm_memory_size', 'stable_memory_size'].map(key => [key,
  run.resourcesAfterDrain.rows.reduce((n, row) => n + Number(row.memory_metrics[key]), 0)]));
const delta = (a, b) => ({absolute: a - b, percent: (a / b - 1) * 100});
let immediateSchedulerComparison = null;
if (completionCoalesced) {
  const prior = await load(join(root, 'research/experiments/2026-10-20-compute-reset/scheduler-audit.json'));
  assert.equal(prior.status, 'PASS');
  assert.equal(prior.artifact_sha256, '266a24853df3bfdd5adecb6ac43d05628e7c1abbd2f7ac6a8b6a88813212c522');
  assert.equal(prior.result_sha256, 'fc6e9433db4d6d7a8d31a10fb16dc0d23f4bca8198aacd28e813dd1a4d397f8e');
  const priorSources = JSON.parse(gunzipSync(await readFile(join(root,
    'research/experiments/2026-10-20-compute-reset/scheduler-build/source-before.json.gz'))));
  const priorByPath = new Map(priorSources.files.map(row => [row.path, row.sha256]));
  const changed = candidate.files.filter(row => priorByPath.has(row.path) && priorByPath.get(row.path) !== row.sha256).map(row => row.path);
  assert.deepEqual(changed, ['rrt/crates/cdk-rsx-reactor/README.md',
    'rrt/crates/cdk-rsx-reactor/src/transport.rs', 'rrt/crates/cdk-rsx-takt/src/engine.rs',
    'rrt/crates/cdk-rsx-takt/src/types.rs', 'rrt/crates/cdk-rsx-takt/tests/reactor_addresses.rs']);
  immediateSchedulerComparison = {artifact_sha256: prior.artifact_sha256,
    source_delta: changed, instructions: delta(totals.completed.replicated.instructions, prior.complete.replicated.instructions),
    heap_page_instructions: delta(totals.completed.replicated.pageAccessInstructions, prior.complete.replicated.pageAccessInstructions),
    remaining_instructions: delta(totals.completed.replicated.instructions - totals.completed.replicated.pageAccessInstructions,
      prior.complete.replicated.instructions - prior.complete.replicated.pageAccessInstructions),
    complete_rounds: delta(run.completedWithMaintenance.rounds, prior.complete_rounds),
    wasm_memory_bytes: delta(memory.wasm_memory_size, prior.memory_after_drain.wasm_memory_size)};
}
console.log(JSON.stringify({status: 'PASS', source_commit: candidate.commit, build_input_files: candidate.files.length,
  build_manifest_format: manifest.format, lifecycle_contract: nativeRoot ? manifest.lifecycle : null,
  artifact_sha256: launch.wasm_sha256, result_sha256: sha(resultBytes), loader_sha256: recordedLoader.sha256,
  recorded_original_run_guard_inputs: Object.keys(launch.source_before).length,
  source_delta_from_af2: {changed, added, removed_from_snapshot: removed,
    rewritten_prototype: nativeRoot, byte_identical_mapped_workflow_graphs: matchedGraphs,
    reviewed_completion_reactor_changes: [...reviewedCompletionReactor],
    verified_inventory_omissions: inventoryOmissions}, exact_work: expectedWork, checked_trace_rows: seen.size,
  primary: totals.primary, complete: totals.completed, tail, functions,
  complete_rounds: run.completedWithMaintenance.rounds, complete_millis: run.completedWithMaintenance.simulatedMillis,
  primary_rounds: run.rounds, tail_rounds: run.maintenanceTail.rounds,
  complete_cycles: run.completedWithMaintenance.cyclesCharged, physical_calls: Number(run.physicalCalls),
  workflow_latency_millis: run.latencyMillis, memory_after_drain: memory,
  change_from_af2: {instructions: delta(totals.completed.replicated.instructions, control.complete.instructions),
    heap_page_instructions: delta(totals.completed.replicated.pageAccessInstructions, control.complete.pageAccessInstructions),
    remaining_instructions: delta(totals.completed.replicated.instructions - totals.completed.replicated.pageAccessInstructions, control.complete.residualInstructions),
    complete_rounds: delta(run.completedWithMaintenance.rounds, control.complete_rounds),
    wasm_memory_bytes: delta(memory.wasm_memory_size, control.memory_after_drain.wasm_memory_size)},
  change_from_current_motoko: {instructions: delta(totals.completed.replicated.instructions, controlPacket.motoko.complete.instructions),
    complete_rounds: delta(run.completedWithMaintenance.rounds, controlPacket.motoko.complete_rounds)},
  change_from_immediate_scheduler: immediateSchedulerComparison,
  caveats: ['Archived receipts preserve the original unchanged-source/binary guard; historical replay does not require those live files.',
    'Finished replicated entries include the normal tail; aborted DTS attempts and scheduler-only accounting are absent.',
    'Memory is grown logical capacity, not live payload or resident RAM; one run per ordinary artifact.']}, null, 2));
