// Audit the canonical RRT Heavy16 workload, source closure and complete traces.
import assert from 'node:assert/strict';
import {readFile,readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import {resolve,join,basename} from 'node:path';
import {heavyArtifact,assertHeavyProfile,artifactOutputPath} from './artifact.mjs';
import {rechainFormat} from '../support/rechain-client.mjs';
const [runArg,buildArg,mode]=process.argv.slice(2);
assert.ok(runArg&&buildArg,'usage: node benches/rrt/tools/audit.mjs RUN_DIR ARTIFACT_DIR [--archived-metadata]');
assert.ok(mode===undefined||mode==='--archived-metadata');
const archivedMetadata=mode==='--archived-metadata';
const runDir=resolve(runArg),buildDir=resolve(buildArg);
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const load=async path=>JSON.parse(await readFile(path,'utf8'));
const launch=await load(join(runDir,'launch.json'));
const receipt=await load(join(runDir,'process-receipt.json'));
assert.equal(receipt.returncode,0);assert.equal(receipt.source_unchanged,true);assert.deepEqual(receipt.changed_inputs,[]);
const names=(await readdir(runDir)).filter(name=>name.startsWith('heavy-')&&name.endsWith('.json'));
assert.equal(names.length,1);
const resultBytes=await readFile(join(runDir,names[0]));
const packet=JSON.parse(resultBytes),run=packet.runs[0];
assert.equal(packet.runs.length,1);assert.equal(run.instructionProfile,null);
const recordedLoader=packet.manifest.harness.find(row=>row.path.endsWith('/native-memory-trace.mjs'));
assert.ok(recordedLoader);
const recordedBlockClient=packet.manifest.harness.find(row=>row.path.endsWith('/support/rechain-client.mjs'));
assert.ok(recordedBlockClient);
const declaredHashContracts=[...recordedBlockClient.source.matchAll(/block_hash:\s*'([^']+)'/g)].map(match=>match[1]);
assert.ok(declaredHashContracts.length,'The archived verifier must declare its block hash contract');
for(const row of packet.manifest.harness){
  assert.equal(sha(Buffer.from(row.source)),row.sha256);assert.equal(Buffer.byteLength(row.source),row.bytes);
  assert.equal(launch.source_before[row.path],row.sha256,'every runtime harness input was guarded');
}
const {summarizeTrace,normalizeExecution,traceInteger}=await import(`data:text/javascript;base64,${Buffer.from(recordedLoader.source).toString('base64')}`);
const manifestBytes=await readFile(join(buildDir,'manifest.json')),manifest=JSON.parse(manifestBytes);
const {sourceRoot:graphSourceRoot,wasmSha256,rawWasmSha256}=heavyArtifact(manifest);
const blockHashContract=rechainFormat(manifest).block_hash;
assert.ok(declaredHashContracts.includes(blockHashContract),'The archived verifier must declare the selected block hash contract');
assert.equal(sha(manifestBytes),launch.manifest_sha256);assert.equal(wasmSha256,launch.wasm_sha256);
assert.equal(packet.manifest.wasmSha256,launch.wasm_sha256);assert.equal(manifest.server.sha256,launch.server_sha256);
if(launch.auditor){
 assert.equal(launch.source_before[launch.auditor.path],launch.auditor.sha256,'recorded auditor was guarded');
 assert.equal(sha(await readFile(launch.auditor.path)),launch.auditor.sha256,'recorded auditor source is unchanged');
}
const omittedExecutables=[];
const executableHashes=new Set([wasmSha256,rawWasmSha256,
 manifest.canonicalBuild?.wasm_tool_sha256,manifest.blockVerifier.sha256]);
for(const row of manifest.outputs){
 let bytes;
 try {bytes=await readFile(artifactOutputPath(buildDir,manifest,row,archivedMetadata));}
 catch(error){
  if(!archivedMetadata||error.code!=='ENOENT'||!executableHashes.has(row.sha256))throw error;
  omittedExecutables.push(row);continue;
 }
 assert.equal(bytes.length,row.bytes);assert.equal(sha(bytes),row.sha256);
}
let sourceRows;
 sourceRows=JSON.parse(await readFile(join(buildDir,'reactor_cell.source-before.json'),'utf8'));
 assert.deepEqual(sourceRows,manifest.sources);
 const candidate=JSON.parse(gunzipSync(await readFile(join(buildDir,'reactor_cell.source-archive.json.gz'))));
 assert.equal(candidate.commit,manifest.commit);
 assert.deepEqual(candidate.files.map(row=>({path:candidate.recorded_build_root+row.path,bytes:row.bytes,sha256:row.sha256})),sourceRows);
 for(const row of candidate.files){const bytes=Buffer.from(row.contents_base64,'base64');assert.equal(bytes.length,row.bytes);assert.equal(sha(bytes),row.sha256);}
 const memory=await load(join(buildDir,'reactor_cell.memory.json'));
 assert.equal(memory.typed_root.contract,'cdk-rsx-closed-catalog-v1');
 assert.equal(memory.typed_root.admission_hook,'__cdk_rsx_memory_abi_admit');
 assert.equal(memory.typed_root.digest_check,'after-new-static-replay-before-retained-pointers');
 assert.equal(memory.typed_root.target_publication,'root-lifecycle-after-successful-conversion');
 assert.equal(memory.startup,'guard-bootstrap-and-clean-then-static-replay-then-catalog-admission');
 assert.equal(memory.upgrade_option,'wasm_memory_persistence=keep');assert.equal(memory.memory64,true);assert.equal(memory.pointer_width,64);
 assert.equal(memory.raw_methods.reactor_turn,'update');assert.equal(memory.raw_methods['<cdk-rsx internal> timer_executor'],'update');
 assertHeavyProfile(manifest.canonicalBuild);
 assert.equal(manifest.canonicalBuild.runtime,'typed-root');assert.equal(manifest.canonicalBuild.cargo_fingerprint,'content');

const nyxusGraphHashes={
  "benches/rrt/canister/src/workflows/child/child.takt.json": "03d787c6b1330ca8caab972812b34f8e693ed72d5c8e2f80694e8680effd84e2",
  "benches/rrt/canister/src/workflows/fanout/fanout.takt.json": "3f67a750871e23d9386653a79195b1854a0aa6ecce4767f2cade4829b62bdd0a",
  "benches/rrt/canister/src/workflows/local/local.takt.json": "f21a00fce632ddba898ee7c36be97f008a6d31e52b8f1b016e792317f6e54474",
  "benches/rrt/canister/src/workflows/parallel/parallel.takt.json": "62e772b4c47674a20ff71ecfba8ab643b56d8cf47bc0b65ccae2600f108250ca",
  "benches/rrt/canister/src/workflows/relay/relay.takt.json": "222c636ddc7e5d5c244f25ea5215ef49b693736eafcba264fad18dabf4368229",
  "benches/rrt/canister/src/workflows/scheduled/scheduled.takt.json": "504ca34aca7c532a489c306e5a9d0d39d37b4cbb4a49824a3cd86efa4052a07e",
  "benches/rrt/canister/src/workflows/sequence/sequence.takt.json": "8617737e1c24bb33475f89370efd9a75fd860715df053d2ee3a3a5fae3ac139d"
};
const graphHashes=nyxusGraphHashes;
for(const [path,hash] of Object.entries(graphHashes)){
 const row=sourceRows.find(row=>row.path===join(graphSourceRoot,path));assert.ok(row,`missing workload graph: ${path}`);assert.equal(row.sha256,hash,path);
}
const matchedSettings={
  "mode": "sustained",
  "workloadName": "heavy",
  "selectedKinds": [
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Fanout",
    "Relay",
    "Scheduled",
    "Child"
  ],
  "canisters": 16,
  "mixSize": 240,
  "roundMillis": 600,
  "crossSubnet": false,
  "budget": "500000000",
  "concurrency": 4096,
  "batchBytes": 1900000,
  "callbacks": 40,
  "rates": [
    1000
  ],
  "arrivalRounds": 30,
  "maxRounds": 1000,
  "batchSizes": [
    1024
  ],
  "dts": true,
  "benchmarkingInstructionLimits": false
};
for(const [key,value] of Object.entries(matchedSettings))assert.deepEqual(packet.manifest.configuration[key],value,key);
assert.equal(packet.manifest.configuration.nativeMemoryTracing,true);assert.equal(packet.manifest.configuration.nativeTraceScope,'complete');
const expectedWork = {ingressSubmitted: 18000, ingressRejected: 0, rootWorkflows: 18000,
  childWorkflows: 1200, totalWorkflows: 19200, workflowSteps: 594000, taskAttempts: 202800,
  processedEndpointMessages: 180000, dispatches: 27600, wireItems: 360000,
  reofferedFrames: 0, verifiedCanonicalBlocks: 1024, traps: 0};
for (const [key, value] of Object.entries(expectedWork)) assert.equal(Number(run[key]), value, key);
assert.equal(run.perCanister.length, 16);
for (const row of run.perCanister) {
  assert.equal(row.retryBytesMatch, true);
  assert.equal(row.reclaimPending, false);
  assert.equal(Number(row.queuedRequests),0);
  for (const key of ['rejected', 'pending', 'eventWaits']) assert.equal(Number(row[key]), 0);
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
const sum = (a, b) => {for (const key of fields) a[key] = traceInteger((BigInt(a[key])+BigInt(b[key])).toString());};
const phases = ['primary', 'completed'];
const traceDir = join(runDir, 'memory-trace/1000load-1024batch');
const indexes = Object.fromEntries(await Promise.all(phases.map(async phase => [phase, await load(join(traceDir, phase, 'index.json'))])));
for(const phase of phases)assert.equal(indexes[phase].format,'native-memory-trace-shards-v2');
const totals = Object.fromEntries(phases.map(phase => [phase, {replicated: blank(), discarded: blank()}]));
const functions = {}, seen = new Set();
for (let i = 0; i < 16; i++) {
  const file = indexes.completed.files[i], prior = indexes.primary.files[i];
  assert.equal(file.canisterId, prior.canisterId);
  assert.deepEqual(file.shards.slice(0,prior.shards.length),prior.shards);
  const byPhase=Object.fromEntries(phases.map(phase=>[phase,{replicated:blank(),discarded:blank()}]));
  let previous=-1;
  for(const [index,shard] of file.shards.entries()){
    const compressed = await readFile(join(traceDir, 'shards', basename(shard.path)));
    const raw = gunzipSync(compressed);
    assert.equal(sha(compressed), shard.gzipSha256);
    assert.equal(sha(raw), shard.rawSha256); assert.equal(raw.length, shard.rawBytes);
    const trace=JSON.parse(raw),summary=summarizeTrace(trace);
    assert.equal(trace.server_generation,indexes.completed.identity.serverGeneration);
    assert.equal(trace.server_binary_hash,indexes.completed.identity.serverBinaryHash);
    assert.equal(trace.truncated,false);assert.equal(Number(trace.dropped_executions),0);
    assert.equal(Number(trace.dropped_instructions),0);assert.equal(trace.dropped_instructions_incomplete,false);
    if(summary.firstSequence!==null)assert.ok(summary.firstSequence>previous);
    if(summary.lastSequence!==null)previous=summary.lastSequence;
    for(const original of trace.executions){
      const row=normalizeExecution(original);
      assert.equal(row.module_hash_kind,'installed_uncompressed_sha256');
      assert.equal(row.module_hash,wasmSha256,'every execution uses the exact qualified artifact');
      assert.ok(!seen.has(row.sequence_number));seen.add(row.sequence_number);
      for(const [start,end]of[...row.accessed_pages,...row.dirty_pages])assert.ok(start>=0&&end<=row.wasm_memory_size);
      for(const [start,end]of row.dirty_pages)assert.ok(row.accessed_pages.some(([a,b])=>a<=start&&end<=b));
      const count=ranges=>ranges.reduce((n,[a,b])=>n+b-a,0);
      assert.equal(row.page_access_instructions,80000*(count(row.accessed_pages)+count(row.dirty_pages)));
      assert.ok(row.page_access_instructions<=row.instructions);
      if(row.dirty_pages_tracked&&!row.api_type.includes('query')&&!row.api_type.includes('inspect'))
        sum(functions[row.function]??=blank(),summarizeTrace({format_version:2,wasm_page_size:65536,executions:[row]}).replicated);
    }
    for(const bucket of ['replicated','discarded']){
      assert.deepEqual(summary[bucket],shard[bucket]);sum(byPhase.completed[bucket],summary[bucket]);
      if(index<prior.shards.length)sum(byPhase.primary[bucket],summary[bucket]);
    }
  }
  for (const phase of phases) {
    const summary=byPhase[phase],expected=indexes[phase].files[i];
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
const fleetMemory = Object.fromEntries(['wasm_memory_size', 'stable_memory_size'].map(key => [key,
  run.resourcesAfterDrain.rows.reduce((n, row) => n + Number(row.memory_metrics[key]), 0)]));
console.log(JSON.stringify({status:'PASS',source_commit:manifest.commit??launch.source_commit??null,implementation_family:'rrt',
 source_root:graphSourceRoot,persistence:'typed-root KEEP',build_manifest_format:manifest.format,
 auditor_sha256:sha(await readFile(import.meta.filename)),recorded_auditor:launch.auditor??null,
 artifact_output_verification:omittedExecutables.length?'metadata-only; executable bytes omitted from archive':'all output bytes',
 omitted_executables:omittedExecutables,
 artifact_sha256:wasmSha256,block_hash_contract:blockHashContract,source_closure_sha256:sha(JSON.stringify(sourceRows)),result_sha256:sha(resultBytes),loader_sha256:recordedLoader.sha256,
 build_input_files:sourceRows.length,pinned_workflow_graphs:Object.keys(graphHashes).length,
 ledger_results:run.perCanister.map(({counts,total,lastCaller,admitted,fingerprints}) =>
   ({counts,total,lastCaller,admitted,fingerprints})),
 exact_work:expectedWork,checked_trace_rows:seen.size,primary:totals.primary,complete:totals.completed,tail,functions,
 primary_rounds:run.rounds,tail_rounds:run.maintenanceTail.rounds,complete_rounds:run.completedWithMaintenance.rounds,
 primary_millis:run.simulatedMillis,primary_wall_millis:run.wallMillis,process_host_seconds:receipt.process_host_seconds,
 complete_millis:run.completedWithMaintenance.simulatedMillis,complete_cycles:run.completedWithMaintenance.cyclesCharged,
 simulated_throughput:{primary_steps_per_second:run.workflowStepsPerSimulatedSecond,
  primary_endpoints_per_second:run.endpointMessagesPerSimulatedSecond,primary_dispatches_per_second:run.dispatchesPerSimulatedSecond,
  complete_steps_per_second:expectedWork.workflowSteps*1000/run.completedWithMaintenance.simulatedMillis,
  complete_workflows_per_second:expectedWork.totalWorkflows*1000/run.completedWithMaintenance.simulatedMillis},
 physical_calls:Number(run.physicalCalls),workflow_latency_millis:run.latencyMillis,
 root_latency_millis:run.rootLatencyMillis,queue_delay_millis:run.queueDelayMillis,memory_after_drain:fleetMemory,
 caveats:['Finished replicated entries include the normal maintenance tail; aborted DTS attempts and scheduler-only accounting are absent.',
 'Grown logical memory is not live payload or resident RAM; throughput is simulated IC time, not mainnet throughput.']},null,2));
