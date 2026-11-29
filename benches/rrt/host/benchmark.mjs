import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {createReadStream} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {flagValue, instructionBudget, checkWasm, reserveResults, selectBlockVerifier} from '../support/run-io.mjs';
import {Principal} from '@icp-sdk/core/principal';
import {getBlocks, getTipCertificate, hashBlock} from '../support/rechain-client.mjs';
import {verifyTipCertificate} from '../../../tests/pocketic/rechain-verification.mjs';
import {group, options, states, drained, json, owner, canisterLogs, kinds, heavyKinds, receiptTimes, latencySummary} from './support.mjs';
import {load, expectedWork} from './load.mjs';
import {report} from './report.mjs';
import {session as createSession} from './session.mjs';
import {summarizeProfile} from './profile.mjs';
import {instructions} from './runtime-metrics.mjs';
import {measureMaintenanceTail, combinedTotals} from './maintenance-tail.mjs';
import {capturePageProfiles, summarizePageInterval} from './page-profile.mjs';
import {buildDirectory} from '../support/harness.mjs';
import {verifyBuild} from '../../../tests/pocketic/verify-build.mjs';
import {resources} from '../../../tests/pocketic/resources.mjs';
import {instructionProfiles, profileDelta} from '../../../tests/pocketic/instruction-profile.mjs';
import {startNativeMemoryTrace} from '../../../tests/pocketic/native-memory-trace.mjs';
import {runtimeSourceUrls} from '../../../tests/pocketic/wire-runtime.mjs';

const get = (key, fallback) => flagValue(process.argv, key, fallback);
const loads = get('loads', '1,8,32').split(',').map(Number);
const canisters = Number(get('canisters', '16'));
const workloadName = get('workload', 'heavy');
assert.ok(['mixed', 'heavy'].includes(workloadName));
const selectedKinds = workloadName === 'heavy' ? heavyKinds : kinds;
const mixSize = canisters * selectedKinds.length;
const roundMillis = Number(get('round-ms', '600'));
const rates = get('rates', '1000').split(',').filter(Boolean).map(Number);
const arrivalRounds = Number(get('arrival-rounds', '30'));
const mode = rates.length ? 'sustained' : 'burst';
const crossSubnet = get('topology', 'same') === 'cross';
const batchSizes = get('batches', '1024').split(',').map(Number);
const budget = instructionBudget(get('budget', '500000000'));
const concurrency = Number(get('concurrency', '4096'));
const batchBytes = Number(get('batch-bytes', '1900000'));
const callbacks = Number(get('callbacks', '40'));
const maxRounds = Number(get('max-rounds', '1000'));
const tailMaxRounds = Number(get('tail-max-rounds', '100'));
const tailRegionFlag = get('tail-region-stats', 'false');
assert.ok(['false', 'true'].includes(tailRegionFlag));
const tailRegionStats = tailRegionFlag === 'true';
assert.ok(Number.isSafeInteger(tailMaxRounds) && tailMaxRounds > 0);
const profilingBinary = get('pocket-ic', '');
const nativeTraceFlag = get('memory-tracing', 'false');
assert.ok(['false', 'true'].includes(nativeTraceFlag));
const nativeMemoryTracing = nativeTraceFlag === 'true';
const traceScope = get('trace-scope', 'window');
assert.ok(['window', 'complete'].includes(traceScope));
const traceStartRound = Number(get('trace-start-round', '15'));
const traceRounds = Number(get('trace-rounds', '3'));
assert.ok(Number.isSafeInteger(traceStartRound) && traceStartRound > 0);
assert.ok(Number.isSafeInteger(traceRounds) && traceRounds > 0 && traceStartRound + traceRounds - 1 <= maxRounds);
assert.ok(!nativeMemoryTracing || profilingBinary, 'Native memory tracing requires an explicit custom PocketIC binary');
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

async function hashFile(path) {
  const hash = createHash('sha256'); for await (const chunk of createReadStream(path)) hash.update(chunk); return hash.digest('hex');
}
const exec = (cmd, args, cwd) => spawnSync(cmd, args, {cwd, encoding: 'utf8'}).stdout.trim();

