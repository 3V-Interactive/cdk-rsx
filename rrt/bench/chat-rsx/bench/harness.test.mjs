import assert from 'node:assert/strict';
import {test} from 'node:test';
import {assessSustainability, latencyDelta, linearSlope, verifyProfileRound} from './metrics.mjs';
import {parseOptions} from './config.mjs';
import {populate} from './support.mjs';
import {mapConcurrent} from './io.mjs';

test('profiling must advance every subnet by exactly one round', () => {
  const snapshot = round => ({schema_version: 1, source_commit: 'pinned', subnets: [
    {subnet_id: 'a', config: {cores: 4}, last_round: {round}},
    {subnet_id: 'b', config: {cores: 4}, last_round: {round: round + 5}},
  ]});
  verifyProfileRound(snapshot(10), snapshot(11));
  assert.throws(() => verifyProfileRound(snapshot(10), snapshot(12)), /exactly one replica round/);
});

function candidate({growth = 0, rejected = 0} = {}) {
  const warmupRounds = 5, measureRounds = 30, roundMillis = 1000, offeredPerSecond = 100;
  const series = Array.from({length: warmupRounds + measureRounds}, (_, index) => {
    const round = index + 1;
    const backlog = 10 + round * growth;
    return {phase: round <= warmupRounds ? 'warmup' : 'measure', round, elapsedMillis: round * 1000,
      submitted: round * 100, committed: round * 100 - backlog, completed: round * 100 - backlog,
      backlog, failed: 0, rejected};
  });
  return {series, baseline: {committed: 0, completed: 0, rejected: 0, failed: 0}, final: {failed: 0, rejected},
    warmupRounds, measureRounds, roundMillis, offeredPerSecond, latency: {count: 3000, p95UpperBoundMillis: 1200},
    drained: true};
}

test('sustained qualification accepts a stable backlog and rejects growing backlog despite eventual drain', () => {
  assert.equal(assessSustainability(candidate()).qualified, true);
  const overloaded = assessSustainability(candidate({growth: 10}));
  assert.equal(overloaded.qualified, false);
  assert.equal(overloaded.backlogSlopePerSecond, 10);
  assert.ok(overloaded.reasons.some(reason => reason.includes('Backlog grows')));
});

test('warmup-only rejection disqualifies a rate, and short smoke never establishes saturation', () => {
  assert.equal(assessSustainability(candidate({rejected: 1})).qualified, false);
  assert.equal(assessSustainability({...candidate(), smoke: true}).qualified, false);
});

test('latency histogram deltas exclude warmup and return conservative bucket bounds', () => {
  const row = (count, sumNanos, buckets) => [{latency: {count, sumNanos, buckets}}];
  const previous = row(2n, 1_000_000_000n, [0n, 2n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n]);
  const current = row(22n, 21_000_000_000n, [0n, 2n, 19n, 1n, 0n, 0n, 0n, 0n, 0n, 0n]);
  const result = latencyDelta(current, previous);
  assert.equal(result.count, 20);
  assert.equal(result.meanMillis, 1000);
  assert.equal(result.p95UpperBoundMillis, 1200);
  assert.equal(result.p99UpperBoundMillis, 2400);
  assert.equal(linearSlope([{elapsedMillis: 0, backlog: 5}, {elapsedMillis: 500, backlog: 10}]), 10);
});

test('defaults are an explicit 8 by 8 topology with all requested populations', () => {
  const options = parseOptions([]);
  assert.equal(options.subnets, 8);
  assert.equal(options.canistersPerSubnet, 8);
  assert.deepEqual(options.populations, [100_000, 500_000, 1_000_000, 2_000_000]);
  assert.equal(options.roundMillis, 333);
  assert.throws(() => parseOptions(['--population-batch=99999']));
});

test('population executes bounded groups across subnets instead of auto-ticking every admin call', async () => {
  const queued = [];
  let ticks = 0;
  const pic = {tick: async count => {
    assert.equal(count, 1); ticks++;
    for (const item of queued.splice(0)) {item.row[item.kind] += BigInt(item.length); item.reply = {tag: 'ok', value: BigInt(item.length)}}
  }};
  const cells = Array.from({length: 64}, (_, index) => {
    const row = {users: 0n, channels: 0n, memberships: 0n, admitted: 0n, channelMessages: 0n, directMessages: 0n};
    return {pic, subnetIndex: Math.floor(index / 8), actor: {stats: async () => row},
      prepareUpdate(method, [records]) {
        const item = {kind: method.replace('admin_populate_', ''), row, length: records.length};
        return {payloadBytes: 100, submit: async () => {queued.push(item); return {read: async () => item.reply ?? null}}};
      }};
  });
  const workload = {userCount: 64, channelCount: 64, *populationBatches({kind}) {
    for (let shard = 0; shard < 64; shard++) yield {kind, shard, records: [{}]};
  }};
  const result = await populate(cells, workload, {subnets: 8, populationBatch: 2000});
  assert.deepEqual(result.counts, {users: 64, channels: 64, memberships: 64});
  assert.equal(result.groups, 3);
  assert.equal(ticks, 3);
  assert.equal(result.populationTicks, 3);
});

test('bounded host I/O preserves result order and settles active requests before returning a failure', async () => {
  let active = 0, peak = 0;
  const values = await mapConcurrent([0, 1, 2, 3, 4, 5], 3, async value => {
    active++; peak = Math.max(peak, active);
    await new Promise(resolve => setTimeout(resolve, 6 - value));
    active--; return value * 2;
  });
  assert.deepEqual(values, [0, 2, 4, 6, 8, 10]);
  assert.equal(peak, 3);
  await assert.rejects(mapConcurrent([0, 1, 2, 3], 3, async value => {
    active++;
    await new Promise(resolve => setTimeout(resolve, value + 1));
    active--;
    if (value === 0) throw new Error('expected');
  }), /expected/);
  assert.equal(active, 0);
});
