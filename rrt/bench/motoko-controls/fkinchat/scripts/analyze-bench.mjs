#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {gunzipSync} from 'node:zlib';

const usage = `Usage: node scripts/analyze-bench.mjs case.json [case2.json ...]
  --format=both|json|md            Stdout format; default both
  --output-prefix=/path/summary    Write summary.json and summary.md
Reads saved per-case reports only. It never contacts PocketIC or changes inputs.
Instruction and packing ratios are derived from recorded counters; unavailable
physical XNet byte/stream counters remain unavailable.
`;
const number = value => Number(value ?? 0);
const ratio = (a, b) => b ? a / b : null;
const sum = (values, get = value => value) => values.reduce((total, value) => total + number(get(value)), 0);
const maximum = (values, get) => values.reduce((best, value) => best === null || get(value) > get(best) ? value : best, null);
const exactDelta = (run, group, field) => run.finalRows.reduce((total, row, index) =>
  total + BigInt(row[group]?.[field] ?? 0) - BigInt(run.initialRows[index][group]?.[field] ?? 0), 0n);
const counterDelta = (run, group, field) => exactDelta(run, group, field).toString();
const f = value => value === null || value === undefined ? '—' : Number(value).toLocaleString('en-US', {maximumFractionDigits: 2});
const percent = value => value === null || value === undefined ? '—' : `${f(value * 100)}%`;

function aggregateReplica(run, measuredRounds) {
  if (!run.profiles) return {available: false, reason: 'No replica profile was recorded'};
  const snapshots = run.profiles.rounds.filter(item => measuredRounds.has(item.round));
  assert.equal(snapshots.length, measuredRounds.size, 'Every measured round must have a recorded profile');
  const rows = snapshots.flatMap(({round, profile}) => profile.subnets.map(subnet => ({
    round, subnetId: subnet.subnet_id, config: subnet.config, value: subnet.last_round,
  })));
  if (!rows.length) return {available: false, reason: 'No measured profile rounds'};
  const stopReasons = {}, limitedCanisters = new Set();
  let rateLimitedOccurrences = 0, roundsWithRateLimitedCanisters = 0;
  for (const {value} of rows) {
    stopReasons[value.stop_reason] = (stopReasons[value.stop_reason] ?? 0) + 1;
    const limited = value.rate_limited_canisters ?? [];
    rateLimitedOccurrences += limited.length;
    if (limited.length) roundsWithRateLimitedCanisters++;
    for (const canister of limited) limitedCanisters.add(canister);
  }
  const initialBudgets = sum(rows, row => row.value.initial_instruction_budget);
  const critical = sum(rows, row => row.value.critical_path_charged_instructions);
  const wasm = sum(rows, row => row.value.wasm_instructions);
  const charged = sum(rows, row => row.value.charged_instructions);
  const highest = maximum(rows, row => row.value.critical_path_charged_instructions / row.value.initial_instruction_budget);
  const bySubnet = [...new Set(rows.map(row => row.subnetId))].map(subnetId => {
    const selected = rows.filter(row => row.subnetId === subnetId);
    const initial = sum(selected, row => row.value.initial_instruction_budget);
    const criticalPathCharged = sum(selected, row => row.value.critical_path_charged_instructions);
    return {subnetId, rounds: selected.length, criticalPathCharged, initialBudgets: initial,
      criticalPathFractionOfInitialBudget: ratio(criticalPathCharged, initial),
      wasmInstructions: sum(selected, row => row.value.wasm_instructions),
      chargedInstructions: sum(selected, row => row.value.charged_instructions),
      rateLimitedCanisterOccurrences: sum(selected, row => row.value.rate_limited_canisters?.length)};
  });
  return {available: true, scope: 'Measured rounds only; each entry is one subnet execution round',
    sourceCommit: run.profiles.initial.source_commit, firstMeasuredRound: snapshots[0].round,
    lastMeasuredRound: snapshots.at(-1).round, measuredRounds: snapshots.length, subnetRounds: rows.length,
    initialInstructionBudgets: initialBudgets, criticalPathChargedInstructions: critical,
    criticalPathFractionOfInitialBudget: ratio(critical, initialBudgets),
    maximumCriticalPathFraction: ratio(highest.value.critical_path_charged_instructions, highest.value.initial_instruction_budget),
    maximumCriticalPathAt: {round: highest.round, subnetId: highest.subnetId},
    wasmInstructions: wasm, chargedInstructions: charged, chargedMinusWasmInstructions: charged - wasm,
    wasmFractionOfChargedInstructions: ratio(wasm, charged), chargedPerWasmInstruction: ratio(charged, wasm),
    messages: sum(rows, row => row.value.messages), slices: sum(rows, row => row.value.slices),
    stopReasons, rateLimitedCanisterOccurrences: rateLimitedOccurrences,
    distinctRateLimitedCanisters: limitedCanisters.size, rateLimitedCanisterIds: [...limitedCanisters],
    subnetRoundsWithRateLimitedCanisters: roundsWithRateLimitedCanisters,
    subnetRoundsWithRunnableWork: rows.filter(row => row.value.runnable_canisters?.length).length,
    subnetRoundsWithPausedExecutions: rows.filter(row => row.value.paused_execution_canisters?.length).length,
    heapDeltaBytes: sum(rows, row => row.value.heap_delta), bySubnet,
    interpretation: 'Critical path sums each iteration’s busiest scheduler partition plus finalization, divided by the recorded initial round budget. It is not CPU utilization. Charged instructions include native scheduler/execution overhead beyond Wasm instructions.'};
}

