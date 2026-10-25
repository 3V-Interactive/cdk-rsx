import { Principal, decode, decodeWithId, encode, encodeWithId } from 'dcid';

export const POPULATION_SIZES = Object.freeze([100_000, 500_000, 1_000_000, 2_000_000]);
export const DEFAULT_SEED = 42;
export const DEFAULT_CHANNELS = 2_000;
const TWO32 = 0x1_0000_0000;

function integer(value, name, minimum = 0) {
  if (!Number.isSafeInteger(value) || value < minimum) {
    throw new RangeError(`${name} must be a safe integer >= ${minimum}`);
  }
  return value;
}

function mix32(value) {
  let x = value >>> 0;
  x = Math.imul(x ^ (x >>> 16), 0x21f0aaad);
  x = Math.imul(x ^ (x >>> 15), 0x735a2d97);
  return (x ^ (x >>> 15)) >>> 0;
}

function seedNumber(value) {
  if (typeof value === 'string') {
    let hash = 0x811c9dc5;
    for (const byte of new TextEncoder().encode(value)) hash = Math.imul(hash ^ byte, 0x01000193);
    return hash >>> 0;
  }
  integer(value, 'seed');
  if (value >= TWO32) throw new RangeError('seed must fit in 32 bits, or be a string');
  return value;
}

// Both halves participate: callers do not accidentally repeat after 2^32 sends.
function counterRandom(counter, salt) {
  return mix32((counter >>> 0) ^ Math.imul(Math.floor(counter / TWO32), 0x9e3779b9) ^ salt);
}

function randomStream(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x9e3779b9) >>> 0;
    return mix32(state) / TWO32;
  };
}

function shuffled(values, seed) {
  const random = randomStream(seed);
  for (let i = values.length - 1; i > 0; i--) {
    const other = Math.floor(random() * (i + 1));
    [values[i], values[other]] = [values[other], values[i]];
  }
  return values;
}

function aliasSampler(count, exponent) {
  const weights = Float64Array.from({ length: count }, (_, rank) => 1 / ((rank + 1) ** exponent));
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  const probabilities = Float64Array.from(weights, weight => weight * count / total);
  const alias = new Uint32Array(count);
  const small = [], large = [];
  for (let i = 0; i < count; i++) (probabilities[i] < 1 ? small : large).push(i);
  while (small.length && large.length) {
    const low = small.pop(), high = large.pop();
    alias[low] = high;
    probabilities[high] += probabilities[low] - 1;
    (probabilities[high] < 1 ? small : large).push(high);
  }
  for (const index of [...small, ...large]) probabilities[index] = 1;
  return random => {
    const column = Math.floor(random() * count);
    return random() < probabilities[column] ? column : alias[column];
  };
}

/**
 * Reproducible, bounded-memory benchmark data.
 *
 * Deployment order is subnet-major: shard = subnet * canistersPerSubnet + slot.
 * A global user/channel ordinal owns shard ordinal % shardCount. DCID's actual
 * encodeWithId API encodes the real owner principal and a local object number:
 * users use even numbers; channels use odd numbers. No custom DCID codec exists
 * here. Keep the deployment manifest with results: DCIDs identify canisters,
 * while IC routing/topology determines their subnets.
 *
 * User degree is uniform in 1..5 (capped only for tiny test channel counts).
 * Distinct memberships sample Zipf(rank, exponent=1.05) without replacement.
 * Popularity ranks rotate through a seeded shard permutation, so each complete
 * block of shardCount ranks contains one channel per shard. Channels within
 * each shard are independently permuted. Channel sends choose uniformly from
 * the sender's memberships, so the observed message distribution is measured,
 * not assumed to equal the original Zipf weights exactly.
 *
 * Senders rotate through nonempty user shards and sample a registered user on
 * that shard. Each 20-message block contains exactly one DM; its seeded slot
 * changes per block, avoiding correlations between the 20-message mix and 64
 * shards. DM recipients sample all other registered users uniformly.
 *
 * Construction stores only O(channelCount + shardCount) data. Population
 * batching stores at most shardCount * batchSize membership records, never a
 * list of all users or all memberships. Principal.selfAuthenticating produces
 * deterministic simulated users for PocketIC's explicit sender API; these
 * values are not a collection of signing identities for a live replica.
 */
