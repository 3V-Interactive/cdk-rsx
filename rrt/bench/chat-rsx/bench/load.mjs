import assert from 'node:assert/strict';
import {states} from './support.mjs';
import {counters, subtract, isDrained, latencyDelta, assessSustainability, verifyProfileRound} from './metrics.mjs';
import {mapConcurrent} from './io.mjs';

export async function runLoad({pic, cells, workload, options, ratePerSubnet, startSequence = 0,
  profile, progress = () => {}}) {
  const initialRows = await states(cells, options.readConcurrency);
  assert.ok(isDrained(initialRows), 'Each offered-load trial must start drained');
  const base = counters(initialRows);
  const startTime = await pic.getTime();
  const balancesBefore = await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)));
  const totalRate = ratePerSubnet * options.subnets;
  const feedRounds = options.warmupRounds + options.measureRounds;
  const totalOffers = Math.floor(totalRate * feedRounds * options.roundMillis / 1000);
  const sampleEvery = Math.max(1, Math.ceil(totalOffers / options.statusSample));
  const wallStart = performance.now();
  const unread = cells.map(() => []), processed = cells.map(() => 0);
  const series = [], sampled = [], errors = [];
  const initialProfile = profile ? await profile() : null;
  const profiles = initialProfile ? {initial: initialProfile, rounds: []} : null;
  const routing = {sameCanister: 0, sameSubnetOtherCanister: 0, crossSubnet: 0,
    bySubnetPair: Array.from({length: options.subnets}, () => Array(options.subnets).fill(0))};
  const kinds = {channel: 0, dm: 0};
  const channelSends = Array(workload.channelCount).fill(0);
  const destinationSends = Array(cells.length).fill(0);
  const activeUsers = new Set();
  const submissionsBySubnet = Array(options.subnets).fill(0);
  const hostTotals = {submitMillis: 0, advanceMillis: 0, tickMillis: 0, statsMillis: 0, admissionReadMillis: 0, profileMillis: 0};
  let submitted = 0, ingressPayloadBytes = 0, applicationPayloadBytes = 0, readReplies = 0,
    admissionRejected = 0, ingressErrors = 0, warmupRows = initialRows, finalRows = initialRows,
    finished = false, lastRound = 0, lastProgress = performance.now();
  for (let round = 1; round <= feedRounds + options.maxDrainRounds; round++) {
    const roundWallStart = performance.now(), host = {};
    const phase = round <= options.warmupRounds ? 'warmup' : round <= feedRounds ? 'measure' : 'drain';
    let offeredThisRound = 0, payloadThisRound = 0;
    if (round <= feedRounds) {
      const desired = Math.floor(round * totalRate * options.roundMillis / 1000);
      offeredThisRound = desired - submitted;
      // Keep at most one small host-side batch materialized. The replica does
      // no execution while we enqueue: only the explicit tick below executes.
      function* messages() {
        for (let offset = 0; offset < offeredThisRound; offset++) yield workload.message(startSequence + submitted + offset);
      }
      await mapConcurrent(messages(), options.submitConcurrency ?? 64, async message => {
          const cell = cells[message.senderShard];
          const targetSubnet = Math.floor(message.targetShard / options.canistersPerSubnet);
          const sourceSubnet = cell.subnetIndex;
          const handle = await cell.submit(message);
          const ordinal = message.sequence - startSequence;
          const sample = ordinal % sampleEvery === 0 || ordinal === totalOffers - 1;
          const receipt = {cell: message.senderShard, sequence: message.sequence, kind: message.kind, targetShard: message.targetShard,
            targetId: message.targetId, senderId: message.senderId, nonce: message.nonce, submittedRound: round, read: handle.read, sample};
          unread[message.senderShard].push(receipt);
          if (sample) sampled.push(receipt);
          ingressPayloadBytes += handle.payloadBytes;
          payloadThisRound += handle.payloadBytes;
          applicationPayloadBytes += message.body.byteLength;
          kinds[message.kind]++;
          activeUsers.add(message.senderIndex);
          if (message.kind === 'channel') channelSends[message.targetIndex]++;
          destinationSends[message.targetShard]++;
          submissionsBySubnet[sourceSubnet]++;
          routing.bySubnetPair[sourceSubnet][targetSubnet]++;
          if (message.senderShard === message.targetShard) routing.sameCanister++;
          else if (sourceSubnet === targetSubnet) routing.sameSubnetOtherCanister++;
          else routing.crossSubnet++;
      });
      submitted = desired;
    }
    host.submitMillis = performance.now() - roundWallStart;
    let phaseStart = performance.now();
    await pic.advanceTime(options.roundMillis);
    host.advanceMillis = performance.now() - phaseStart;
    phaseStart = performance.now();
    await pic.tick(1);
    host.tickMillis = performance.now() - phaseStart;
    lastRound = round;
    phaseStart = performance.now();
    finalRows = await states(cells, options.readConcurrency);
    host.statsMillis = performance.now() - phaseStart;
    if (round === options.warmupRounds) warmupRows = finalRows;
    const current = subtract(counters(finalRows), base);
    // Admissions are cached promptly; ingress history is not workflow storage.
    // Read only cells whose processed counter advanced, without extra ticks.
    phaseStart = performance.now();
    const reads = [], remaining = cells.map(() => []), expectedProcessed = [];
    for (let index = 0; index < cells.length; index++) {
      const count = Number(finalRows[index].admitted + finalRows[index].rejected - initialRows[index].admitted - initialRows[index].rejected);
      expectedProcessed[index] = count;
      if (count === processed[index] && round <= feedRounds) {remaining[index] = unread[index]; continue}
      for (const receipt of unread[index]) reads.push({receipt, index});
    }
    await mapConcurrent(reads, options.readConcurrency ?? 64, async ({receipt, index}) => {
        let reply;
        try {reply = await receipt.read()} catch (error) {
          ingressErrors++;
          receipt.error = String(error);
          if (errors.length < 64) errors.push({sequence: receipt.sequence, cell: index, error: receipt.error});
          return;
        }
        if (!reply) {remaining[index].push(receipt); return}
        readReplies++;
        processed[index]++;
        receipt.reply = reply;
        receipt.admittedRound = round;
        if (reply.tag === 'ok') receipt.id = reply.value;
        else {
          admissionRejected++;
          if (errors.length < 64) errors.push({sequence: receipt.sequence, cell: index, reply});
        }
        delete receipt.read;
    });
    for (let index = 0; index < cells.length; index++) {
      unread[index] = remaining[index];
      assert.equal(processed[index], expectedProcessed[index], 'Every application-handled ingress must have an admission reply');
    }
    host.admissionReadMillis = performance.now() - phaseStart;
    const ingressBacklog = submitted - current.admitted - current.rejected - ingressErrors;
    const backlog = ingressBacklog + current.pending;
    assert.ok(ingressBacklog >= 0, 'Admission counters cannot exceed submitted ingress');
    const point = {round, phase, elapsedMillis: round * options.roundMillis, submitted, offeredThisRound,
      ingressPayloadBytes: payloadThisRound, ...current, ingressBacklog, backlog,
      perCanister: finalRows.map((row, index) => ({canister: index, subnet: cells[index].subnetIndex,
        destinationMessagesOffered: destinationSends[index], ...subtract(counters([row]), counters([initialRows[index]]))})),
      perSubnet: Array.from({length: options.subnets}, (_, subnet) => {
        const indices = cells.map((cell, index) => cell.subnetIndex === subnet ? index : -1).filter(index => index >= 0);
        const rows = indices.map(index => finalRows[index]);
        const before = indices.map(index => initialRows[index]);
        return {subnet, submitted: submissionsBySubnet[subnet], ...subtract(counters(rows), counters(before))};
      })};
    if (round === feedRounds) point.latency = latencyDelta(finalRows, warmupRows);
    series.push(point);
    phaseStart = performance.now();
    if (profiles) {
      const nextProfile = await profile();
      verifyProfileRound(profiles.rounds.at(-1)?.profile ?? profiles.initial, nextProfile);
      profiles.rounds.push({round, profile: nextProfile});
    }
    host.profileMillis = performance.now() - phaseStart;
    for (const key of Object.keys(hostTotals)) hostTotals[key] += host[key];
    point.hostWallMillis = {...host, total: performance.now() - roundWallStart};
    if (round % 10 === 0 || round === feedRounds || performance.now() - lastProgress > 30_000) {
      progress({phase, round, ratePerSubnet, submitted, committed: current.committed, completed: current.completed,
        pending: current.pending, ingressBacklog, transportQueued: current.transportQueued,
        hostWallMillis: point.hostWallMillis, wallSeconds: (performance.now() - wallStart) / 1000});
      lastProgress = performance.now();
    }
    if (round >= feedRounds && unread.every(items => items.length === 0) && isDrained(finalRows)) {finished = true; break}
  }
  const finalTime = await pic.getTime();
  assert.equal(finalTime - startTime, lastRound * options.roundMillis, 'Only explicit rounds may advance measured time');
  const balancesAfter = await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)));
  const final = subtract(counters(finalRows), base);
  const measurementEnd = series[feedRounds - 1];
  assert.ok(measurementEnd, 'The configured offered-load window must finish');
  // Histograms at measurement end must not include later drain completions.
  // Querying after each round is already mandatory for backlog accounting.
  const measurementLatency = measurementEnd.latency ?? null;
  const finalLatency = latencyDelta(finalRows, initialRows);
  const inspectionStart = performance.now();
  const sampleResults = await mapConcurrent(sampled, options.readConcurrency ?? 64, async receipt => {
    const {read, ...saved} = receipt;
    if (receipt.id !== undefined) {
      saved.status = await cells[receipt.cell].actor.workflow_status(receipt.id);
      if (saved.status.tag === 'Missing') saved.statusNote = 'Completed execution may have been pruned by the bounded workflow result window';
    }
    return saved;
  });
  const workflowInspectionMillis = performance.now() - inspectionStart;
  const qualified = assessSustainability({series, baseline: subtract(base, base), final,
    warmupRounds: options.warmupRounds, measureRounds: options.measureRounds, roundMillis: options.roundMillis,
    offeredPerSecond: totalRate, toleranceFraction: options.backlogToleranceFraction, maxP95Millis: options.maxP95Millis,
    latency: measurementLatency, smoke: options.smoke, drained: finished, admissionErrors: ingressErrors + admissionRejected});
  assert.equal(await pic.getTime(), finalTime, 'Read-only inspections must not advance measured time');
  if (finished && !admissionRejected && !ingressErrors && !final.failed) {
    assert.equal(final.committed, submitted, 'Each successful message must commit exactly once at its destination');
    assert.equal(final.channelMessages, kinds.channel);
    assert.equal(final.directMessages, kinds.dm);
    assert.equal(final.directCopies, kinds.dm, 'Each delivered DM must also have exactly one sender history copy');
    assert.equal(final.completed, submitted);
  }
  return {ratePerSubnet, offeredPerSecond: totalRate, startSequence, nextSequence: startSequence + submitted,
    finished, submitted, readReplies, admissionRejected, ingressErrors, activeUsers: activeUsers.size,
    kinds, routing, channelSends, destinationSends, submissionsBySubnet,
    ingressPayloadBytes, applicationPayloadBytes, warmupRounds: options.warmupRounds, measureRounds: options.measureRounds,
    feedRounds, rounds: lastRound, simulatedMillis: lastRound * options.roundMillis,
    drainRounds: lastRound - feedRounds, drainMillis: (lastRound - feedRounds) * options.roundMillis,
    wallMillis: performance.now() - wallStart,
    hostWallMillis: {...hostTotals, workflowInspectionMillis,
      scope: 'Host elapsed time only; never used as the denominator for simulated throughput'},
    cyclesCharged: balancesBefore.reduce((sum, value, index) => sum + BigInt(value) - BigInt(balancesAfter[index]), 0n),
    final, initialRows, finalRows, series, profiles, sampleResults, errors,
    latency: {measured: measurementLatency, allIncludingDrain: finalLatency}, sustainability: qualified,
    crossSubnetTransport: {logicalRequests: routing.crossSubnet,
      physicalXnetCalls: null, physicalXnetBytes: null, queuedXnetStreamBytes: null,
      reason: 'The pinned Reactor aggregate metrics and scheduler profiling endpoint do not expose a per-subnet-pair physical XNet byte counter'},
    history: {initiallyEmpty: startSequence === 0, evictionsDuringLoad: final.evicted,
      scope: 'Population inserts users, channels and memberships only; full retained windows are not assumed'},
  };
}