function summarizeReport(document, input) {
  const {manifest, population, run} = document;
  assert.ok(run?.sustainability && Array.isArray(run.series), 'Expected a per-case benchmark JSON with run.series and run.sustainability');
  assert.ok(Array.isArray(run.initialRows) && Array.isArray(run.finalRows), 'Per-canister initial and final counters are required');
  const config = manifest.configuration, measured = run.series.filter(row => row.phase === 'measure');
  const measuredRounds = new Set(measured.map(row => row.round));
  assert.equal(measured.length, run.measureRounds);
  const measuredStart = run.warmupRounds ? run.series.find(row => row.round === run.warmupRounds) : null;
  const measuredEnd = measured.at(-1), measuredSeconds = run.measureRounds * config.roundMillis / 1000;
  const feedSeconds = run.feedRounds * config.roundMillis / 1000;
  const topology = population?.topology ?? [];
  const principalAt = index => topology[Math.floor(index / config.canistersPerSubnet)]?.canisters[index % config.canistersPerSubnet] ?? null;
  const channel = run.channelSends?.length ? maximum(run.channelSends.map((sends, index) => ({sends, index})), row => row.sends) : null;
  let hottestChannel = null;
  if (channel) {
    const entry = population.distribution?.channels.find(row => row.index === channel.index);
    const shard = channel.index % config.canisters;
    hottestChannel = {channelIndex: channel.index, popularityRank: entry?.rank ?? null, members: entry?.members ?? null,
      destinationCanister: shard, destinationPrincipal: principalAt(shard), subnet: Math.floor(shard / config.canistersPerSubnet),
      offeredMessages: channel.sends, shareOfAllMessages: ratio(channel.sends, run.submitted),
      shareOfChannelMessages: ratio(channel.sends, run.kinds.channel), offeredPerSimulatedSecond: ratio(channel.sends, feedSeconds),
      scope: 'All offered messages, including warmup; per-channel measured-window counters are not recorded'};
  }
  const destination = run.destinationSends?.length ? maximum(run.destinationSends.map((sends, index) => ({sends, index})), row => row.sends) : null;
  let hottestCanister = null;
  if (destination) {
    const before = measuredStart?.perCanister?.find(row => row.canister === destination.index);
    const after = measuredEnd.perCanister?.find(row => row.canister === destination.index);
    hottestCanister = {canister: destination.index, principal: principalAt(destination.index),
      subnet: Math.floor(destination.index / config.canistersPerSubnet), offeredMessages: destination.sends,
      shareOfAllMessages: ratio(destination.sends, run.submitted), offeredPerSimulatedSecond: ratio(destination.sends, feedSeconds),
      measuredCommittedPerSecond: after ? (after.committed - (before?.committed ?? 0)) / measuredSeconds : null,
      measuredPendingAtStart: before?.pending ?? 0, measuredPendingAtEnd: after?.pending ?? null,
      measuredTransportQueuedAtEnd: after?.transportQueued ?? null,
      note: 'Destination arrival counts include warmup. Pending workflows belong to their ingress/source canister; transportQueued combines incoming and outgoing work.'};
  }
  const acceptedFrames = exactDelta(run, 'metrics', 'acceptedFrames');
  const physicalBatches = exactDelta(run, 'metrics', 'sentBatches');
  const offeredByKind = Object.fromEntries(['sentRequests', 'sentResults', 'sentNotifications', 'sentEvents'].map(field =>
    [field, counterDelta(run, 'metrics', field)]));
  const offeredFrames = Object.values(offeredByKind).reduce((total, value) => total + BigInt(value), 0n);
  const reactor = {scope: 'Whole case, including warmup and drain; exact final-minus-initial counters',
    acceptedLogicalFrames: acceptedFrames.toString(), offeredFrames: offeredFrames.toString(), offeredByKind,
    reofferedFrames: (offeredFrames - acceptedFrames).toString(), physicalBatchUpdates: physicalBatches.toString(),
    effectiveLogicalFramesPerPhysicalBatch: ratio(Number(acceptedFrames), Number(physicalBatches)),
    offeredFramesPerPhysicalBatch: ratio(Number(offeredFrames), Number(physicalBatches)),
    processedEndpointDeliveries: (exactDelta(run, 'metrics', 'processedRequests') + exactDelta(run, 'metrics', 'processedNotifications')).toString(),
    receivedBatches: counterDelta(run, 'metrics', 'receivedBatches'), acknowledgements: counterDelta(run, 'metrics', 'acknowledgements'),
    callFailures: counterDelta(run, 'metrics', 'callFailures'), duplicateFrames: counterDelta(run, 'metrics', 'duplicateFrames'),
    schedulerInstructionYields: counterDelta(run, 'scheduler', 'instructionYields'),
    schedulerTurns: counterDelta(run, 'scheduler', 'turns'),
    interpretation: 'Accepted request/result/event/notification frames per physical Reactor update attempt. Result batches are separate calls; acknowledgements are not additional logical frames. Same-subnet and cross-subnet calls are combined.'};
  return {input, buildManifestSha256: manifest.buildManifestSha256 ?? null,
    wasmSha256: manifest.build?.outputs?.find(row => row.path.endsWith('.wasm'))?.sha256 ?? null,
    sourceSnapshot: manifest.harnessSnapshotPath ?? null,
    population: {registeredUsers: population?.counts.users ?? run.userCount, activeSenders: run.activeUsers ?? null,
      channels: population?.counts.channels ?? config.channels, memberships: population?.counts.memberships ?? null,
      usersByMembershipDegree: population?.distribution?.usersByDegree ?? null,
      setupWallMillis: population?.wallMillis ?? null, populationTicks: population?.populationTicks ?? null,
      adminCalls: population?.calls ?? null, adminGroups: population?.groups ?? null},
    settings: {subnets: config.subnets, canistersPerSubnet: config.canistersPerSubnet, canisters: config.canisters,
      callbacks: config.callbacks, batchItems: config.batchItems, batchBytes: config.batchBytes,
      instructionBudget: config.instructionBudget, workflowConcurrency: config.concurrency,
      payloadBytes: config.payloadBytes, seed: config.seed, roundMillis: config.roundMillis,
      assumedRoundsPerSecond: 1000 / config.roundMillis, offeredIngressPerSecondPerSubnet: run.ratePerSubnet,
      offeredIngressPerSecondTotal: run.offeredPerSecond, warmupRounds: run.warmupRounds, measureRounds: run.measureRounds,
      initiallyEmptyHistories: run.history?.initiallyEmpty ?? null, submitConcurrency: config.submitConcurrency ?? null,
      readConcurrency: config.readConcurrency ?? null},
    qualification: {qualified: run.sustainability.qualified, reasons: run.sustainability.reasons,
      toleranceFraction: run.sustainability.toleranceFraction, maxP95Millis: run.sustainability.maxP95Millis},
    measured: {seconds: measuredSeconds, uniqueCommits: run.sustainability.committedMessages,
      uniqueCommitsPerSecond: run.sustainability.committedPerSecond,
      averageUniqueCommitsPerSecondPerSubnet: run.sustainability.committedPerSecond / config.subnets,
      workflowCompletions: run.sustainability.completedWorkflows, workflowCompletionsPerSecond: run.sustainability.completedWorkflowsPerSecond,
      backlogAtStart: run.sustainability.backlogAtStart, backlogAtEnd: run.sustainability.backlogAtEnd,
      backlogGrowth: run.sustainability.backlogGrowth, backlogSlopePerSecond: run.sustainability.backlogSlopePerSecond,
      ingressBacklogAtEnd: measuredEnd.ingressBacklog, pendingWorkflowsAtEnd: measuredEnd.pending,
      transportQueuedAtEnd: measuredEnd.transportQueued, latency: run.latency.measured},
    exactCounts: {submitted: run.submitted, readReplies: run.readReplies, admitted: run.final.admitted,
      rejected: run.final.rejected, admissionRejected: run.admissionRejected, ingressErrors: run.ingressErrors,
      committed: run.final.committed, channelMessages: run.final.channelMessages, directMessages: run.final.directMessages,
      directSenderCopies: run.final.directCopies, workflowCompletions: run.final.completed, workflowFailures: run.final.failed,
      evictions: run.final.evicted, traps: run.verification?.traps ?? null},
    drain: {finished: run.finished, rounds: run.drainRounds, simulatedMillis: run.drainMillis,
      totalRoundsIncludingWarmupAndDrain: run.rounds, totalSimulatedMillis: run.simulatedMillis,
      totalHostWallMillis: run.wallMillis, hostPhases: run.hostWallMillis ?? null},
    hottestChannel, hottestCanister,
    routing: {scope: 'All offered messages, including warmup', sameCanister: run.routing.sameCanister,
      sameSubnetOtherCanister: run.routing.sameSubnetOtherCanister, crossSubnet: run.routing.crossSubnet,
      crossSubnetFraction: ratio(run.routing.crossSubnet, run.submitted), bySubnetPair: run.routing.bySubnetPair,
      physicalXnetBytes: run.crossSubnetTransport?.physicalXnetBytes ?? null,
      queuedXnetStreamBytes: run.crossSubnetTransport?.queuedXnetStreamBytes ?? null,
      unavailableReason: run.crossSubnetTransport?.reason ?? 'No physical XNet byte counters recorded'},
    reactor, replica: aggregateReplica(run, measuredRounds), verification: run.verification ?? null};
}