export function createWorkload({
  canisterIds,
  userCount,
  channelCount = DEFAULT_CHANNELS,
  seed = DEFAULT_SEED,
  zipfExponent = 1.05,
  payloadBytes = 128,
  canistersPerSubnet = 8,
} = {}) {
  if (!Array.isArray(canisterIds) || canisterIds.length === 0) {
    throw new TypeError('canisterIds must contain the deployed canister principals');
  }
  integer(userCount, 'userCount', 2);
  integer(channelCount, 'channelCount', 1);
  integer(payloadBytes, 'payloadBytes');
  integer(canistersPerSubnet, 'canistersPerSubnet', 1);
  if (!Number.isFinite(zipfExponent) || zipfExponent < 0) {
    throw new RangeError('zipfExponent must be a finite nonnegative number');
  }
  const normalizedSeed = seedNumber(seed);
  const canisters = canisterIds.map(principal => decode(encode(principal)));
  const shardCount = canisters.length;
  const shardByPrincipal = new Map(canisters.map((principal, shard) => [principal.toText(), shard]));
  if (shardByPrincipal.size !== shardCount) throw new Error('canisterIds must be distinct');
  const activeShardCount = Math.min(userCount, shardCount);
  const degreeLimit = Math.min(channelCount, 5);
  const sampler = aliasSampler(channelCount, zipfExponent);

  const shardOrder = shuffled(Array.from({ length: shardCount }, (_, i) => i), normalizedSeed ^ 0x17581521);
  const channelsByShard = Array.from({ length: shardCount }, (_, shard) => {
    const indices = [];
    for (let index = shard; index < channelCount; index += shardCount) indices.push(index);
    return shuffled(indices, normalizedSeed ^ mix32(shard ^ 0x9c1f351f));
  });
  const rankToChannel = [];
  for (let local = 0; rankToChannel.length < channelCount; local++) {
    for (const shard of shardOrder) {
      if (local < channelsByShard[shard].length) rankToChannel.push(channelsByShard[shard][local]);
    }
  }
  const channelToRank = new Uint32Array(channelCount);
  rankToChannel.forEach((channel, rank) => { channelToRank[channel] = rank; });
  const channelIds = Array.from({ length: channelCount }, (_, index) =>
    encodeWithId(canisters[index % shardCount], BigInt(Math.floor(index / shardCount)) * 2n + 1n));

  const principalDomain = new TextEncoder().encode('fkinchat/benchmark/user/v1\0');
  const principalTemplate = new Uint8Array(principalDomain.length + 12);
  principalTemplate.set(principalDomain);
  new DataView(principalTemplate.buffer).setUint32(principalDomain.length, normalizedSeed, false);
  // Deliberately identical payload size/content for all sends. Nonce identifies
  // the operation; allocation/coding of payloads is outside replica simulation.
  const body = new Uint8Array(payloadBytes).fill(0x78);

  function validUser(index) {
    integer(index, 'user index');
    if (index >= userCount) throw new RangeError('user index is outside the registered population');
    return index;
  }

  function validChannel(index) {
    integer(index, 'channel index');
    if (index >= channelCount) throw new RangeError('channel index is outside the configured channels');
    return index;
  }

  function userId(index) {
    validUser(index);
    return encodeWithId(canisters[index % shardCount], BigInt(Math.floor(index / shardCount)) * 2n);
  }

  function userPrincipal(index) {
    validUser(index);
    const bytes = principalTemplate.slice();
    new DataView(bytes.buffer).setBigUint64(principalDomain.length + 4, BigInt(index), false);
    return Principal.selfAuthenticating(bytes);
  }

  function user(index) {
    return { index: validUser(index), shard: index % shardCount, id: userId(index), principal: userPrincipal(index) };
  }

  function channel(index) {
    validChannel(index);
    return { index, shard: index % shardCount, id: channelIds[index], rank: channelToRank[index] };
  }

  function memberships(index) {
    validUser(index);
    const random = randomStream(counterRandom(index, normalizedSeed ^ 0x1b0cb175));
    const count = 1 + Math.floor(random() * degreeLimit);
    const selected = [];
    while (selected.length < count) {
      const candidate = rankToChannel[sampler(random)];
      if (!selected.includes(candidate)) selected.push(candidate);
    }
    return selected;
  }

  function route(id) {
    const [canister, objectId] = decodeWithId(id);
    const shard = shardByPrincipal.get(canister.toText());
    if (shard === undefined) throw new RangeError('DCID owner is not in this deployment');
    const localOrdinal = objectId / 2n;
    const ordinal = localOrdinal * BigInt(shardCount) + BigInt(shard);
    if (ordinal > BigInt(Number.MAX_SAFE_INTEGER)) throw new RangeError('DCID ordinal exceeds safe benchmark indices');
    return {
      canister, shard, subnet: Math.floor(shard / canistersPerSubnet),
      objectId, localOrdinal, index: Number(ordinal), kind: objectId % 2n === 0n ? 'user' : 'channel',
    };
  }

  function message(sequence) {
    integer(sequence, 'message sequence');
    const senderShard = sequence % activeShardCount;
    const usersOnShard = Math.floor((userCount - 1 - senderShard) / shardCount) + 1;
    const local = Math.floor(counterRandom(Math.floor(sequence / activeShardCount),
      normalizedSeed ^ mix32(senderShard ^ 0xaa374655)) / TWO32 * usersOnShard);
    const senderIndex = local * shardCount + senderShard;
    const dmSlot = counterRandom(Math.floor(sequence / 20), normalizedSeed ^ 0x3380ceab) % 20;
    const kind = sequence % 20 === dmSlot ? 'dm' : 'channel';
    let targetIndex, targetId;
    if (kind === 'dm') {
      targetIndex = Math.floor(counterRandom(sequence, normalizedSeed ^ 0x38d74559) / TWO32 * (userCount - 1));
      if (targetIndex >= senderIndex) targetIndex++;
      targetId = userId(targetIndex);
    } else {
      const joined = memberships(senderIndex);
      targetIndex = joined[Math.floor(counterRandom(sequence, normalizedSeed ^ 0x6bca6f07) / TWO32 * joined.length)];
      targetId = channelIds[targetIndex];
    }
    return {
      sequence, kind, senderIndex, senderId: userId(senderIndex),
      senderPrincipal: userPrincipal(senderIndex), senderShard,
      targetIndex, targetId, targetShard: targetIndex % shardCount,
      nonce: BigInt(sequence) + 1n, body,
    };
  }

  function range(start, count, maximum, label) {
    integer(start, `${label} start`);
    integer(count, `${label} count`);
    if (start + count > maximum) throw new RangeError(`${label} range exceeds the configured population`);
    return start + count;
  }

  function* populationBatches({
    kind = 'all', batchSize = 512,
    startUser = 0, countUsers = userCount - startUser,
    startChannel = 0, countChannels = channelCount - startChannel,
  } = {}) {
    integer(batchSize, 'batchSize', 1);
    const endUser = range(startUser, countUsers, userCount, 'user');
    const endChannel = range(startChannel, countChannels, channelCount, 'channel');
    if (!['all', 'users', 'channels', 'memberships'].includes(kind)) throw new RangeError(`Unknown population kind: ${kind}`);
    const selected = kind === 'all' ? ['users', 'channels', 'memberships'] : [kind];
    for (const stage of selected) {
      const pending = Array.from({ length: shardCount }, () => []);
      if (stage === 'memberships') {
        for (let index = startUser; index < endUser; index++) {
          const id = userId(index);
          const principal = userPrincipal(index);
          for (const channelIndex of memberships(index)) {
            const shard = channelIndex % shardCount;
            pending[shard].push({ user: id, channel: channelIds[channelIndex], principal });
            if (pending[shard].length === batchSize) {
              const records = pending[shard]; pending[shard] = [];
              yield { kind: stage, shard, records };
            }
          }
        }
      } else {
        const start = stage === 'users' ? startUser : startChannel;
        const end = stage === 'users' ? endUser : endChannel;
        for (let index = start; index < end; index++) {
          const shard = index % shardCount;
          const record = stage === 'users'
            ? { id: userId(index), principal: userPrincipal(index) }
            : { id: channelIds[index] };
          pending[shard].push(record);
          if (pending[shard].length === batchSize) {
            const records = pending[shard]; pending[shard] = [];
            yield { kind: stage, shard, records };
          }
        }
      }
      for (let shard = 0; shard < shardCount; shard++) {
        if (pending[shard].length) yield { kind: stage, shard, records: pending[shard] };
      }
    }
  }

  function* messageBatches({ start = 0, count, batchSize = 512 } = {}) {
    integer(start, 'message start');
    integer(count, 'message count');
    integer(batchSize, 'batchSize', 1);
    integer(start + count, 'message range end');
    for (let offset = start; offset < start + count; offset += batchSize) {
      const end = Math.min(offset + batchSize, start + count);
      yield Array.from({ length: end - offset }, (_, index) => message(offset + index));
    }
  }

  function summarizePopulation({ startUser = 0, countUsers = userCount - startUser } = {}) {
    const end = range(startUser, countUsers, userCount, 'user');
    const membershipsByChannel = new Float64Array(channelCount);
    const usersByDegree = Array(6).fill(0);
    const usersByShard = Array(shardCount).fill(0);
    const membershipsByShard = Array(shardCount).fill(0);
    let membershipCount = 0;
    for (let index = startUser; index < end; index++) {
      const joined = memberships(index);
      usersByDegree[joined.length]++;
      usersByShard[index % shardCount]++;
      membershipCount += joined.length;
      for (const channelIndex of joined) {
        membershipsByChannel[channelIndex]++;
        membershipsByShard[channelIndex % shardCount]++;
      }
    }
    return {
      userCount: countUsers, channelCount, membershipCount, usersByDegree, usersByShard, membershipsByShard,
      channels: Array.from(membershipsByChannel, (members, index) => ({ index, rank: channelToRank[index], members })),
    };
  }

  return Object.freeze({
    userCount, channelCount, shardCount, seed: normalizedSeed,
    canisterIds: Object.freeze(canisters),
    description: Object.freeze({
      seed: normalizedSeed, channelCount, userCount, shardCount, canistersPerSubnet,
      zipfExponent, membershipDegree: 'uniform 1..5; unique Zipf-weighted channels',
      popularityPlacement: 'one channel per shard in each complete shard-count rank block',
      senderSelection: 'round-robin shards; seeded uniform registered user within each shard',
      dmFraction: 0.05, channelFraction: 0.95, mixBlockSize: 20, payloadBytes,
      userObjectId: '2 * localOrdinal', channelObjectId: '2 * localOrdinal + 1',
    }),
    user, userId, userPrincipal, channel, memberships, route, message,
    populationBatches, messageBatches, summarizePopulation,
  });
}
