import assert from 'node:assert/strict';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {createReadStream} from 'node:fs';
import {homedir} from 'node:os';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {getBlocks, getTipCertificate, hashBlock, verifyTipCertificate} from '../../../../checks/support/rechain-client.mjs';
import {group, options, states, drained, json, owner, canisterLogs, kinds, heavyKinds} from './support.mjs';
import {load, expectedWork} from './load.mjs';
import {report} from './report.mjs';
import {session as createSession} from './session.mjs';
import {summarizeProfile} from './profile.mjs';
import {buildDirectory} from '../../../../checks/support/harness.mjs';

const get = (key, fallback) => process.argv.find(arg => arg.startsWith(`--${key}=`))?.split('=')[1] ?? fallback;
const loads = get('loads', '1,8,32').split(',').map(Number);
const canisters = Number(get('canisters', '4'));
const workloadName = get('workload', 'mixed');
assert.ok(['mixed', 'heavy'].includes(workloadName));
const selectedKinds = workloadName === 'heavy' ? heavyKinds : kinds;
const mixSize = canisters * selectedKinds.length;
const roundMillis = Number(get('round-ms', '600'));
const rates = get('rates', '').split(',').filter(Boolean).map(Number);
const arrivalRounds = Number(get('arrival-rounds', '100'));
const mode = rates.length ? 'sustained' : 'burst';
const crossSubnet = get('topology', 'same') === 'cross';
const batchSizes = get('batches', '1,64').split(',').map(Number);
const budget = BigInt(get('budget', '1000000000'));
const concurrency = Number(get('concurrency', '512'));
const batchBytes = Number(get('batch-bytes', '1900000'));
const callbacks = Number(get('callbacks', '40'));
const maxRounds = Number(get('max-rounds', '1000'));
const profilingBinary = get('pocket-ic', '');
const replicaRoundInstructions = get('replica-round-instructions', '');
const replicaNonDtsInstructions = get('replica-non-dts-instructions', '');
assert.ok([replicaRoundInstructions, replicaNonDtsInstructions].every(value => !value ||
  (profilingBinary && Number.isSafeInteger(Number(value)) && Number(value) > 0)),
  'Replica instruction overrides require the profiling binary and positive instruction counts');
assert.ok(loads.every(n => Number.isInteger(n) && n > 0 && n <= 500));
assert.ok(Number.isInteger(canisters) && canisters >= 4);
assert.ok(batchSizes.every(n => Number.isInteger(n) && n >= 1 && n <= 1024));
assert.ok(Number.isInteger(roundMillis) && roundMillis > 0);
assert.ok(Number.isInteger(concurrency) && concurrency > 0 && concurrency <= 4096);
assert.ok(budget > 0n && budget <= 18_446_744_073_709_551_615n);
assert.ok(Number.isInteger(batchBytes) && batchBytes >= 1024 && batchBytes <= 1_900_000);
assert.ok(Number.isInteger(callbacks) && callbacks >= 6 && callbacks <= 256,
  'Keep four callback units reserved for control and at least two for a transport call');
assert.ok(Number.isInteger(arrivalRounds) && arrivalRounds > 0);
assert.ok(Number.isInteger(maxRounds) && maxRounds >= arrivalRounds);
assert.ok(rates.every(rate => Number.isInteger(rate) && rate > 0 && Number.isSafeInteger(rate * roundMillis / 1000)),
  'Each round must contain a whole number of ingress messages; partial workload mixes continue in the next round');
