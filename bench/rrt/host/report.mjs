import {profileReport} from './profile.mjs';

export function report({manifest, runs}) {
  const {roundMillis, crossSubnet, canisters = 4} = manifest.configuration;
  const seconds = millis => millis == null ? 'unavailable' : (millis / 1000).toFixed(2);
  return [
    `# ${canisters}-canister Reactor workload`, '', manifest.scope, '',
    ...(manifest.build ? [`Implementation: ${manifest.implementation}. Raw Wasm SHA-256: \`${manifest.wasmSha256}\`. Exact build identity is retained in the JSON manifest.`, ''] : []),
    `PocketIC: ${manifest.pocketIc}; DTS enabled; benchmarking instruction limits disabled${manifest.configuration.replicaRoundInstructions || manifest.configuration.replicaNonDtsInstructions ? '; explicit replica instruction overrides recorded below' : ''}; ${crossSubnet ? `${canisters} application subnets` : 'one application subnet'}.`,
    `One tick = one execution round; rates below assume ${roundMillis} ms per round. Includes both request and result batches.`, '',
    `Reactor instruction budget: ${manifest.configuration.budget}; batch byte limit: ${manifest.configuration.batchBytes}; callback units: ${manifest.configuration.callbacks} (four reserved for control); workflow concurrency: ${manifest.configuration.concurrency}.`, '',
    ...(runs.some(r => r.processedEndpointMessages !== undefined) ? [
      '| Ingress/s offered | Batch items | Processed endpoint messages | Endpoint messages/s (whole run) | Blocks/s (whole run) | Endpoint messages/s (after warm-up, during arrivals) | Blocks/s (after warm-up, during arrivals) |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.map(r => `| ${r.ingressPerSecond ?? 'burst'} | ${r.batchItems} | ${r.processedEndpointMessages} | ${r.endpointMessagesPerSimulatedSecond.toFixed(2)} | ${r.dispatchesPerSimulatedSecond.toFixed(2)} | ${r.steadyArrivals.endpointMessagesPerSecond.toFixed(2)} | ${r.steadyArrivals.blocksPerSecond.toFixed(2)} |`), '',
      manifest.endpointMessages, '',
    ] : []),
    ...(runs.some(r => r.workflowSteps !== undefined) ? [
      'A step is one completed graph-state visit, including control and terminal nodes. Parallel branches and child workflows count separately; retries remain attempts of the same visit. Engine counters exclude Reactor delivery, cleanup and scheduler bookkeeping.', '',
      '| Ingress/s offered | Ingress total | Batch items | Completed steps | Steps/s (whole run) | Steps/s (during arrivals) | Requests awaiting start at feed end | Workflows pending at feed end | Drain after arrivals (s) | Rejected ingress |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.map(r => `| ${r.ingressPerSecond ?? 'burst'} | ${r.ingressSubmitted} | ${r.batchItems} | ${r.workflowSteps} | ${r.workflowStepsPerSimulatedSecond.toFixed(2)} | ${r.duringArrivals.stepsPerSecond.toFixed(2)} | ${r.duringArrivals.ingressBacklog} | ${r.duringArrivals.pendingWorkflows} | ${(r.drainMillis / 1000).toFixed(1)} | ${r.ingressRejected} |`), '',
      'Arrival-period rates include warm-up. Whole-run rates include the final drain. Workflow latency runs from engine admission to completion. For deferred ingress, the additional root latency below includes the durable request queue; neither includes waiting in the IC ingress queue. Latencies cover retained executions, with sample/total counts recorded in JSON.', '',
    ] : []),
    ...(runs.some(r => r.deferredAdmission) ? [
      '| Batch items | Completed roots sampled | Request-to-completion p50 (s) | p95 (s) | Maximum (s) | Queue wait p50 (s) | p95 (s) |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.deferredAdmission).map(r => `| ${r.batchItems} | ${r.rootLatencyMillis.samples}/${r.rootLatencyMillis.total} | ${seconds(r.rootLatencyMillis.p50)} | ${seconds(r.rootLatencyMillis.p95)} | ${seconds(r.rootLatencyMillis.maximum)} | ${seconds(r.queueDelayMillis.p50)} | ${seconds(r.queueDelayMillis.p95)} |`), '',
      'Each ingress still submits one request and returns one receipt ID. Reactor starts queued work later; receipt and execution IDs are distinct. Read-only receipt inspection occurs after the measured drain without advancing replica rounds.', '',
    ] : []),
    ...(runs.some(r => r.instructions) ? [
      '| Ingress/s offered | Batch items | Accounted instructions/step (M) | Mean instructions/round (B) | Peak accounted round (B) | Peak last-message GC sample (M) | Peak heap/canister (MiB) |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.instructions).map(r => `| ${r.ingressPerSecond ?? 'burst'} | ${r.batchItems} | ${(r.instructions.perCompletedStep / 1e6).toFixed(2)} | ${(r.instructions.meanPerRound / 1e9).toFixed(2)} | ${(r.instructions.peakAccountedRound / 1e9).toFixed(2)} | ${(r.instructions.peakLastMessageCollectorInstructions / 1e6).toFixed(2)} | ${(r.instructions.peakHeapBytes / 1048576).toFixed(1)} |`), '',
      manifest.instructions, '',
    ] : []),
    ...(runs.some(r => r.nativeMemoryTrace?.window) ? [
      '| Batch items | Trace start rounds | Complete entries in cohort | Cohort instructions (B) | Cohort heap-page component (B) | Completed steps during window |',
      '| ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.nativeMemoryTrace?.window).map(r => {
        const {window, cohort} = r.nativeMemoryTrace, totals = cohort?.replicated;
        return `| ${r.batchItems} | ${window.startRound}–${window.startRound + window.rounds - 1} | ${totals?.executions ?? 'pending export'} | ${totals ? (totals.instructions / 1e9).toFixed(6) : 'pending export'} | ${totals ? (totals.pageAccessInstructions / 1e9).toFixed(6) : 'pending export'} | ${window.completedWorkDelta?.completedSteps ?? 'incomplete'} |`;
      }), '',
      'Native host traces cover entries selected at execution start during the bounded round window; the final export includes selected DTS entries that finish later. These are cohort instruction totals, not whole-workload totals. Fixed rounds can complete different work across candidates; boundary counters remain in JSON. Query, inspect and composite-query callback rows are excluded from replicated totals. Heap page charges are included in complete instructions. No Wasm observer is installed.', '',
    ] : []),
    ...(runs.some(r => r.nativeMemoryTrace?.scope === 'complete') ? [
      '| Batch items | Primary native instructions (B) | Primary heap-page component (B) | Tail native instructions | Primary + tail instructions (B) | Primary + tail heap-page component (B) |',
      '| ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.nativeMemoryTrace?.scope === 'complete').map(r => {
        const trace = r.nativeMemoryTrace, primary = trace.primary.replicated;
        const completed = trace.completedWithMaintenance?.replicated;
        return `| ${r.batchItems} | ${(primary.instructions / 1e9).toFixed(6)} | ${(primary.pageAccessInstructions / 1e9).toFixed(6)} | ${trace.tail?.instructions ?? 'pending'} | ${completed ? (completed.instructions / 1e9).toFixed(6) : 'pending'} | ${completed ? (completed.pageAccessInstructions / 1e9).toFixed(6) : 'pending'} |`;
      }), '',
      'Complete native tracing starts before the primary workload and stops after normal publication/maintenance. Setup and subsequent management inspection are excluded. Primary snapshots retain totals; only the final completed raw trace is archived. Query, inspect and composite-query callbacks are excluded from replicated totals. Error attempts remain counted and separately identified. Heap page charges are included in complete instructions, not additive. Aborted DTS attempts are not emitted; zero recorded errors does not establish their absence. These are finished replicated-entry totals, not a proof of all scheduler-billed instructions. Full capture is opt-in; the bounded round window is the default.', '',
    ] : []),
    ...(runs.some(r => r.instructions === null && !r.nativeMemoryTrace) ? [
      'Complete asynchronous workload instructions are unavailable for the Rust artifact. Update-export timers do not include all timer/callback executions; no cycle-to-instruction estimate is substituted.', '',
    ] : []),
    ...profileReport(runs),
    '| Roots | Batch items | Dispatches | Rounds | Cross-canister calls | Messages (requests + acks) | Calls saved vs one-item protocol | Workflow/s (simulated) |',
    '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
    ...runs.map(r => `| ${r.rootWorkflows} | ${r.batchItems} | ${r.dispatches} | ${r.rounds} | ${r.physicalCalls} | ${r.crossCanisterMessages} | ${r.callsSaved} | ${r.workflowsPerSimulatedSecond.toFixed(2)} |`), '',
    'Logical requests count selector requests, dispatch requests and child starts. Physical messages count cross-canister batch calls and their acknowledgements, including reverse result batches. Lower physical msg/s can accompany higher useful throughput because batching removes messages.', '',
    '| Roots | Batch items | Logical requests/s | Physical IC msg/s | Dispatches/s | Cycles charged |',
    '| ---: | ---: | ---: | ---: | ---: | ---: |',
    ...runs.map(r => `| ${r.rootWorkflows} | ${r.batchItems} | ${r.logicalRequestsPerSimulatedSecond.toFixed(2)} | ${r.crossCanisterMessagesPerSimulatedSecond.toFixed(2)} | ${r.dispatchesPerSimulatedSecond.toFixed(2)} | ${r.cyclesCharged} |`), '',
    ...(runs.some(r => r.maintenanceTail) ? [
      'The tables above preserve the primary workload boundary. The separate tail below uses ordinary 600 ms ticks until all committed blocks are certified and scheduled app/transport/region maintenance is quiet. It makes no forced collector or publication calls. Subthreshold region debt is retained in JSON.', '',
      '| Batch items | Tail completed | Extra rounds | Extra cycles | Extra complete-entry instructions | Primary + tail rounds | Primary + tail cycles | Primary + tail complete-entry instructions |',
      '| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.maintenanceTail).map(r => {
        const tail = r.maintenanceTail, combined = r.completedWithMaintenance;
        return `| ${r.batchItems} | ${tail.finished} | ${tail.rounds ?? 'unavailable'} | ${tail.cyclesCharged ?? 'unavailable'} | ${tail.messageInstructions?.total ?? 'unavailable'} | ${combined?.rounds ?? 'incomplete'} | ${combined?.cyclesCharged ?? 'incomplete'} | ${combined?.messageInstructions ?? 'unavailable'} |`;
      }), '',
    ] : []),
    ...(runs.some(r => r.resourcesAfterDrain) ? [
      '| Roots | Batch items | Total allocated Wasm before (MiB) | Total allocated Wasm after tail (MiB) | Total stable after tail (MiB) |',
      '| ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.resourcesAfterDrain).map(r => {
        const mib = (snapshot, field) => (snapshot.rows.reduce((n, row) => n + Number(row.memory_metrics[field]), 0) / 1048576).toFixed(2);
        return `| ${r.rootWorkflows} | ${r.batchItems} | ${mib(r.resourcesBefore, 'wasm_memory_size')} | ${mib(r.resourcesAfterDrain, 'wasm_memory_size')} | ${mib(r.resourcesAfterDrain, 'stable_memory_size')} |`;
      }), '',
      'The final management memory snapshot is sampled after the measured maintenance tail. Management inspection can execute further replica rounds, outside both timed intervals. These are logical allocation totals across canisters, including any runtime address reservation, not live payload or resident RAM.', '',
    ] : []),
    'The weighted root mix is recorded in the manifest; child executions are included in Workflow/s. Setup/queries, management calls, self async launchers and timers are excluded from cross-canister calls. Source, binary hashes, counters and per-round samples are in the JSON beside this report.', '',
    `${manifest.configuration.mode === 'sustained' ? 'This uses fixed-rate arrivals followed by a drain; growing backlog means the offered rate is not sustainable.' : 'This is a finite burst test, not a sustainable maximum throughput claim.'} PocketIC does not model consensus, network latency, competing canisters or production hardware. Mainnet load validation is still required.`, '',
  ].join('\n');
}
