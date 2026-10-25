import assert from 'node:assert/strict';
import test from 'node:test';
import { decode, decodeWithId, encodeWithId } from 'dcid';
import { createWorkload, POPULATION_SIZES } from './workload.mjs';

const canisterIds = Array.from({ length: 64 }, (_, i) => decode(0x30_0000n + BigInt(i)));
const workload = options => createWorkload({ canisterIds, userCount: 4_096, ...options });

test('DCIDs use the library format and route to real canister principals with disjoint object kinds', () => {
  assert.equal(encodeWithId('un4fu-tqaaa-aaaab-qadjq-cai', 42n), 0x1_5180_069an);
  const data = workload();
  const ids = new Set();
  for (let index = 0; index < 2_000; index++) {
    for (const value of [data.user(index), data.channel(index)]) {
      const [principal, object] = decodeWithId(value.id);
      assert.equal(principal.toText(), canisterIds[index % 64].toText());
      const isUser = 'principal' in value;
      assert.equal(object, BigInt(Math.floor(index / 64)) * 2n + (isUser ? 0n : 1n));
      assert.equal(data.route(value.id).index, index);
      assert.equal(data.route(value.id).kind, isUser ? 'user' : 'channel');
      assert.ok(!ids.has(value.id));
      ids.add(value.id);
    }
  }
});

test('population sizes retain stable IDs, principals, and memberships with uniform degrees and skewed popularity', () => {
  const small = workload({ userCount: 100_000, seed: 'comparison' });
  const large = workload({ userCount: 2_000_000, seed: 'comparison' });
  const principals = new Set();
  for (let index = 0; index < 2_000; index++) {
    const a = small.user(index), b = large.user(index);
    assert.equal(a.id, b.id);
    assert.equal(a.principal.toText(), b.principal.toText());
    assert.ok(!principals.has(a.principal.toText()));
    principals.add(a.principal.toText());
    const joined = small.memberships(index);
    assert.deepEqual(joined, large.memberships(index));
    assert.ok(joined.length >= 1 && joined.length <= 5);
    assert.equal(new Set(joined).size, joined.length);
    assert.ok(joined.every(channel => channel >= 0 && channel < 2_000));
  }
  const summary = small.summarizePopulation();
  for (const degree of summary.usersByDegree.slice(1)) assert.ok(degree > 19_000 && degree < 21_000);
  assert.equal(summary.usersByShard.reduce((sum, count) => sum + count, 0), 100_000);
  assert.equal(summary.membershipsByShard.reduce((sum, count) => sum + count, 0), summary.membershipCount);
  const sorted = [...summary.channels].sort((a, b) => b.members - a.members);
  assert.ok(sorted[0].members > 10_000, 'The hot channel must have many more members than the average');
  assert.ok(sorted.at(-1).members < 50, 'The long tail should contain small channels');
  assert.ok(sorted.slice(0, 20).reduce((sum, row) => sum + row.members, 0) > summary.membershipCount / 3);
  assert.equal(new Set(summary.channels.filter(row => row.rank < 64).map(row => row.index % 64)).size, 64);
});

test('message mix, memberships, auth principals, nonces, and sender distribution remain valid across batches', () => {
  const data = workload({ payloadBytes: 173 });
  const byShard = Array(64).fill(0);
  const dmByShard = Array(64).fill(0);
  let dm = 0, channels = 0;
  for (let block = 0; block < 640; block++) {
    let blockDm = 0;
    for (let offset = 0; offset < 20; offset++) {
      const sequence = block * 20 + offset;
      const item = data.message(sequence);
      const sender = data.user(item.senderIndex);
      assert.equal(item.senderId, sender.id);
      assert.equal(item.senderPrincipal.toText(), sender.principal.toText());
      assert.equal(data.route(item.targetId).shard, item.targetShard);
      assert.equal(item.nonce, BigInt(sequence) + 1n);
      assert.equal(item.body.length, 173);
      byShard[item.senderShard]++;
      if (item.kind === 'dm') {
        dm++; blockDm++; dmByShard[item.senderShard]++;
        assert.notEqual(item.senderId, item.targetId);
        assert.equal(item.targetId, data.userId(item.targetIndex));
      } else {
        channels++;
        assert.ok(data.memberships(item.senderIndex).includes(item.targetIndex));
        assert.equal(item.targetId, data.channel(item.targetIndex).id);
      }
    }
    assert.equal(blockDm, 1);
  }
  assert.equal(dm, 640);
  assert.equal(channels, 12_160);
  assert.deepEqual(byShard, Array(64).fill(200));
  assert.ok(dmByShard.every(count => count > 0), 'The DM mix must not alias onto only one residue class of shards');
  const batched = [...data.messageBatches({ start: 33, count: 79, batchSize: 11 })].flat();
  assert.equal(batched.length, 79);
  for (let i = 0; i < batched.length; i++) assert.deepEqual(batched[i], data.message(33 + i));
});