const sum = (rows, field) => rows.reduce((n, r) => n + r.metrics[field], 0n);
const workflowSum = (rows, field) => rows.reduce((n, r) => n + r.workflow[field], 0n);
const endpointMessages = rows => sum(rows, 'processedRequests') + sum(rows, 'processedNotifications');
const total = (rows, field) => rows.reduce((n, r) => n + Number(r[field]), 0);
const instructions = rows => rows.reduce((n, r) => n + r.rts.lifetimeInstructions, 0n);
async function hashFile(path) {
  const hash = createHash('sha256'); for await (const chunk of createReadStream(path)) hash.update(chunk); return hash.digest('hex');
}
const exec = (cmd, args, cwd) => spawnSync(cmd, args, {cwd, encoding: 'utf8'}).stdout.trim();
const root = new URL('../../../../', import.meta.url).pathname;
const binary = profilingBinary ? resolve(profilingBinary) : join(homedir(), '.local/bin/pocket-ic');
const buildPath = get('build-manifest', '');
const build = buildPath ? JSON.parse(await readFile(resolve(buildPath), 'utf8')) : null;
const wasmSha256 = await hashFile(new URL('reactor_cell.wasm', buildDirectory));
if (build) assert.equal(build.wasmSha256, wasmSha256, 'Build provenance must match the measured Wasm');
const manifest = {
  measuredAt: new Date().toISOString(), pocketIc: exec(binary, ['--version']), pocketIcBinary: binary, pocketIcSha256: await hashFile(binary),
  wasmSha256, artifactDirectory: buildDirectory.pathname,
  compiler: build?.compiler ?? exec(join(root, 'helpers/moc.sh'), ['--version']),
  ...(build ? {build} : {}),
  taktHead: exec('git', ['rev-parse', 'HEAD'], root), rechainHead: exec('git', ['rev-parse', 'HEAD'], join(root, '../rechain')),
  mops: await readFile(join(root, 'mops.toml'), 'utf8'),
  configuration: {mode, workloadName, selectedKinds, canisters, mixSize, roundMillis, crossSubnet, budget, concurrency, batchBytes, callbacks,
    loads, rates, arrivalRounds, maxRounds, batchSizes,
    replicaProfiling: Boolean(profilingBinary), replicaRoundInstructions: replicaRoundInstructions || null,
    replicaNonDtsInstructions: replicaNonDtsInstructions || null, dts: true, benchmarkingInstructionLimits: false},
  scope: `Replica execution simulation, not a mainnet TPS prediction. No consensus/network simulation. ${canisters} cells, seven definitions each, running the ${workloadName} mix; ${selectedKinds.filter(k => k === 'Child').length}/${selectedKinds.length} root workflows await block notifications.`,
  endpointMessages: 'Completed Reactor router request/notification deliveries, counted by receivers. Excludes response/event frames, expired requests, deferred attempts, wire duplicates and physical batch envelopes.',
  counting: 'sentBatches is every application cross-canister update attempt. Each successful attempt has an ack response. Request/result/event items count separately; returned results are independent batch calls. Self async launchers and timers are not cross-canister messages. No application calls bypass Reactor.',
  steps: 'A workflow step is one completed graph-state visit, including transforms, choices, waits, parallel control and terminal states. Parallel branch and child visits count separately; retries are attempts of the same visit. Runtime counters survive result pruning but reset on upgrade. No upgrades occur during throughput measurements.',
  instructions: `Delta of Motoko RTS cumulative lifetime instructions across all ${canisters} canisters, including mutator and GC work, sampled with read-only queries after each round. Accounting occurs when a message completes: DTS work may be charged to its finishing round, and trapped work is not retained. This is not the exact replica round instruction metric and excludes native scheduler overhead. Last-message mutator/collector fields are samples, not cumulative totals.`,
};
const runs = [];
const workloads = mode === 'sustained'
  ? rates.map(rate => ({rate, cyclesPerRound: rate * roundMillis / (mixSize * 1000), ingressPerRound: rate * roundMillis / 1000, arrivalRounds}))
  : loads.map(cycles => ({cyclesPerRound: cycles, arrivalRounds: 1}));