function markdown(cases) {
  const lines = ['# Saved chat benchmark analysis', '',
    'Rates use simulated time. Replica aggregates use measured rounds only; Reactor packing and scheduler-yield deltas include warmup and drain. Client-query throughput and real network/consensus latency are outside these runs.', '',
    '| Users | Offered/s/subnet | Callbacks | Measured unique commits/s | Workflow completions/s | Backlog start → end | Growth trend/s | p95 upper ms | Drain s | Qualified |',
    '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |'];
  for (const row of cases) lines.push(`| ${f(row.population.registeredUsers)} | ${f(row.settings.offeredIngressPerSecondPerSubnet)} | ${f(row.settings.callbacks)} | ${f(row.measured.uniqueCommitsPerSecond)} | ${f(row.measured.workflowCompletionsPerSecond)} | ${f(row.measured.backlogAtStart)} → ${f(row.measured.backlogAtEnd)} | ${f(row.measured.backlogSlopePerSecond)} | ${f(row.measured.latency?.p95UpperBoundMillis)} | ${f(row.drain.simulatedMillis / 1000)} | ${row.qualification.qualified ? 'yes' : 'no'} |`);
  lines.push('');
  for (const row of cases) {
    lines.push(`## ${f(row.population.registeredUsers)} users, ${f(row.settings.offeredIngressPerSecondPerSubnet)} offered/s/subnet`, '',
      `Input: [${row.input.path}](${row.input.path}). SHA-256: \`${row.input.sha256}\`.`, '',
      `Populated ${f(row.population.channels)} channels and ${f(row.population.memberships)} memberships; ${f(row.population.activeSenders)} distinct senders were active. Setup took ${f(row.population.setupWallMillis / 1000)} host seconds${row.population.populationTicks === null ? '' : ` and ${f(row.population.populationTicks)} explicit population ticks`}.`, '',
      `Configuration: ${row.settings.subnets} × ${row.settings.canistersPerSubnet} canisters, ${f(row.settings.roundMillis)} ms/round, ${f(row.settings.payloadBytes)}-byte bodies, ${f(row.settings.batchItems)} Reactor batch items, ${f(row.settings.instructionBudget)} soft instruction budget, ${f(row.settings.callbacks)} callback units, ${f(row.settings.workflowConcurrency)} concurrent workflows per canister. Warmup ${row.settings.warmupRounds} rounds; measured ${row.settings.measureRounds} rounds.`, '',
      `Qualification: ${row.qualification.qualified ? 'passed the configured finite-window checks' : row.qualification.reasons.join('; ')}.`, '',
      `Exact totals: ${f(row.exactCounts.submitted)} submitted, ${f(row.exactCounts.committed)} unique destination commits (${f(row.exactCounts.channelMessages)} channel / ${f(row.exactCounts.directMessages)} DM), ${f(row.exactCounts.directSenderCopies)} DM sender copies, ${f(row.exactCounts.workflowCompletions)} completed workflows. Rejected ${f(row.exactCounts.rejected)}, ingress errors ${f(row.exactCounts.ingressErrors)}, workflow failures ${f(row.exactCounts.workflowFailures)}, traps ${f(row.exactCounts.traps)}.`, '');
    if (row.hottestChannel) lines.push(`Hottest channel: ordinal ${row.hottestChannel.channelIndex}, popularity rank ${row.hottestChannel.popularityRank}, ${f(row.hottestChannel.members)} members, owner canister ${row.hottestChannel.destinationCanister} on subnet ${row.hottestChannel.subnet}. It received ${f(row.hottestChannel.offeredMessages)} sends (${percent(row.hottestChannel.shareOfAllMessages)} of all offered traffic).`, '');
    if (row.hottestCanister) lines.push(`Hottest destination canister: ${row.hottestCanister.canister}, ${percent(row.hottestCanister.shareOfAllMessages)} of all offered traffic; measured ${f(row.hottestCanister.measuredCommittedPerSecond)} destination commits/s. Channel/canister arrival shares include warmup.`, '');
    lines.push(`Routing: ${percent(row.routing.crossSubnetFraction)} cross-subnet, ${f(row.routing.sameSubnetOtherCanister)} same-subnet remote, ${f(row.routing.sameCanister)} local. Physical XNet bytes and stream occupancy: ${row.routing.physicalXnetBytes === null ? 'unavailable' : f(row.routing.physicalXnetBytes)} / ${row.routing.queuedXnetStreamBytes === null ? 'unavailable' : f(row.routing.queuedXnetStreamBytes)}.`, '',
      `Reactor: ${f(row.reactor.acceptedLogicalFrames)} accepted logical frames / ${f(row.reactor.physicalBatchUpdates)} physical batch updates = ${f(row.reactor.effectiveLogicalFramesPerPhysicalBatch)} frames/batch; ${f(row.reactor.reofferedFrames)} reoffered frames. Scheduler instruction yields: ${f(row.reactor.schedulerInstructionYields)}. These are whole-case deltas.`, '');
    if (row.replica.available) lines.push(`Measured replica: critical-path charged instructions used ${percent(row.replica.criticalPathFractionOfInitialBudget)} of summed initial budgets; peak subnet round ${percent(row.replica.maximumCriticalPathFraction)}. Wasm ${f(row.replica.wasmInstructions)} instructions versus ${f(row.replica.chargedInstructions)} charged (${percent(row.replica.wasmFractionOfChargedInstructions)} Wasm). Rate-limited canister occurrences ${f(row.replica.rateLimitedCanisterOccurrences)} across ${f(row.replica.subnetRoundsWithRateLimitedCanisters)} of ${f(row.replica.subnetRounds)} subnet rounds. Stops: ${Object.entries(row.replica.stopReasons).map(([key, count]) => `${key}=${count}`).join(', ')}.`, '');
    else lines.push(`Replica profile unavailable: ${row.replica.reason}.`, '');
  }
  lines.push('A qualifying tested rate is a finite-window result, not proof of a global maximum or mainnet capacity. An unqualified short smoke result establishes correctness only. Critical-path budget fractions are scheduler counters, not host CPU utilization.', '');
  return lines.join('\n');
}