const binary = profilingBinary ? resolve(profilingBinary) : new URL('../../../cdk-rsx/tmp/pocketic16/pocket-ic', import.meta.url).pathname;
const buildPath = resolve(get('build-manifest', new URL('manifest.json', buildDirectory).pathname));
const {manifest: build, filesChecked} = await verifyBuild(buildPath);
await selectBlockVerifier(build);
const pageMetadata = build.pageProfile?.metadata ?? null;
const wasmSha256 = await hashFile(new URL('reactor_cell.wasm', buildDirectory));
checkWasm(process.argv, wasmSha256);
assert.equal(build.wasmSha256 ?? build.outputs?.find(f => f.path.endsWith('.wasm'))?.sha256, wasmSha256, 'Build provenance must match the measured Wasm');
const harness = await Promise.all(['benchmark','support','session','load','report','profile','runtime-metrics','maintenance-tail','page-profile'].map(async name => {const path=fileURLToPath(new URL(`./${name}.mjs`,import.meta.url));const bytes=await readFile(path);return {path,bytes:bytes.length,sha256:createHash('sha256').update(bytes).digest('hex'),source:bytes.toString('utf8')}}));
for (const url of [...['../../../tests/pocketic/native-memory-trace.mjs',
  '../../../tests/pocketic/verify-build.mjs',
  '../../../tests/pocketic/package.json',
  '../../../tests/pocketic/package-lock.json',
  '../../../tests/pocketic/rechain-verification.mjs',
  '../support/run-io.mjs', '../support/harness.mjs', '../support/rechain-client.mjs', '../support/tripwire-client.mjs',
  '../../../tests/pocketic/resources.mjs',
  '../../../tests/pocketic/session.mjs',
  '../../../tests/pocketic/strict-tick.mjs',
  '../../../tests/pocketic/instruction-profile.mjs',
  '../../../tests/pocketic/reactor-wire.mjs', '../../../tests/pocketic/wire-client.mjs',
  '../../../tests/pocketic/wire-runtime.mjs'].map(relative => new URL(relative, import.meta.url)), ...runtimeSourceUrls]) {
  const path = fileURLToPath(url), bytes = await readFile(path);
  harness.push({path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex'), source: bytes.toString('utf8')});
}
const manifest = {
  harness,
  measuredAt: new Date().toISOString(), pocketIcServerUrl: process.env.RRT_PIC_SERVER_URL ?? null, pocketIc: exec(binary, ['--version']), pocketIcBinary: binary, pocketIcSha256: await hashFile(binary),
  wasmSha256, artifactDirectory: buildDirectory.pathname,
  implementation: build.implementation ?? 'motoko', build, verifiedBuildFiles: filesChecked,
  configuration: {mode, workloadName, selectedKinds, canisters, mixSize, roundMillis, crossSubnet, budget, concurrency, batchBytes, callbacks,
    loads, rates, arrivalRounds, maxRounds, batchSizes, tailMaxRounds, tailRegionStats, pageProfiling: Boolean(pageMetadata),
    nativeMemoryTracing, nativeTraceWindow: nativeMemoryTracing && traceScope === 'window' ? {startRound: traceStartRound, rounds: traceRounds} : null, nativeTraceScope: nativeMemoryTracing ? traceScope : null, replicaProfiling: Boolean(profilingBinary), replicaRoundInstructions: replicaRoundInstructions || null,
    replicaNonDtsInstructions: replicaNonDtsInstructions || null, dts: true, benchmarkingInstructionLimits: false},
  scope: `Replica execution simulation, not a mainnet TPS prediction. No consensus/network simulation. ${canisters} cells, seven definitions each, running the ${workloadName} mix; ${selectedKinds.filter(k => k === 'Child').length}/${selectedKinds.length} root workflows await block notifications.`,
  endpointMessages: 'Completed Reactor router request/notification deliveries, counted by receivers. Excludes response/event frames, expired requests, deferred attempts, wire duplicates and physical batch envelopes.',
  counting: 'sentBatches is every application cross-canister update attempt. Each successful attempt has an ack response. Request/result/event items count separately; returned results are independent batch calls. Self async launchers and timers are not cross-canister messages. No application calls bypass Reactor.',
  steps: 'A workflow step is one completed graph-state visit, including transforms, choices, waits, parallel control and terminal states. Parallel branch and child visits count separately; retries are attempts of the same visit. Native RRT counters survive result pruning and qualified KEEP upgrades. No upgrades occur during throughput measurements.',
  instructions: nativeMemoryTracing
    ? `Native host MemoryAccessTrace records complete finished replicated Wasm entry instructions and the included heap-page component. ${traceScope === 'window' ? 'Only the bounded execution-start cohort is traced; these are not whole-workload instruction totals.' : 'The complete primary workload and normal maintenance tail are traced; setup and subsequent management inspection are excluded.'} Query/inspect/composite-query callback rows are preserved separately; no cycle conversion or additional Wasm observer is used.`
    : `Unavailable/null for Rust. When reported by Motoko: delta of RTS cumulative lifetime instructions across all ${canisters} canisters, including mutator and GC work, sampled with read-only queries after each round. Accounting occurs when a message completes: DTS work may be charged to its finishing round, and trapped work is not retained. This is not the exact replica round instruction metric and excludes native scheduler overhead. Last-message mutator/collector fields are samples, not cumulative totals.`,
};
const runs = [];
const workloads = mode === 'sustained'
  ? rates.map(rate => ({rate, cyclesPerRound: rate * roundMillis / (mixSize * 1000), ingressPerRound: rate * roundMillis / 1000, arrivalRounds}))
  : loads.map(cycles => ({cyclesPerRound: cycles, arrivalRounds: 1}));
const directory = get('results-dir', '') ? pathToFileURL(resolve(get('results-dir')) + '/') : new URL('../tmp/results/', import.meta.url);
const stem = `${workloadName}-${mode === 'sustained' ? `sustained-${arrivalRounds}rounds-${rates.join('-')}rps-` : `burst-${loads.join('-')}mixes-`}${canisters}can-${crossSubnet ? 'cross' : 'same'}-${roundMillis}ms-${budget}-concurrency${concurrency}-batches${batchSizes.join('-')}-bytes${batchBytes}-callbacks${callbacks}-${manifest.wasmSha256.slice(0, 8)}${nativeMemoryTracing ? `-native-trace-${traceScope === 'complete' ? 'complete' : `r${traceStartRound}-${traceStartRound + traceRounds - 1}`}` : ''}${profilingBinary ? `-pic${manifest.pocketIcSha256.slice(0, 8)}-round${replicaRoundInstructions || 'default'}-nd${replicaNonDtsInstructions || 'default'}` : ''}`;
const output = await reserveResults(directory, stem);
try {
for (const workload of workloads) for (const batchItems of batchSizes) {
  const session = await createSession(options(crossSubnet, canisters), {binary,
    roundInstructions: replicaRoundInstructions, nonDtsInstructions: replicaNonDtsInstructions});
  let nativeTrace = null;
  let nativeWindow = null;
  try {
    const pic = session.pic;
    const cells = await group(pic, {canisters, batchItems, budget, concurrency, batchBytes, callbacks, crossSubnet});
    const resourcesBefore = await resources(pic, cells, Principal.anonymous());
    const profileBefore = await instructionProfiles(pic, cells);
    const pagePrefix = `${stem}-${workload.rate ?? workload.cyclesPerRound}load-${batchItems}batch-pages`;
    const pageBefore = pageMetadata ? await capturePageProfiles(pic, cells, pageMetadata, owner, directory, `${pagePrefix}-before`) : null;
    const initial = await states(cells);
    assert.ok(initial.every(drained));
    assert.equal(sum(initial, 'sentBatches'), 0n);
    const balancesBefore = await Promise.all(cells.map(c => pic.getCyclesBalance(c.canisterId)));
    const initialTime = await pic.getTime();
    const initialReplicaProfile = session.profile ? await session.profile() : null;
    const replicaProfile = initialReplicaProfile ? {initial: initialReplicaProfile, rounds: []} : null;
    const traceBoundary = async (rows, round, submitted) => ({round, submitted,
      icTimeMillis: await pic.getTime(), admitted: total(rows, 'admitted'), rejected: total(rows, 'rejected'),
      pending: total(rows, 'pending'), completedSteps: workflowSum(rows, 'completed'),
      taskAttempts: workflowSum(rows, 'attempts'), completedWorkflows: workflowSum(rows, 'succeeded'),
      processedEndpointMessages: endpointMessages(rows), blocks: total(rows, 'total'),
      physicalCalls: sum(rows, 'sentBatches'), acceptedFrames: sum(rows, 'acceptedFrames'),
      offeredFrames: ['sentRequests', 'sentResults', 'sentNotifications', 'sentEvents']
        .reduce((n, field) => n + sum(rows, field), 0n)});
    const traceTransition = async (rows, round, submitted) => {
      if (!nativeMemoryTracing) return;
      if (round === (traceScope === 'complete' ? 0 : traceStartRound - 1)) {
        nativeWindow = {mode: traceScope, startRound: traceScope === 'complete' ? 1 : traceStartRound, rounds: traceScope === 'complete' ? null : traceRounds,
          start: await traceBoundary(rows, round, submitted),
          serverUrl: process.env.RRT_PIC_SERVER_URL ?? null, instancePath: pic.client.instancePath,
          canisterIds: cells.map(cell => cell.canisterId.toText()),
          scope: traceScope === 'complete'
            ? 'Complete finished entries from before primary workload through ordinary publication/maintenance completion. Setup and subsequent management inspection are excluded.'
            : 'Complete entries selected at execution start in the fixed round window. DTS entries may finish after stop; final export follows ordinary workload and maintenance completion. Boundary work deltas are not equal-work normalization and totals are not whole-workload instructions.'};
        nativeTrace = await startNativeMemoryTrace(pic, cells, directory,
          `${workload.rate ?? workload.cyclesPerRound}load-${batchItems}batch`);
        console.log(JSON.stringify({nativeTraceStarted: nativeWindow}, json));
      }
      if (traceScope === 'window' && round === traceStartRound + traceRounds - 1 && nativeTrace) {
        await nativeTrace.stop();
        nativeWindow.end = await traceBoundary(rows, round, submitted);
        nativeWindow.completedWorkDelta = Object.fromEntries(Object.entries(nativeWindow.end)
          .filter(([key]) => !['round', 'icTimeMillis'].includes(key))
          .map(([key, value]) => [key, value - nativeWindow.start[key]]));
        console.log(JSON.stringify({nativeTraceStopped: nativeWindow}, json));
      }
    };
    await traceTransition(initial, 0, 0);
    const wallStart = performance.now();
    let previousInstructions = instructions(initial);
    const result = await load(pic, cells, {...workload, selectedKinds, roundMillis, maxRounds, returnPartial: true,
      onRound: async (rows, round, submitted) => {
        await traceTransition(rows, round, submitted);
        if (nativeTrace) await nativeTrace.flush();
        if (replicaProfile) replicaProfile.rounds.push({round, profile: await session.profile()});
        const currentInstructions = instructions(rows);
        const roundInstructions = currentInstructions === null || previousInstructions === null ? null : currentInstructions - previousInstructions;
        assert.ok(roundInstructions === null || roundInstructions >= 0n);
        previousInstructions = currentInstructions;
        if (round % 10 === 0 || round === workload.arrivalRounds) console.log(JSON.stringify({canisters, rate: workload.rate,
          batchItems, round, submitted, admitted: total(rows, 'admitted'), rejected: total(rows, 'rejected'),
          pending: total(rows, 'pending'), completedSteps: workflowSum(rows, 'completed'), completedWorkflows: workflowSum(rows, 'succeeded'),
          processedEndpointMessages: endpointMessages(rows), blocks: total(rows, 'total'),
          accountedInstructions: roundInstructions, heapMiB: rows.map(r => r.rts ? Math.round(Number(r.rts.heapBytes) / 1048576) : null),
          lastGcMillions: rows.map(r => r.rts ? Math.round(Number(r.rts.lastMessageCollectorInstructions) / 1e6) : null),
          ...(replicaProfile ? {replica: replicaProfile.rounds.at(-1).profile.subnets.map(({last_round: r}) => ({
            stop: r.stop_reason, wasm: r.wasm_instructions, charged: r.charged_instructions,
            threads: r.threads.map(t => t.charged_instructions), rateLimited: r.rate_limited_canisters.length}))} : {})}, json));
      },
    });
    const wallMillis = performance.now() - wallStart;
    if (nativeMemoryTracing && traceScope === 'window') assert.ok(nativeWindow?.end, 'Workload ended before the requested trace window closed');
    const nativePrimary = nativeTrace && traceScope === 'complete' ? await nativeTrace.capture('primary') : null;
    if (nativePrimary) nativeWindow.primaryEnd = await traceBoundary(result.rows, result.rounds, result.receipts.length);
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
      let pageFailure = null;
      if (pageMetadata) {
        try {
          const pages = await capturePageProfiles(pic, cells, pageMetadata, owner, directory, `${pagePrefix}-failed`);
          pageFailure = summarizePageInterval(pageBefore, pages, pageMetadata);
        } catch (error) {pageFailure = {error: String(error)}}
      }
      const failure = {manifest, workload, batchItems, reason, replicaProfile, pageProfile: pageFailure,
        rounds: result.rounds, simulatedMillis: result.simulatedMillis, wallMillis, logs, rows: result.rows,
        samples: result.samples, admissions: result.receipts.map(({cell, kind, reply}) => ({cell, kind, reply}))};
      const path = new URL(`${stem}-${workload.rate ?? workload.cyclesPerRound}load-${batchItems}batch-failed.json`, directory);
      await writeFile(path, JSON.stringify(failure, json, 2) + '\n', {flag: 'wx'});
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
      if (row.total > 0n) assert.equal(Principal.fromUint8Array(row.lastCaller.some).toText(), owner.toText());
    }
    const finalTime = await pic.getTime();
    assert.equal(finalTime - initialTime, result.simulatedMillis, 'Only explicit rounds may advance the measurement clock');
    const balancesAfter = await Promise.all(cells.map(c => pic.getCyclesBalance(c.canisterId)));
    const latencies = [], rootLatencies = [], queueDelays = [];
    // Observer queries do not advance IC time, but their traces share the
    // instance-wide recording budget. Export during the audit as well as ticks.
    const receivedTimes = await receiptTimes(cells, result.receipts, {
      onBatch: nativeTrace ? async count => {
        if (count % 512 === 0) await nativeTrace.flush();
      } : undefined,
    });
    if (nativeTrace) await nativeTrace.flush();
    let verifiedCanonicalBlocks = 0;
    const certifiedThrough = [];
    for (const [i, cell] of cells.entries()) {
      const info = await cell.actor.get_chain_info({from: null}, null);
      assert.equal(info.ok.log_length, result.rows[i].total, 'Each committed action must have exactly one permanent block');
      const length = info.ok.log_length;
      if (length) {
        const ranges = [{start: 0n, length: 32n}];
        if (length > 32n) ranges.push({start: length > 64n ? length - 32n : 32n, length: 32n});
        const sampled = await getBlocks(cell.actor, ranges);
        assert.equal(sampled.blocks.length, Number(length < 64n ? length : 64n));
        const certificate = (await getTipCertificate(cell.actor)).some;
        await verifyTipCertificate(pic, cell.canisterId, certificate);
        // Rechain publishes certificates on a fixed deadline under load. Check
        // the published block without ticking to flush its deferred tail.
        const tip = certificate.tips.find(value => value.chain === 0)?.tip.value;
        assert.ok(tip && tip.index < length);
        const published = sampled.blocks.find(value => value.id === tip.index)
          ?? (await getBlocks(cell.actor, [{start: tip.index, length: 1n}])).blocks[0];
        assert.equal(published.id, tip.index);
        assert.deepEqual(hashBlock(published.block), Uint8Array.from(tip.hash));
        certifiedThrough.push(tip.index);
        verifiedCanonicalBlocks += sampled.blocks.length;
      }
      for (const kind of new Set(selectedKinds)) {
        let from = null;
        do {
          const page = (await cell.actor.takt_inspect({tag: kind, value: {tag: 'Executions', value: {from, limit: 64n}}})).value.value;
          for (const execution of page.items) {
            assert.equal(execution.status.tag, 'Succeeded');
            latencies.push(Number(execution.finishedAt.some - execution.createdAt) / 1_000_000);
            const receivedAt = receivedTimes[i].get(`${kind}:${execution.id}`);
            if (receivedAt !== undefined) {
              assert.ok(execution.createdAt >= receivedAt, 'Workflow cannot start before receipt');
              rootLatencies.push(Number(execution.finishedAt.some - receivedAt) / 1_000_000);
              queueDelays.push(Number(execution.createdAt - receivedAt) / 1_000_000);
            }
          }
          from = page.nextFrom;
        } while (from !== null);
      }
      if (nativeTrace) await nativeTrace.flush();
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
    if (cells.every(cell => cell.deferredAdmission) && latencies.length === workflows) {
      assert.equal(rootLatencies.length, roots, 'Every retained root must resolve to a receipt timestamp');
    }
    const instructionRounds = instructions(initial) === null ? null : result.samples.map((sample, i) => {
      const previous = i ? result.samples[i - 1].rows : initial;
      const perCanister = sample.rows.map((row, c) => row.rts.lifetimeInstructions - previous[c].rts.lifetimeInstructions);
      assert.ok(perCanister.every(n => n >= 0n));
      return {total: perCanister.reduce((sum, n) => sum + n, 0n), perCanister};
    });
    const totalInstructions = instructionRounds === null ? null : instructions(rows) - instructions(initial);
    const feed = result.samples[workload.arrivalRounds - 1].rows;
    const feedSeconds = workload.arrivalRounds * roundMillis / 1000;
    const warmupRounds = Math.min(20, Math.floor(workload.arrivalRounds / 5));
    const warmup = warmupRounds ? result.samples[warmupRounds - 1].rows : initial;
    const steadySeconds = (workload.arrivalRounds - warmupRounds) * roundMillis / 1000;
    const instructionProfile = profileDelta(profileBefore, await instructionProfiles(pic, cells));
    const pageAfter = pageMetadata ? await capturePageProfiles(pic, cells, pageMetadata, owner, directory, `${pagePrefix}-primary`) : null;
    const run = {mode, workloadName, canisters, cycles: workload.cyclesPerRound * workload.arrivalRounds, batchItems, replicaProfile,
      nativeMemoryTrace: nativeWindow ? (traceScope === 'complete' ? {scope: 'complete', boundaries: nativeWindow, primary: nativePrimary} : {window: nativeWindow, cohort: null}) : null,
      resourcesBefore, instructionProfile, pageProfile: pageMetadata ? {primary: summarizePageInterval(pageBefore, pageAfter, pageMetadata)} : null,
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
      instructions: instructionRounds === null ? null : {total: totalInstructions, perCompletedStep: Number(totalInstructions) / workflowSteps,
        perBusinessBlock: Number(totalInstructions) / dispatches,
        meanPerRound: Number(totalInstructions) / result.rounds,
        peakAccountedRound: Math.max(...instructionRounds.map(r => Number(r.total))),
        peakAccountedCanisterRound: Math.max(...instructionRounds.flatMap(r => r.perCanister.map(Number))),
        peakHeapBytes: Math.max(...result.samples.flatMap(s => s.rows.map(r => Number(r.rts.heapBytes)))),
        peakLastMessageCollectorInstructions: Math.max(...result.samples.flatMap(s => s.rows.map(r => Number(r.rts.lastMessageCollectorInstructions))))},
      duringArrivals: {seconds: feedSeconds, admitted: total(feed, 'admitted'), rejected: total(feed, 'rejected'),
        processedEndpointMessages: endpointMessages(feed), endpointMessagesPerSecond: Number(endpointMessages(feed)) / feedSeconds,
        blocks: total(feed, 'total'), blocksPerSecond: total(feed, 'total') / feedSeconds,
        ingressBacklog: result.receipts.length - total(feed, 'admitted') - total(feed, 'rejected'),
        durableRequestsQueued: feed.reduce((n, row) => n + Number(row.queuedRequests ?? 0n), 0),
        pendingWorkflows: total(feed, 'pending'),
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
      deferredAdmission: cells.every(cell => cell.deferredAdmission),
      rootLatencyMillis: latencySummary(rootLatencies, 'request receipt to completion; excludes IC ingress queue', roots),
      queueDelayMillis: latencySummary(queueDelays, 'durable request receipt to workflow start', roots),
      latencyMillis: {scope: 'admission-to-completion', retainedExecutions: latencies.length, totalExecutions: workflows,
        p50: percentile(0.5), p95: percentile(0.95), maximum: latencies.at(-1)},
      schedulerTurns: rows.reduce((n, r) => n + r.scheduler.turns, 0n),
      instructionYields: rows.reduce((n, r) => n + r.scheduler.instructionYields, 0n),
      // Preserve the pre-arrival query already taken above, so allocation and
      // reclamation can be reported as workload deltas without extra queries.
      initialRts: initial.map(row => row.rts ?? null),
      perCanister: rows,
      roundsSeries: result.samples.map((s, i) => ({round: s.round,
        submitted: Math.min(s.round, workload.arrivalRounds) * workload.cyclesPerRound * mixSize,
        admitted: total(s.rows, 'admitted'), rejected: total(s.rows, 'rejected'), completedWorkflows: workflowSum(s.rows, 'succeeded'),
        completedSteps: workflowSum(s.rows, 'completed'),
        processedEndpointMessages: endpointMessages(s.rows), blocks: total(s.rows, 'total'),
        endpointMessagesPerSecond: Number(endpointMessages(s.rows) - endpointMessages(i ? result.samples[i - 1].rows : initial)) * 1000 / roundMillis,
        blocksPerSecond: (total(s.rows, 'total') - total(i ? result.samples[i - 1].rows : initial, 'total')) * 1000 / roundMillis,
        stepsPerSecond: Number(workflowSum(s.rows, 'completed') - (i ? workflowSum(result.samples[i - 1].rows, 'completed') : 0n)) * 1000 / roundMillis,
        accountedInstructions: instructionRounds?.[i].total ?? null, perCanisterInstructions: instructionRounds?.[i].perCanister ?? null,
        rts: s.rows.map(row => row.rts ?? null),
        pending: total(s.rows, 'pending'), sentBatches: sum(s.rows, 'sentBatches'),
        backlog: s.rows.reduce((n, r) => n + Number(r.transport.outgoing + r.transport.incoming), 0)})),
    };
    runs.push(run);
    // Persist the primary result before any tail or management call can fail.
    await output.write(JSON.stringify({manifest, runs}, json, 2) + '\n', report({manifest, runs}));
    try {
      run.maintenanceTail = await measureMaintenanceTail(pic, cells, {
        primary: run, balancesBefore: balancesAfter, timeBefore: finalTime,
        maxRounds: tailMaxRounds, regionStats: tailRegionStats,
        onRound: nativeTrace ? () => nativeTrace.flush() : undefined,
      });
      if (!run.maintenanceTail.finished) throw new Error(run.maintenanceTail.reason);
    } catch (error) {
      run.maintenanceTail = error.maintenanceTail ?? run.maintenanceTail ?? {finished: false, reason: String(error)};
      if (pageMetadata) {
        try {
          const pages = await capturePageProfiles(pic, cells, pageMetadata, owner, directory, `${pagePrefix}-tail-failed`);
          run.pageProfile.failedTail = summarizePageInterval(pageAfter, pages, pageMetadata);
        } catch (pageError) {run.pageProfile.failedTail = {error: String(pageError)}}
      }
      const path = new URL(`${stem}-${workload.rate ?? workload.cyclesPerRound}load-${batchItems}batch-tail-failed.json`, directory);
      await writeFile(path, JSON.stringify({manifest, workload, batchItems, primary: run, maintenanceTail: run.maintenanceTail}, json, 2) + '\n', {flag: 'wx'});
      await output.write(JSON.stringify({manifest, runs}, json, 2) + '\n', report({manifest, runs}));
      throw new Error(`Publication/maintenance tail failed; saved diagnostics in ${path.pathname}`, {cause: error});
    }
    run.completedWithMaintenance = combinedTotals(run, run.maintenanceTail);
    if (nativeTrace) {
      await nativeTrace.stop();
      if (traceScope === 'complete') {
        const completed = await nativeTrace.capture('completed');
        run.nativeMemoryTrace.completedWithMaintenance = completed;
        run.nativeMemoryTrace.tail = Object.fromEntries(Object.entries(completed.replicated).map(([key, value]) => {
          const difference = value - nativePrimary.replicated[key];
          assert.ok(difference >= 0);
          return [key, difference];
        }));
        nativeWindow.exportTimeMillis = await pic.getTime();
      } else run.nativeMemoryTrace.cohort = await nativeTrace.capture('cohort-completed');
      run.nativeMemoryTrace.exportedAfterRound = run.completedWithMaintenance.rounds;
    }
    if (pageMetadata) {
      const pageTail = await capturePageProfiles(pic, cells, pageMetadata, owner, directory, `${pagePrefix}-tail`);
      run.pageProfile.tail = summarizePageInterval(pageAfter, pageTail, pageMetadata);
      run.pageProfile.completedWithMaintenance = summarizePageInterval(pageBefore, pageTail, pageMetadata);
    }
    // These management updates can execute further rounds. Keep their memory
    // observations explicitly outside both measured intervals.
    run.resourcesAfterDrain = {...await resources(pic, cells, Principal.anonymous()),
      scope: 'Sampled after the measured publication/maintenance tail; management inspection can execute further replica rounds, outside both timed intervals. Logical allocation lengths, not live payload or resident RAM.'};
    console.log(JSON.stringify({maintenanceTail: {rounds: run.maintenanceTail.rounds,
      simulatedMillis: run.maintenanceTail.simulatedMillis, cyclesCharged: run.maintenanceTail.cyclesCharged,
      messageInstructions: run.maintenanceTail.messageInstructions?.total ?? null,
      instructions: run.maintenanceTail.instructions?.total ?? null,
      certifiedThrough: run.maintenanceTail.certifiedThrough}, completedWithMaintenance: run.completedWithMaintenance}, json));
    console.log(JSON.stringify({canisters, rate: workload.rate, batchItems, roots, rounds: run.rounds, calls: physicalCalls, saved: run.callsSaved,
      packing: run.packingFactor.toFixed(2), workflowsPerSimulatedSecond: run.workflowsPerSimulatedSecond.toFixed(2),
      workflowStepsPerSimulatedSecond: run.workflowStepsPerSimulatedSecond.toFixed(2),
      endpointMessagesPerSecond: run.endpointMessagesPerSimulatedSecond.toFixed(2), blocksPerSecond: run.dispatchesPerSimulatedSecond.toFixed(2)}, json));
    await output.write(JSON.stringify({manifest, runs}, json, 2) + '\n', report({manifest, runs}));
  } finally {
    try {
      if (nativeTrace && !nativeTrace.has(traceScope === 'complete' ? 'completed' : 'cohort-completed')) {
        try {await nativeTrace.capture('failed')} catch (error) {console.error('Could not preserve failed native trace:', error)}
      }
      if (nativeTrace) await nativeTrace.stop();
    } finally {await session.shutdown()}
  }
}
} finally {await output.close()}
