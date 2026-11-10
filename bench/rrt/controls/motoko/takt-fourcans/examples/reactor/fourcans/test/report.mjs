import {profileReport} from './profile.mjs';

export function report({manifest, runs}) {
  const {roundMillis, crossSubnet, canisters = 4} = manifest.configuration;
  return [
    `# ${canisters}-canister Reactor workload`, '', manifest.scope, '',
    ...(manifest.build ? [`Build: ${manifest.build.label}; ${manifest.compiler}. Wasm SHA-256: \`${manifest.wasmSha256}\`.`, ''] : []),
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
      '| Ingress/s offered | Ingress total | Batch items | Completed steps | Steps/s (whole run) | Steps/s (during arrivals) | Ingress queued at feed end | Workflows pending at feed end | Drain after arrivals (s) | Rejected ingress |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.map(r => `| ${r.ingressPerSecond ?? 'burst'} | ${r.ingressSubmitted} | ${r.batchItems} | ${r.workflowSteps} | ${r.workflowStepsPerSimulatedSecond.toFixed(2)} | ${r.duringArrivals.stepsPerSecond.toFixed(2)} | ${r.duringArrivals.ingressBacklog} | ${r.duringArrivals.pendingWorkflows} | ${(r.drainMillis / 1000).toFixed(1)} | ${r.ingressRejected} |`), '',
      'Arrival-period rates include warm-up. Whole-run rates include the final drain. Per-round completion rates and backlog are retained in JSON; latency percentiles run from workflow admission to completion, excluding ingress queue time. They cover retained executions only, with sample/total counts reported when result retention has pruned older executions.', '',
    ] : []),
    ...(runs.some(r => r.instructions) ? [
      '| Ingress/s offered | Batch items | Accounted instructions/step (M) | Mean instructions/round (B) | Peak accounted round (B) | Peak last-message GC sample (M) | Peak heap/canister (MiB) |',
      '| ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...runs.filter(r => r.instructions).map(r => `| ${r.ingressPerSecond ?? 'burst'} | ${r.batchItems} | ${(r.instructions.perCompletedStep / 1e6).toFixed(2)} | ${(r.instructions.meanPerRound / 1e9).toFixed(2)} | ${(r.instructions.peakAccountedRound / 1e9).toFixed(2)} | ${(r.instructions.peakLastMessageCollectorInstructions / 1e6).toFixed(2)} | ${(r.instructions.peakHeapBytes / 1048576).toFixed(1)} |`), '',
      manifest.instructions, '',
    ] : []),
    ...profileReport(runs),
    '| Roots | Batch items | Dispatches | Rounds | Cross-canister calls | Messages (requests + acks) | Calls saved vs one-item protocol | Workflow/s (simulated) |',
    '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
    ...runs.map(r => `| ${r.rootWorkflows} | ${r.batchItems} | ${r.dispatches} | ${r.rounds} | ${r.physicalCalls} | ${r.crossCanisterMessages} | ${r.callsSaved} | ${r.workflowsPerSimulatedSecond.toFixed(2)} |`), '',
    'Logical requests count selector requests, dispatch requests and child starts. Physical messages count cross-canister batch calls and their acknowledgements, including reverse result batches. Lower physical msg/s can accompany higher useful throughput because batching removes messages.', '',
    '| Roots | Batch items | Logical requests/s | Physical IC msg/s | Dispatches/s | Cycles charged |',
    '| ---: | ---: | ---: | ---: | ---: | ---: |',
    ...runs.map(r => `| ${r.rootWorkflows} | ${r.batchItems} | ${r.logicalRequestsPerSimulatedSecond.toFixed(2)} | ${r.crossCanisterMessagesPerSimulatedSecond.toFixed(2)} | ${r.dispatchesPerSimulatedSecond.toFixed(2)} | ${r.cyclesCharged} |`), '',
    'The weighted root mix is recorded in the manifest; child executions are included in Workflow/s. Setup/queries, management calls, self async launchers and timers are excluded from cross-canister calls. Source, binary hashes, counters and per-round samples are in the JSON beside this report.', '',
    `${manifest.configuration.mode === 'sustained' ? 'This uses fixed-rate arrivals followed by a drain; growing backlog means the offered rate is not sustainable.' : 'This is a finite burst test, not a sustainable maximum throughput claim.'} PocketIC does not model consensus, network latency, competing canisters or production hardware. Mainnet load validation is still required.`, '',
  ].join('\n');
}