const args = process.argv.slice(2), inputs = [];
let format = 'both', outputPrefix;
for (let index = 0; index < args.length; index++) {
  const arg = args[index];
  if (arg === '--help') {console.log(usage); process.exit(0)}
  if (arg.startsWith('--format=')) format = arg.slice('--format='.length);
  else if (arg === '--format') format = args[++index];
  else if (arg.startsWith('--output-prefix=')) outputPrefix = arg.slice('--output-prefix='.length);
  else if (arg === '--output-prefix') outputPrefix = args[++index];
  else {assert.ok(!arg.startsWith('--'), `Unknown option ${arg}`); inputs.push(resolve(arg))}
}
assert.ok(['both', 'json', 'md'].includes(format), 'Format must be both, json or md');
assert.ok(inputs.length, usage);
const cases = [];
for (const path of inputs) {
  const bytes = await readFile(path), decoded = path.endsWith('.gz') ? gunzipSync(bytes) : bytes;
  cases.push(summarizeReport(JSON.parse(decoded), {path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex')}));
}
const report = {format: 'fkinchat-saved-analysis-v1', generatedAt: new Date().toISOString(), cases};
const jsonText = JSON.stringify(report, null, 2) + '\n', mdText = markdown(cases);
if (outputPrefix) {
  const prefix = resolve(outputPrefix);
  await mkdir(dirname(prefix), {recursive: true});
  await Promise.all([writeFile(`${prefix}.json`, jsonText), writeFile(`${prefix}.md`, mdText)]);
  console.log(JSON.stringify({json: `${prefix}.json`, markdown: `${prefix}.md`, cases: cases.length}));
} else {
  if (format !== 'md') process.stdout.write(jsonText);
  if (format === 'both') process.stdout.write('\n');
  if (format !== 'json') process.stdout.write(mdText);
}
