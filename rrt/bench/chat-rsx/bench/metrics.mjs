import assert from 'node:assert/strict';

export const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
export const sum = (rows, name) => rows.reduce((n, row) => n + Number(row[name] ?? 0), 0);
export const nestedSum = (rows, group, name) => rows.reduce((n, row) => n + Number(row[group]?.[name] ?? 0), 0);
export const committed = rows => sum(rows, 'channelMessages') + sum(rows, 'directMessages');
export function isDrained(rows) {
  return rows.every(row => Number(row.pending) === 0 &&
    ['outgoing', 'incoming', 'completions', 'activeCalls'].every(key => Number(row.transport[key]) === 0) &&
    (!row.scheduler || (Number(row.scheduler.ready ?? 0) === 0 && Number(row.scheduler.immediateArmed ?? 0) === 0)));
}
export function counters(rows) {
  return {
    admitted: sum(rows, 'admitted'), rejected: sum(rows, 'rejected'), completed: sum(rows, 'completed'),
    failed: sum(rows, 'failed'), committed: committed(rows), channelMessages: sum(rows, 'channelMessages'),
    directMessages: sum(rows, 'directMessages'), directCopies: sum(rows, 'directCopies'), evicted: sum(rows, 'evicted'),
    pending: sum(rows, 'pending'), transportQueued: nestedSum(rows, 'transport', 'incoming') + nestedSum(rows, 'transport', 'outgoing'),
    activeCalls: nestedSum(rows, 'transport', 'activeCalls'), sentBatches: nestedSum(rows, 'metrics', 'sentBatches'),
    callFailures: nestedSum(rows, 'metrics', 'callFailures'),
    instructions: optionalRuntimeSum(rows, 'lifetimeInstructions'), heapBytes: optionalRuntimeSum(rows, 'heapBytes'),
  };
}
// Missing runtime metrics stay unavailable through differences and JSON reports.
// They must not become zero or be inferred from cycle debits.
function optionalRuntimeSum(rows, name) {
  return rows.every(row => row.rts?.[name] !== undefined && row.rts[name] !== null)
    ? nestedSum(rows, 'rts', name) : null;
}
export function subtract(current, previous) {
  return Object.fromEntries(Object.keys(current).map(key => [key, current[key] === null || previous[key] === null ? null : current[key] - (previous[key] ?? 0)]));
}
export function linearSlope(points, value = row => row.backlog) {
  if (points.length < 2) return 0;
  const xs = points.map(row => row.elapsedMillis / 1000), ys = points.map(value);
  const xmean = xs.reduce((a, b) => a + b, 0) / xs.length;
  const ymean = ys.reduce((a, b) => a + b, 0) / ys.length;
  let covariance = 0, variance = 0;
  for (let i = 0; i < xs.length; i++) {covariance += (xs[i] - xmean) * (ys[i] - ymean); variance += (xs[i] - xmean) ** 2}
  return variance ? covariance / variance : 0;
}
export function verifyProfileRound(previous, current) {
  assert.ok(current && previous, 'Profiling availability must remain stable through a run');
  assert.equal(current.schema_version, previous.schema_version);
  assert.equal(current.source_commit, previous.source_commit);
  const prior = new Map(previous.subnets.map(subnet => [subnet.subnet_id, subnet]));
  assert.equal(current.subnets.length, prior.size);
  for (const subnet of current.subnets) {
    const before = prior.get(subnet.subnet_id);
    assert.ok(before, 'Every profiled subnet must exist at the start of the run');
    assert.deepEqual(subnet.config, before.config, 'Replica scheduler limits must remain unchanged');
    assert.equal(subnet.last_round.round, before.last_round.round + 1, 'One measured tick must advance exactly one replica round on every subnet');
  }
}
const latencyBoundsMillis = [0, 600, 1200, 2400, 4800, 9600, 19200, 38400, 76800, null];
export function latencyDelta(currentRows, previousRows) {
  const current = currentRows.map(r => r.latency), previous = previousRows.map(r => r.latency);
  if (current.some(r => !r) || previous.some(r => !r)) return null;
  const total = (rows, key) => rows.reduce((n, row) => n + Number(row[key]), 0);
  const count = total(current, 'count') - total(previous, 'count');
  const sumNanos = total(current, 'sumNanos') - total(previous, 'sumNanos');
  const buckets = latencyBoundsMillis.map((_, index) => current.reduce((n, row) => n + Number(row.buckets[index]), 0) -
    previous.reduce((n, row) => n + Number(row.buckets[index]), 0));
  assert.equal(buckets.reduce((a, b) => a + b, 0), count, 'Latency histogram counts must match commits');
  const percentile = fraction => {
    if (!count) return null;
    const at = Math.ceil(count * fraction);
    let accumulated = 0;
    for (let i = 0; i < buckets.length; i++) {accumulated += buckets[i]; if (accumulated >= at) return latencyBoundsMillis[i]}
    return null;
  };
  return {scope: 'workflow admission to unique destination commit; excludes ingress queue waiting', count,
    meanMillis: count ? sumNanos / count / 1e6 : null,
    p50UpperBoundMillis: percentile(0.5), p95UpperBoundMillis: percentile(0.95), p99UpperBoundMillis: percentile(0.99),
    inclusiveUpperBoundsMillis: latencyBoundsMillis, buckets,
    overflow: buckets.at(-1), percentileNullMeaning: 'No samples, or percentile exceeds the largest finite histogram bound'};
}

