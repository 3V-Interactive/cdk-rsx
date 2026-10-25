import assert from 'node:assert/strict';
import {mkdir, writeFile} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {encodeWithId} from 'dcid';
import {createWireActor} from '../../../../cdk-rsx/ver1/tools/wire-client.mjs';
import {assertReactorUnauthorized, expectVariant} from '../../wire-support.mjs';
import {parseOptions} from './config.mjs';
import {createSession} from '../../../../tests/pocketic/session.mjs';
import {installGroup, populate, states, canisterLogs} from './support.mjs';
import {createWorkload} from './workload.mjs';
import {counters, subtract, isDrained, json} from './metrics.mjs';
import {verifyBuild} from '../../../../tests/pocketic/verify-build.mjs';

// This suite exercises real ingress -> Takt -> Rechain/Reactor paths. It is a
// correctness run on a small topology, never a throughput measurement. Expected
// application rejections are isolated from the benchmark's measured load.
export async function runCorrectness({options, progress = value => console.log(JSON.stringify(value, json))} = {}) {
  options ??= parseOptions(['--smoke', '--subnets=2', '--canisters-per-subnet=2', '--users=64', '--channels=32']);
  assert.ok(options.subnets >= 2 && options.canistersPerSubnet >= 2, 'Correctness needs local, same-subnet and XNet routes');
  assert.ok(options.populations.length === 1 && options.populations[0] >= options.canisters * 4);
  assert.ok(options.channels >= 16, 'Correctness needs distinct populated channels');
  const temporaryDirectory = fileURLToPath(new URL('../../../tmp/chat-rsx-state/', import.meta.url));
  await mkdir(temporaryDirectory, {recursive: true});
  process.env.TMPDIR = temporaryDirectory;
  const verified = await verifyBuild(join(options.artifactDirectory, 'manifest.json'));
  const session = await createSession({binary: options.binary, subnets: options.subnets,
    stateDirectory: new URL('../../../tmp/chat-rsx-state/', import.meta.url)});
  let group;
  const checks = [];
  const wallStart = performance.now();
  try {
    const {pic} = session;
    group = await installGroup(pic, options, progress);
    const {cells, definitions} = group;
    const workload = createWorkload({canisterIds: cells.map(cell => cell.canisterId),
      userCount: options.populations[0], channelCount: options.channels, seed: options.seed,
      payloadBytes: 32, canistersPerSubnet: options.canistersPerSubnet});
    const population = await populate(cells, workload, options, progress);
    const body = new TextEncoder().encode('real-workflow correctness');
    let nextNonce = 1_000_000_000n;
    const actorAs = (shard, principal) => {
      const actor = createWireActor({pic, canisterId: cells[shard].canisterId, interface: definitions, sender: principal});
      actor.setPrincipal(principal);
      return actor;
    };
    const make = (senderIndex, targetId, principal) => {
      const sender = workload.user(senderIndex), target = workload.route(targetId);
      return {senderIndex, senderId: sender.id, senderPrincipal: principal ?? sender.principal,
        senderShard: sender.shard, targetId, targetShard: target.shard,
        kind: target.kind === 'channel' ? 'channel' : 'dm', nonce: nextNonce++, body};
    };
    const total = async () => {
      const rows = await states(cells);
      return {...counters(rows), retainedMessages: rows.reduce((sum, row) => sum + Number(row.retainedMessages), 0)};
    };
    const logCheck = (name, details = {}) => {
      checks.push({name, ...details});
      progress({phase: 'correctness', name, ...details});
    };
    const expectedDelta = (before, after, expected) => {
      const difference = subtract(after, before);
      for (const [key, value] of Object.entries({channelMessages: 0, directMessages: 0, directCopies: 0, failed: 0, rejected: 0, ...expected})) {
        assert.equal(difference[key], value, `Unexpected ${key} delta: ${JSON.stringify(difference)}`);
      }
      return difference;
    };
    async function settle(messages, {expected = 'Done', allStatuses = messages.length <= 16} = {}) {
      const receipts = [];
      for (let offset = 0; offset < messages.length; offset += 32) {
        receipts.push(...await Promise.all(messages.slice(offset, offset + 32).map(async message =>
          ({message, handle: await cells[message.senderShard].submit(message)}))));
        if (messages.length >= 1000 && (offset + 32) % 512 === 0) {
          progress({phase: 'correctness-submit', submitted: Math.min(offset + 32, messages.length), total: messages.length});
        }
      }
      let pending = receipts;
      let drained = false;
      for (let round = 1; round <= options.maxDrainRounds; round++) {
        await pic.advanceTime(options.roundMillis);
        await pic.tick(1);
        const remaining = [];
        for (let offset = 0; offset < pending.length; offset += 64) {
          await Promise.all(pending.slice(offset, offset + 64).map(async receipt => {
            const reply = await receipt.handle.read();
            if (reply === null) remaining.push(receipt);
            else receipt.reply = reply;
          }));
        }
        pending = remaining;
        const rows = await states(cells);
        if (pending.length === 0 && isDrained(rows)) {drained = true; break}
        if (round % 10 === 0) progress({phase: 'correctness-drain', round, ingress: pending.length, ...counters(rows)});
      }
      assert.ok(drained, 'Correctness workflows must drain');
      for (const receipt of receipts) {
        if (expected === 'Rejected') assert.ok(receipt.reply.tag === 'err', `Expected rejected ingress: ${JSON.stringify(receipt.reply, json)}`);
        else assert.ok(receipt.reply.tag === 'ok', `Expected workflow admission: ${JSON.stringify(receipt.reply, json)}`);
      }
      const inspect = allStatuses ? receipts : [receipts[0], receipts.at(-1)];
      for (const receipt of inspect) {
        if (expected === 'Rejected') continue;
        receipt.status = await cells[receipt.message.senderShard].actor.workflow_status(receipt.reply.value);
        assert.ok(expected === receipt.status.tag, `Expected ${expected} workflow: ${JSON.stringify(receipt.status, json)}`);
      }
      return receipts;
    }
    async function history(shard, target) {
      const rows = [];
      let cursor = 0n;
      while (true) {
        const page = await cells[shard].actor.history(target, cursor, 100n);
        if (page.length === 0) break;
        for (const item of page) {
          assert.ok(item.sequence > cursor, 'History must advance in strict sequence order');
          if (rows.length) assert.equal(item.sequence, rows.at(-1).sequence + 1n, 'Retained sequence range must have no gaps');
          rows.push(item); cursor = item.sequence;
        }
      }
      assert.equal(new Set(rows.map(row => `${row.sender}/${row.nonce}`)).size, rows.length, 'No duplicate retained message identity');
      return rows;
    }
    function findChannel(predicate, excluded = new Set()) {
      for (let user = 0; user < workload.userCount; user++) {
        for (const index of workload.memberships(user)) {
          const channel = workload.channel(index);
          if (!excluded.has(channel.id.toString()) && predicate(user, channel)) return {user, channel};
        }
      }
      throw new Error('Could not find required populated channel route');
    }
    const localChannel = findChannel((user, channel) => user % cells.length === channel.shard);
    const remoteChannel = findChannel((user, channel) =>
      Math.floor((user % cells.length) / options.canistersPerSubnet) !== Math.floor(channel.shard / options.canistersPerSubnet));
    const retentionChannel = findChannel((user, channel) =>
      Math.floor((user % cells.length) / options.canistersPerSubnet) !== Math.floor(channel.shard / options.canistersPerSubnet),
    new Set([localChannel.channel.id.toString(), remoteChannel.channel.id.toString()]));

    // Read-only routing uses the actual DCID codec and generated principal IDs.
    for (let index = 0; index < workload.userCount; index++) {
      assert.equal(workload.route(workload.userId(index)).shard, index % cells.length);
      for (const channel of workload.memberships(index)) {
        const target = workload.channel(channel);
        assert.equal(await cells[target.shard].actor.membership(workload.userId(index), target.id), true);
      }
    }
    logCheck('DCID routing and populated memberships', {users: workload.userCount, memberships: population.counts.memberships});

    const stranger = Principal.anonymous();
    const outsider = actorAs(0, stranger);
    const beforeAdmin = await total();
    assert.equal(await outsider.admin_configure(cells.map(cell => cell.canisterId)), false);
    for (const [method, rows] of [
      ['admin_populate_users', [{id: workload.userId(0), principal: stranger}]],
      ['admin_populate_channels', [{id: workload.channel(0).id}]],
      ['admin_populate_memberships', [{user: workload.userId(localChannel.user), channel: localChannel.channel.id, principal: stranger}]],
    ]) assert.match(expectVariant(await outsider[method](rows), 'err'), /Unauthorized/);
    expectedDelta(beforeAdmin, await total(), {admitted: 0, completed: 0, evicted: 0, retainedMessages: 0});
    await assertReactorUnauthorized(pic, cells[0].canisterId, stranger);
    logCheck('Unauthorized admin and Reactor ingress rejected');

    let before = await total();
    const forged = make(localChannel.user, localChannel.channel.id, stranger);
    await settle([forged], {expected: 'Rejected'});
    expectedDelta(before, await total(), {admitted: 0, completed: 0, rejected: 1});
    logCheck('Ingress cannot impersonate a populated sender');

    const unjoined = Array.from({length: workload.channelCount}, (_, index) => index)
      .find(index => !workload.memberships(0).includes(index));
    before = await total();
    const denied = await settle([make(0, workload.channel(unjoined).id)], {expected: 'Failed'});
    assert.match(denied[0].status.value, /NotMember/);
    expectedDelta(before, await total(), {admitted: 1, completed: 0, failed: 1});
    logCheck('Non-member channel send fails before reducer commit');

    const successful = [];
    for (const [name, pair] of [['local', localChannel], ['cross-subnet', remoteChannel]]) {
      const message = make(pair.user, pair.channel.id);
      before = await total();
      const [receipt] = await settle([message]);
      expectedDelta(before, await total(), {admitted: 1, completed: 1, channelMessages: 1});
      const rows = await cells[message.targetShard].actor.history(message.targetId, receipt.status.value.sequence - 1n, 1n);
      assert.equal(rows[0].nonce, message.nonce);
      assert.equal(rows[0].sender, message.senderId);
      successful.push(receipt);
      logCheck(`${name} channel delivery through Takt`, {sequence: receipt.status.value.sequence});
    }
    const localDm = make(0, workload.userId(cells.length));
    const remoteDm = make(0, workload.userId(options.canistersPerSubnet));
    for (const [name, message] of [['local', localDm], ['cross-subnet', remoteDm]]) {
      before = await total();
      const [receipt] = await settle([message]);
      const delta = expectedDelta(before, await total(), {admitted: 1, completed: 1, directMessages: 1, directCopies: 1});
      assert.equal(delta.committed, 1, 'A DM must count once, not once for each history copy');
      for (const [shard, target] of [[message.senderShard, message.senderId], [message.targetShard, message.targetId]]) {
        assert.ok((await history(shard, target)).some(row => row.sender === message.senderId && row.nonce === message.nonce));
      }
      successful.push(receipt);
      logCheck(`${name} DM commits once and retains sender copy`);
    }
    for (const previous of [successful[1], successful.at(-1)]) {
      before = await total();
      const [duplicate] = await settle([previous.message]);
      expectedDelta(before, await total(), {admitted: 1, completed: 1});
      assert.deepEqual(duplicate.status.value, previous.status.value);
      before = await total();
      const [conflict] = await settle([{...previous.message, body: new TextEncoder().encode('different body')}], {expected: 'Failed'});
      assert.match(conflict.status.value, /NonceConflict/);
      expectedDelta(before, await total(), {admitted: 1, completed: 0, failed: 1});
    }
    logCheck('Retained channel and DM duplicate identity is idempotent; changed body rejected');

    const missingRecipient = encodeWithId(cells[options.canistersPerSubnet].canisterId, 2_000_000n);
    const rejectedDm = make(0, missingRecipient);
    const senderBefore = await cells[rejectedDm.senderShard].actor.window_info(rejectedDm.senderId);
    before = await total();
    const [missing] = await settle([rejectedDm], {expected: 'Failed'});
    assert.match(missing.status.value, /MissingUser/);
    expectedDelta(before, await total(), {admitted: 1, completed: 0, failed: 1});
    assert.deepEqual(await cells[rejectedDm.senderShard].actor.window_info(rejectedDm.senderId), senderBefore);
    logCheck('Missing DM recipient creates no sender copy');

    const protectedChannel = successful[1], protectedDm = successful.at(-1);
    for (const receipt of [protectedChannel, protectedDm]) {
      const anonymousReader = actorAs(receipt.message.targetShard, stranger);
      assert.deepEqual(await anonymousReader.history(receipt.message.targetId, 0n, 100n), []);
      assert.deepEqual(await anonymousReader.window_info(receipt.message.targetId), {next: 0n, retained: 0n, members: 0n});
      assert.equal((await actorAs(receipt.message.senderShard, stranger).workflow_status(receipt.reply.value)).tag, 'Missing');
      const authorized = actorAs(receipt.message.targetShard, receipt.message.kind === 'dm'
        ? workload.userPrincipal(workload.route(receipt.message.targetId).index) : receipt.message.senderPrincipal);
      assert.ok((await authorized.history(receipt.message.targetId, 0n, 100n)).length > 0);
    }
    assert.equal(await actorAs(protectedChannel.message.targetShard, stranger)
      .membership(protectedChannel.message.senderId, protectedChannel.message.targetId), false);
    logCheck('History, membership and workflow queries enforce caller authorization');

    const firstChannelMessage = make(retentionChannel.user, retentionChannel.channel.id);
    before = await total();
    await settle([firstChannelMessage]);
    await settle(Array.from({length: 2999}, () => make(retentionChannel.user, retentionChannel.channel.id)));
    expectedDelta(before, await total(), {admitted: 3000, completed: 3000, channelMessages: 3000});
    let rows = await history(retentionChannel.channel.shard, retentionChannel.channel.id);
    assert.equal(rows.length, 3000); assert.equal(rows[0].sequence, 1n); assert.equal(rows.at(-1).sequence, 3000n);
    assert.equal(rows[0].nonce, firstChannelMessage.nonce);
    before = await total();
    await settle([make(retentionChannel.user, retentionChannel.channel.id)]);
    expectedDelta(before, await total(), {admitted: 1, completed: 1, channelMessages: 1, evicted: 1, retainedMessages: 0});
    rows = await history(retentionChannel.channel.shard, retentionChannel.channel.id);
    assert.equal(rows.length, 3000); assert.equal(rows[0].sequence, 2n); assert.equal(rows.at(-1).sequence, 3001n);
    assert.ok(!rows.some(row => row.nonce === firstChannelMessage.nonce));
    logCheck('Channel history evicts exactly the oldest entry at 3001 messages', {retained: rows.length});

    // Replays after eviction are outside the deliberately bounded client receipt
    // contract. Durable Reactor retries use independent transport identities.
    before = await total();
    const [expiredReceipt] = await settle([firstChannelMessage]);
    expectedDelta(before, await total(), {admitted: 1, completed: 1, channelMessages: 1, evicted: 1, retainedMessages: 0});
    assert.equal(expiredReceipt.status.value.sequence, 3002n);
    logCheck('Client nonce receipts expire with retention; post-eviction replay is a new commit');

    const dmSender = workload.userCount - cells.length;
    const dmRecipient = dmSender + options.canistersPerSubnet;
    const sender = workload.user(dmSender), recipient = workload.user(dmRecipient);
    for (const user of [sender, recipient]) assert.equal((await cells[user.shard].actor.window_info(user.id)).retained, 0n);
    before = await total();
    await settle([make(dmSender, recipient.id)]);
    await settle(Array.from({length: 299}, () => make(dmSender, recipient.id)));
    expectedDelta(before, await total(), {admitted: 300, completed: 300, directMessages: 300, directCopies: 300});
    for (const user of [sender, recipient]) {
      rows = await history(user.shard, user.id);
      assert.equal(rows.length, 300); assert.equal(rows[0].sequence, 1n); assert.equal(rows.at(-1).sequence, 300n);
    }
    before = await total();
    await settle([make(dmSender, recipient.id)]);
    expectedDelta(before, await total(), {admitted: 1, completed: 1, directMessages: 1, directCopies: 1, evicted: 2, retainedMessages: 0});
    for (const user of [sender, recipient]) {
      rows = await history(user.shard, user.id);
      assert.equal(rows.length, 300); assert.equal(rows[0].sequence, 2n); assert.equal(rows.at(-1).sequence, 301n);
    }
    before = await total();
    await settle([make(dmRecipient, sender.id)]);
    expectedDelta(before, await total(), {admitted: 1, completed: 1, directMessages: 1, directCopies: 1, evicted: 2, retainedMessages: 0});
    for (const user of [sender, recipient]) {
      rows = await history(user.shard, user.id);
      assert.equal(rows.length, 300); assert.equal(rows[0].sequence, 3n); assert.equal(rows.at(-1).sender, recipient.id);
    }
    logCheck('DM sent and received entries share each user\'s exact 300-entry history', {retainedPerUser: 300});

    for (const cell of cells) {
      const info = await cell.actor.get_chain_info({from: null}, {some: 0});
      assert.ok('ok' in info);
      assert.equal(info.ok.chain.settings.recordTransactions, false);
      assert.equal(info.ok.chain.settings.archiveEnabled, false);
      assert.equal(info.ok.local_records, 0n);
      assert.deepEqual(info.ok.archives, []);
      const blocks = await cell.actor.get_blocks([{start: 0n, length: 100n}], {some: 0});
      assert.ok('ok' in blocks); assert.deepEqual(blocks.ok.blocks, []);
    }
    logCheck('Reducer dispatch records no chat blocks or archives');
    const logs = await Promise.all(cells.map(cell => canisterLogs(pic, cell)));
    const traps = logs.flatMap((entries, shard) => entries.filter(entry => entry.text.includes('[TRAP]')).map(entry => ({shard, ...entry})));
    assert.deepEqual(traps, [], `Unexpected canister traps: ${JSON.stringify(traps, json)}`);
    const final = await total();
    const result = {format: 'fkinchat-correctness-v1', passed: true, createdAt: new Date().toISOString(),
      scope: 'Real PocketIC ingress, Takt workflow, Reactor XNet and unrecorded Rechain reducer correctness; no throughput claim',
      topology: group.topology, population: population.counts, verifiedBuildFiles: verified.filesChecked,
      buildCreatedAt: verified.manifest.createdAt, checks, final, wallMillis: performance.now() - wallStart};
    await mkdir(options.resultDirectory, {recursive: true});
    const path = join(options.resultDirectory, `correctness-${result.createdAt.replaceAll(':', '-').replaceAll('.', '-')}.json`);
    await writeFile(path, JSON.stringify(result, json, 2) + '\n');
    progress({phase: 'correctness-complete', passed: true, checks: checks.length, final, resultPath: path});
    return {...result, resultPath: path};
  } finally {
    await session.shutdown();
  }
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  const extra = process.argv.slice(2);
  const options = parseOptions(['--smoke', '--subnets=2', '--canisters-per-subnet=2', '--users=64', '--channels=32', ...extra]);
  await runCorrectness({options});
}