test('population batches carry exact actor records, use destination owners, and cover each entry once', () => {
  const data = workload({ userCount: 2_048, channelCount: 133 });
  const seen = { users: new Set(), channels: new Set(), memberships: new Set() };
  let membershipCount = 0;
  for (const batch of data.populationBatches({ batchSize: 37 })) {
    assert.ok(batch.records.length > 0 && batch.records.length <= 37);
    for (const row of batch.records) {
      const key = batch.kind === 'memberships' ? `${row.user}/${row.channel}` : row.id;
      assert.ok(!seen[batch.kind].has(key));
      seen[batch.kind].add(key);
      assert.equal(data.route(batch.kind === 'memberships' ? row.channel : row.id).shard, batch.shard);
      if (batch.kind === 'users') {
        assert.deepEqual(Object.keys(row).sort(), ['id', 'principal']);
        assert.equal(row.principal.toText(), data.userPrincipal(data.route(row.id).index).toText());
      } else if (batch.kind === 'channels') {
        assert.deepEqual(Object.keys(row), ['id']);
      } else {
        assert.deepEqual(Object.keys(row).sort(), ['channel', 'principal', 'user']);
        const userIndex = data.route(row.user).index;
        assert.ok(data.memberships(userIndex).includes(data.route(row.channel).index));
        assert.equal(row.principal.toText(), data.userPrincipal(userIndex).toText());
        membershipCount++;
      }
    }
  }
  assert.equal(seen.users.size, 2_048);
  assert.equal(seen.channels.size, 133);
  assert.equal(membershipCount, data.summarizePopulation().membershipCount);
  const partial = [...data.populationBatches({ kind: 'users', startUser: 1_970, countUsers: 30, batchSize: 3 })];
  assert.equal(partial.reduce((count, batch) => count + batch.records.length, 0), 30);
});

test('large population construction and iteration stay lazy; configuration errors fail explicitly', () => {
  assert.deepEqual(POPULATION_SIZES, [100_000, 500_000, 1_000_000, 2_000_000]);
  const large = workload({ userCount: 2_000_000 });
  assert.equal(large.route(large.userId(1_999_999)).index, 1_999_999);
  const iterator = large.populationBatches({ kind: 'memberships', batchSize: 4 });
  for (let i = 0; i < 10; i++) assert.equal(iterator.next().value.records.length, 4);
  iterator.return();
  assert.throws(() => workload({ userCount: 1 }), /userCount/);
  assert.throws(() => workload({ canisterIds: [canisterIds[0], canisterIds[0]] }), /distinct/);
  assert.throws(() => workload({ canisterIds: ['aaaaa-aa'] }), /numbered canister/);
  assert.throws(() => large.userId(2_000_000), /outside/);
  assert.throws(() => large.message(-1), /sequence/);
  assert.throws(() => [...large.populationBatches({ batchSize: 0 })], /batchSize/);
  assert.throws(() => [...large.populationBatches({ kind: 'bogus' })], /Unknown population/);
  assert.throws(() => [...large.messageBatches({ start: Number.MAX_SAFE_INTEGER, count: 2 })], /range end/);
});