export function assessSustainability({series, baseline, final, warmupRounds, measureRounds, roundMillis,
  offeredPerSecond, toleranceFraction = 0.01, maxP95Millis = 15_000, latency, smoke = false, drained, admissionErrors = 0}) {
  const measured = series.filter(row => row.phase === 'measure');
  assert.equal(measured.length, measureRounds);
  const durationSeconds = measureRounds * roundMillis / 1000;
  const before = warmupRounds ? series[warmupRounds - 1] : {...baseline, submitted: 0, backlog: 0};
  const after = measured.at(-1);
  const offered = after.submitted - before.submitted;
  const changes = subtract(after, before);
  const backlogGrowth = after.backlog - before.backlog;
  const latterHalf = measured.slice(Math.floor(measured.length / 2));
  const backlogSlopePerSecond = linearSlope(latterHalf);
  const tolerance = Math.max(1, offered * toleranceFraction);
  const commitRate = changes.committed / durationSeconds;
  const completeRate = changes.completed / durationSeconds;
  const reasons = [];
  if (smoke || measureRounds < 20 || warmupRounds < 5) reasons.push('Window too short to establish sustained throughput');
  if (!drained) reasons.push('Workload did not drain within the configured limit');
  if (admissionErrors || changes.rejected || changes.failed || final.rejected || final.failed) reasons.push('Ingress rejection or workflow failure');
  if (commitRate < offeredPerSecond * (1 - toleranceFraction)) reasons.push('Commit rate below offered rate');
  if (completeRate < offeredPerSecond * (1 - toleranceFraction)) reasons.push('Workflow completion rate below offered rate');
  if (backlogGrowth > tolerance) reasons.push('Backlog grows across the measured window');
  if (backlogSlopePerSecond > offeredPerSecond * toleranceFraction) reasons.push('Backlog grows in the latter half of the measured window');
  if (!latency?.count || latency.p95UpperBoundMillis === null || latency.p95UpperBoundMillis > maxP95Millis) reasons.push('Commit latency exceeds the configured p95 bound or is unavailable');
  return {qualified: reasons.length === 0, reasons, durationSeconds, offeredMessages: offered,
    offeredPerSecond, committedMessages: changes.committed, committedPerSecond: commitRate,
    completedWorkflows: changes.completed, completedWorkflowsPerSecond: completeRate,
    backlogAtStart: before.backlog, backlogAtEnd: after.backlog, backlogGrowth, backlogSlopePerSecond,
    allowedBacklogGrowth: tolerance, toleranceFraction, maxP95Millis,
    criterion: 'Finite-window sustained candidate: measured commits/completions follow offered load, bounded backlog growth and slope, no failures, latency bound, and complete drain'};
}