const directory = get('results-dir', '') ? pathToFileURL(resolve(get('results-dir')) + '/') : new URL('./results/', import.meta.url);
await mkdir(directory, {recursive: true});
const stem = `${workloadName}-${mode === 'sustained' ? `sustained-${arrivalRounds}rounds-${rates.join('-')}rps-` : `burst-${loads.join('-')}mixes-`}${canisters}can-${crossSubnet ? 'cross' : 'same'}-${roundMillis}ms-${budget}-concurrency${concurrency}-batches${batchSizes.join('-')}-bytes${batchBytes}-callbacks${callbacks}-${manifest.wasmSha256.slice(0, 8)}${profilingBinary ? `-pic${manifest.pocketIcSha256.slice(0, 8)}-round${replicaRoundInstructions || 'default'}-nd${replicaNonDtsInstructions || 'default'}` : ''}`;
for (const workload of workloads) for (const batchItems of batchSizes) {
  const session = await createSession(options(crossSubnet, canisters), {binary: profilingBinary ? binary : null,
    roundInstructions: replicaRoundInstructions, nonDtsInstructions: replicaNonDtsInstructions});
  try {
    const pic = session.pic;
    const cells = await group(pic, {canisters, batchItems, budget, concurrency, batchBytes, callbacks, crossSubnet});
    const initial = await states(cells);
    assert.ok(initial.every(drained));
    assert.equal(sum(initial, 'sentBatches'), 0n);
    const balancesBefore = await Promise.all(cells.map(c => pic.getCyclesBalance(c.canisterId)));
    const initialTime = await pic.getTime();
    const replicaProfile = session.profile ? {initial: await session.profile(), rounds: []} : null;
    const wallStart = performance.now();
    let previousInstructions = instructions(initial);
    const result = await load(pic, cells, {...workload, selectedKinds, roundMillis, maxRounds, returnPartial: true,
      onRound: async (rows, round, submitted) => {
        if (replicaProfile) replicaProfile.rounds.push({round, profile: await session.profile()});
        const currentInstructions = instructions(rows);
        const roundInstructions = currentInstructions - previousInstructions;
        assert.ok(roundInstructions >= 0n);
        previousInstructions = currentInstructions;
        if (round % 10 === 0 || round === workload.arrivalRounds) console.log(JSON.stringify({canisters, rate: workload.rate,
          batchItems, round, submitted, admitted: total(rows, 'admitted'), rejected: total(rows, 'rejected'),
          pending: total(rows, 'pending'), completedSteps: workflowSum(rows, 'completed'), completedWorkflows: workflowSum(rows, 'succeeded'),
          processedEndpointMessages: endpointMessages(rows), blocks: total(rows, 'total'),
          accountedInstructions: roundInstructions, heapMiB: rows.map(r => Math.round(Number(r.rts.heapBytes) / 1048576)),
          lastGcMillions: rows.map(r => Math.round(Number(r.rts.lastMessageCollectorInstructions) / 1e6)),
          ...(replicaProfile ? {replica: replicaProfile.rounds.at(-1).profile.subnets.map(({last_round: r}) => ({
            stop: r.stop_reason, wasm: r.wasm_instructions, charged: r.charged_instructions,
            threads: r.threads.map(t => t.charged_instructions), rateLimited: r.rate_limited_canisters.length}))} : {})}, json));
      },
    });
    const wallMillis = performance.now() - wallStart;
    // Finishing alone does not prove trap-free progress: another deadline can
    // wake a scheduler whose earlier turn rolled back. Query controller logs
    // without ticking so completed runs also detect that failure.
    const logs = await Promise.all(cells.map(async cell => {
      try {return await canisterLogs(pic, cell)} catch (error) {return {error: String(error)}}
    }));
    const logErrors = logs.some(log => !Array.isArray(log));
    const traps = logs.flatMap((entries, cell) => Array.isArray(entries)
      ? entries.filter(entry => entry.text.includes('[TRAP]')).map(entry => ({cell, ...entry})) : []);
    if (!result.finished || logErrors || traps.length) {
      const reason = !result.finished ? 'Did not drain within the configured round limit'
        : logErrors ? 'Could not verify canister logs' : 'Canister trapped during the workload';
      const failure = {manifest, workload, batchItems, reason, replicaProfile,
        rounds: result.rounds, simulatedMillis: result.simulatedMillis, wallMillis, logs, rows: result.rows,
        samples: result.samples, admissions: result.receipts.map(({cell, kind, reply}) => ({cell, kind, reply}))};
      const path = new URL(`${stem}-${workload.rate ?? workload.cyclesPerRound}load-${batchItems}batch-failed.json`, directory);
      await writeFile(path, JSON.stringify(failure, json, 2) + '\n');
      throw new Error(`${reason}; saved diagnostics in ${path.pathname}`);
    }
    const expected = expectedWork(result.receipts, canisters);
    for (let i = 0; i < cells.length; i++) {
      const row = result.rows[i], target = expected.cells[i];
      assert.deepEqual(row.counts, target.counts);
      assert.equal(row.admitted, target.roots);
      assert.equal(row.workflow.admitted, target.workflows);
      assert.equal(row.workflow.succeeded, target.workflows);
      assert.equal(row.workflow.failedExecutions, 0n);
      assert.equal(row.workflow.entered, target.steps);
      assert.equal(row.workflow.completed, target.steps);
      assert.equal(row.workflow.failed, 0n);
      assert.equal(row.total, Object.values(target.counts).reduce((n, x) => n + x, 0n));
      assert.equal(row.fingerprints, row.total);
      if (row.total > 0n) assert.equal(row.lastCaller[0].toText(), owner.toText());
    }
    const finalTime = await pic.getTime();
    assert.equal(finalTime - initialTime, result.simulatedMillis, 'Only explicit rounds may advance the measurement clock');
    const balancesAfter = await Promise.all(cells.map(c => pic.getCyclesBalance(c.canisterId)));
    const latencies = [];
    let verifiedCanonicalBlocks = 0;
    const certifiedThrough = [];
    for (const [i, cell] of cells.entries()) {
      const info = await cell.actor.get_chain_info({from: []}, []);
      assert.equal(info.Ok.log_length, result.rows[i].total, 'Each committed action must have exactly one permanent block');
      const length = info.Ok.log_length;
      if (length) {
        const ranges = [{start: 0n, length: 32n}];
        if (length > 32n) ranges.push({start: length > 64n ? length - 32n : 32n, length: 32n});
        const sampled = await getBlocks(cell.actor, ranges);
        assert.equal(sampled.blocks.length, Number(length < 64n ? length : 64n));
        const [certificate] = await getTipCertificate(cell.actor);
        await verifyTipCertificate(pic, cell.canisterId, certificate);
        // Rechain publishes certificates on a fixed deadline under load. Check
        // the published block without ticking to flush its deferred tail.
        const tip = certificate.tips.find(value => value.chain === 0)?.tip.Tip;
        assert.ok(tip && tip.index < length);
        const published = sampled.blocks.find(value => value.id === tip.index)
          ?? (await getBlocks(cell.actor, [{start: tip.index, length: 1n}])).blocks[0];
        assert.equal(published.id, tip.index);
        assert.deepEqual(hashBlock(published.block), Uint8Array.from(tip.hash));
        certifiedThrough.push(tip.index);
        verifiedCanonicalBlocks += sampled.blocks.length;
      }
      for (const kind of new Set(selectedKinds)) {
        let from = [];
        do {
          const page = (await cell.actor.takt_inspect({[kind]: {Executions: {from, limit: 64n}}}))[kind].Executions;
          for (const execution of page.items) {
            assert.ok('Succeeded' in execution.status);
            latencies.push(Number(execution.finishedAt[0] - execution.createdAt) / 1_000_000);
          }
          from = page.nextFrom;
        } while (from.length);
      }
    }
    assert.equal(await pic.getTime(), finalTime, 'Inspection must not run extra rounds');
    latencies.sort((a, b) => a - b);
    const percentile = p => latencies[Math.min(latencies.length - 1, Math.ceil(latencies.length * p) - 1)];
    const rows = result.rows;
    const physicalCalls = sum(rows, 'sentBatches');
    assert.equal(physicalCalls, sum(rows, 'receivedBatches'), 'Every send must arrive exactly once in a healthy run');
    assert.equal(physicalCalls, sum(rows, 'acknowledgements'));
    assert.equal(sum(rows, 'callFailures'), 0n);
    // A healthy large batch can be acknowledged only in part when receive()
    // reaches its instruction budget. Offered suffixes are sent again; they
    // are not extra logical requests or business effects.
    const requestItems = expected.requests, resultItems = expected.requests;
    const scheduleItems = expected.children, eventItems = expected.children;
    assert.equal(sum(rows, 'processedRequests'), requestItems);
    assert.equal(sum(rows, 'processedNotifications'), scheduleItems);
    const offeredFrames = {requests: sum(rows, 'sentRequests'), results: sum(rows, 'sentResults'),
      schedules: sum(rows, 'sentNotifications'), events: sum(rows, 'sentEvents')};
    assert.ok(offeredFrames.requests >= requestItems); assert.ok(offeredFrames.results >= resultItems);
    assert.ok(offeredFrames.schedules >= scheduleItems); assert.ok(offeredFrames.events >= eventItems);
    const wireItems = requestItems + resultItems + scheduleItems + eventItems;
    const wireFramesOffered = Object.values(offeredFrames).reduce((n, count) => n + count, 0n);
    assert.equal(sum(rows, 'acceptedFrames'), wireItems);
    assert.equal(sum(rows, 'duplicateFrames'), 0n);
    const seconds = result.simulatedMillis / 1000;
    const roots = result.receipts.length - expected.rejected, workflows = Number(workflowSum(rows, 'succeeded')), dispatches = total(rows, 'total');
    const workflowSteps = Number(workflowSum(rows, 'completed'));
    const instructionRounds = result.samples.map((sample, i) => {
      const previous = i ? result.samples[i - 1].rows : initial;
      const perCanister = sample.rows.map((row, c) => row.rts.lifetimeInstructions - previous[c].rts.lifetimeInstructions);
      assert.ok(perCanister.every(n => n >= 0n));
      return {total: perCanister.reduce((sum, n) => sum + n, 0n), perCanister};
    });
    const totalInstructions = instructions(rows) - instructions(initial);
    const feed = result.samples[workload.arrivalRounds - 1].rows;
    const feedSeconds = workload.arrivalRounds * roundMillis / 1000;
    const warmupRounds = Math.min(20, Math.floor(workload.arrivalRounds / 5));
    const warmup = warmupRounds ? result.samples[warmupRounds - 1].rows : initial;
    const steadySeconds = (workload.arrivalRounds - warmupRounds) * roundMillis / 1000;
    const run = {mode, workloadName, canisters, cycles: workload.cyclesPerRound * workload.arrivalRounds, batchItems, replicaProfile,
      replica: summarizeProfile(replicaProfile, workload.arrivalRounds, result.rounds),
      ingressPerSecond: workload.rate ?? null, ingressPerRound: workload.cyclesPerRound * mixSize, arrivalRounds: workload.arrivalRounds,
      ingressSubmitted: result.receipts.length, ingressRejected: expected.rejected,
      canisterLogEntries: logs.map(entries => entries.length), traps: 0, verifiedCanonicalBlocks, certifiedThrough,
      rootWorkflows: roots, childWorkflows: Number(expected.children), totalWorkflows: workflows,
      workflowSteps, workflowStepsPerSimulatedSecond: workflowSteps / seconds,
      processedEndpointMessages: endpointMessages(rows), endpointMessagesPerSimulatedSecond: Number(endpointMessages(rows)) / seconds,
      steadyArrivals: {fromRound: warmupRounds + 1, throughRound: workload.arrivalRounds, seconds: steadySeconds,
        endpointMessagesPerSecond: Number(endpointMessages(feed) - endpointMessages(warmup)) / steadySeconds,
        blocksPerSecond: (total(feed, 'total') - total(warmup, 'total')) / steadySeconds,
        pendingAtStart: total(warmup, 'pending'), pendingAtEnd: total(feed, 'pending')},
      taskAttempts: workflowSum(rows, 'attempts'),
      instructions: {total: totalInstructions, perCompletedStep: Number(totalInstructions) / workflowSteps,
        perBusinessBlock: Number(totalInstructions) / dispatches,
        meanPerRound: Number(totalInstructions) / result.rounds,
        peakAccountedRound: Math.max(...instructionRounds.map(r => Number(r.total))),
        peakAccountedCanisterRound: Math.max(...instructionRounds.flatMap(r => r.perCanister.map(Number))),
        peakHeapBytes: Math.max(...result.samples.flatMap(s => s.rows.map(r => Number(r.rts.heapBytes)))),
        peakLastMessageCollectorInstructions: Math.max(...result.samples.flatMap(s => s.rows.map(r => Number(r.rts.lastMessageCollectorInstructions))))},
      duringArrivals: {seconds: feedSeconds, admitted: total(feed, 'admitted'), rejected: total(feed, 'rejected'),
        processedEndpointMessages: endpointMessages(feed), endpointMessagesPerSecond: Number(endpointMessages(feed)) / feedSeconds,
        blocks: total(feed, 'total'), blocksPerSecond: total(feed, 'total') / feedSeconds,
        ingressBacklog: result.receipts.length - total(feed, 'admitted') - total(feed, 'rejected'), pendingWorkflows: total(feed, 'pending'),
        completedWorkflows: workflowSum(feed, 'succeeded'), completedSteps: workflowSum(feed, 'completed'),
        stepsPerSecond: Number(workflowSum(feed, 'completed')) / feedSeconds,
        workflowsPerSecond: Number(workflowSum(feed, 'succeeded')) / feedSeconds},
      drainMillis: (result.rounds - workload.arrivalRounds) * roundMillis,
      dispatches, requestItems, resultItems, scheduleItems, eventItems, wireItems,
      offeredFrames, wireFramesOffered, reofferedFrames: wireFramesOffered - wireItems,
      physicalCalls, crossCanisterMessages: physicalCalls * 2n,
      unbatchedProtocolCalls: wireItems, callsSaved: wireItems - physicalCalls, packingFactor: Number(wireItems) / Number(physicalCalls),
      // Direct RPC would return the business result in its reply, unlike this
      // durable asynchronous channel. Keep that estimate separate and honest.
      directRpcEquivalentCalls: requestItems + scheduleItems + eventItems,
      rounds: result.rounds, simulatedMillis: result.simulatedMillis, wallMillis,
      rootWorkflowsPerSimulatedSecond: roots / seconds, workflowsPerSimulatedSecond: workflows / seconds,
      dispatchesPerSimulatedSecond: dispatches / seconds,
      physicalCallsPerSimulatedSecond: Number(physicalCalls) / seconds,
      crossCanisterMessagesPerSimulatedSecond: Number(physicalCalls * 2n) / seconds,
      logicalRequestsPerSimulatedSecond: Number(requestItems + scheduleItems) / seconds,
      cyclesCharged: balancesBefore.reduce((n, x, i) => n + x - balancesAfter[i], 0),
      peakPending: Math.max(...result.samples.map(s => s.rows.reduce((n, r) => n + Number(r.pending), 0))),
      peakPhysicalPerCanister: Math.max(...rows.map(r => Number(r.transport.peakActiveCalls))),
      peakCallbackUnits: Math.max(...result.samples.flatMap(s => s.rows.map(r => Number(r.scheduler.callbackUnits)))),
      latencyMillis: {scope: 'admission-to-completion', retainedExecutions: latencies.length, totalExecutions: workflows,
        p50: percentile(0.5), p95: percentile(0.95), maximum: latencies.at(-1)},
      schedulerTurns: rows.reduce((n, r) => n + r.scheduler.turns, 0n),
      instructionYields: rows.reduce((n, r) => n + r.scheduler.instructionYields, 0n),
      // Preserve the pre-arrival query already taken above, so allocation and
      // reclamation can be reported as workload deltas without extra queries.
      initialRts: initial.map(row => row.rts),
      perCanister: rows,
      roundsSeries: result.samples.map((s, i) => ({round: s.round,
        submitted: Math.min(s.round, workload.arrivalRounds) * workload.cyclesPerRound * mixSize,
        admitted: total(s.rows, 'admitted'), rejected: total(s.rows, 'rejected'), completedWorkflows: workflowSum(s.rows, 'succeeded'),
        completedSteps: workflowSum(s.rows, 'completed'),
        processedEndpointMessages: endpointMessages(s.rows), blocks: total(s.rows, 'total'),
        endpointMessagesPerSecond: Number(endpointMessages(s.rows) - endpointMessages(i ? result.samples[i - 1].rows : initial)) * 1000 / roundMillis,
        blocksPerSecond: (total(s.rows, 'total') - total(i ? result.samples[i - 1].rows : initial, 'total')) * 1000 / roundMillis,
        stepsPerSecond: Number(workflowSum(s.rows, 'completed') - (i ? workflowSum(result.samples[i - 1].rows, 'completed') : 0n)) * 1000 / roundMillis,
        accountedInstructions: instructionRounds[i].total, perCanisterInstructions: instructionRounds[i].perCanister,
        rts: s.rows.map(row => row.rts),
        pending: total(s.rows, 'pending'), sentBatches: sum(s.rows, 'sentBatches'),
        backlog: s.rows.reduce((n, r) => n + Number(r.transport.outgoing + r.transport.incoming), 0)})),
    };
    runs.push(run);
    console.log(JSON.stringify({canisters, rate: workload.rate, batchItems, roots, rounds: run.rounds, calls: physicalCalls, saved: run.callsSaved,
      packing: run.packingFactor.toFixed(2), workflowsPerSimulatedSecond: run.workflowsPerSimulatedSecond.toFixed(2),
      workflowStepsPerSimulatedSecond: run.workflowStepsPerSimulatedSecond.toFixed(2),
      endpointMessagesPerSecond: run.endpointMessagesPerSimulatedSecond.toFixed(2), blocksPerSecond: run.dispatchesPerSimulatedSecond.toFixed(2)}, json));
    await writeFile(new URL(`${stem}.json`, directory), JSON.stringify({manifest, runs}, json, 2) + '\n');
    await writeFile(new URL(`${stem}.md`, directory), report({manifest, runs}));
  } finally {await session.shutdown()}
}
