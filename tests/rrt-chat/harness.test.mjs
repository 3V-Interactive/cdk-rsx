import assert from 'node:assert/strict';
import {test} from 'node:test';
import {parseOptions} from './config.mjs';
import {populate} from './support.mjs';
import {mapConcurrent} from './io.mjs';

test('correctness defaults exercise local, same-subnet and cross-subnet routes', () => {
  const options = parseOptions([]);
  assert.equal(options.subnets, 2);
  assert.equal(options.canistersPerSubnet, 2);
  assert.deepEqual(options.populations, [64]);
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
