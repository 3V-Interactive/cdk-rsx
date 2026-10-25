import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {encodeAwaitCanisterCallRequest} from '@dfinity/pic/dist/pocket-ic-client-types.js';
import {json, sum} from './metrics.mjs';
import {mapConcurrent} from './io.mjs';

export const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
export async function installGroup(pic, options, progress = () => {}) {
  const definitions = await import(pathToFileURL(join(options.artifactDirectory, 'chat.idl.mjs')));
  const wasm = gzipSync(await readFile(join(options.artifactDirectory, 'chat.wasm')));
  const topology = (await pic.getTopology()).filter(subnet => subnet.type === 'Application');
  assert.equal(topology.length, options.subnets, 'Requested application subnet topology must exist');
  const fields = new Map(definitions.idlFactory({IDL})._fields);
  const sendType = fields.get('send');
  assert.ok(sendType, 'Missing send endpoint in generated Candid');
  const cells = [];
  for (let index = 0; index < options.canisters; index++) {
    const subnetIndex = Math.floor(index / options.canistersPerSubnet);
    const targetSubnetId = topology[subnetIndex].id;
    const canisterId = await pic.createCanister({sender: owner, controllers: [owner],
      cycles: 1_000_000_000_000_000_000n, targetSubnetId});
    const args = [owner, BigInt(options.batchItems), options.instructionBudget, BigInt(options.concurrency),
      BigInt(options.batchBytes), BigInt(options.callbacks)];
    await pic.installCode({sender: owner, canisterId, wasm, arg: IDL.encode(definitions.init({IDL}), args), targetSubnetId});
    const actualSubnet = await pic.getCanisterSubnetId(canisterId);
    assert.equal(actualSubnet.toText(), targetSubnetId.toText(), 'Canister must be installed on its explicit target subnet');
    const actor = pic.createActor.length === 2 ? pic.createActor(definitions.idlFactory, canisterId)
      : pic.createActor({idlFactory: definitions.idlFactory, canisterId});
    actor.setPrincipal(owner);
    const cell = {index, subnetIndex, canisterId, actor, pic};
    cell.prepareUpdate = (method, args, sender = owner) => {
      const type = fields.get(method);
      assert.ok(type, `Unknown actor endpoint ${method}`);
      const payload = new Uint8Array(IDL.encode(type.argTypes, args));
      return {payloadBytes: payload.byteLength, submit: async () => {
        const handle = await pic.client.submitCall({canisterId, sender, method, payload});
        return {payloadBytes: payload.byteLength, read: async () => {
        // awaitCall always ticks, even for a completed ingress. Read status only;
        // the load driver is the sole owner of measured ticks and time advances.
        const result = await pic.client.ingressStatus({messageId: encodeAwaitCanisterCallRequest(handle)});
          return result ? IDL.decode(type.retTypes, result.body)[0] : null;
        }};
      }};
    };
    cell.submitUpdate = (method, args, sender = owner) => cell.prepareUpdate(method, args, sender).submit();
    cell.submit = message => cell.submitUpdate('send', [{sender: message.senderId,
      target: message.targetId, nonce: message.nonce, body: message.body}], message.senderPrincipal);
    cells.push(cell);
    if ((index + 1) % options.canistersPerSubnet === 0) progress({phase: 'install', installed: index + 1, canisters: options.canisters});
  }
  for (const cell of cells) assert.equal(await cell.actor.admin_configure(cells.map(c => c.canisterId)), true);
  return {cells, definitions, topology: topology.map((subnet, index) => ({index, id: subnet.id.toText(), nodes: subnet.size,
    canisters: cells.filter(c => c.subnetIndex === index).map(c => c.canisterId.toText())}))};
}

export const states = (cells, concurrency = 64) => mapConcurrent(cells, concurrency, cell => cell.actor.stats());

export async function populate(cells, workload, options, progress = () => {}) {
  const start = performance.now();
  const expected = cells.map(() => ({users: 0, channels: 0, memberships: 0}));
  const counts = {users: 0, channels: 0, memberships: 0}, calls = {users: 0, channels: 0, memberships: 0};
  let populationTicks = 0, encodedPayloadBytes = 0, groups = 0;
  for (const kind of ['users', 'channels', 'memberships']) {
    let group = [], bytesBySubnet = Array(options.subnets).fill(0), bytes = 0;
    const flush = async () => {
      if (!group.length) return;
      groups++;
      const pending = await Promise.all(group.map(async entry => ({...entry, handle: await entry.prepared.submit()})));
      for (let round = 0; pending.some(entry => !entry.reply); round++) {
        assert.ok(round < 300, 'Batched population calls did not finish within 300 explicit ticks');
        // Setup is outside workload timing. Execute a bounded ingress group on
        // all subnets together, instead of one auto-ticked update per batch.
        await cells[0].pic.tick(1);
        populationTicks++;
        await Promise.all(pending.filter(entry => !entry.reply).map(async entry => {entry.reply = await entry.handle.read()}));
      }
      for (const {shard, records, reply} of pending) {
        assert.ok('ok' in reply, `Population ${kind}: ${JSON.stringify(reply, json)}`);
        assert.equal(Number(reply.ok), records.length, 'Admin population must insert the entire validated batch');
        counts[kind] += records.length;
        expected[shard][kind] += records.length;
        calls[kind]++;
      }
      if (groups % 10 === 0) progress({phase: 'populate', kind, records: counts[kind], batches: calls[kind], populationTicks});
      group = []; bytesBySubnet = Array(options.subnets).fill(0); bytes = 0;
    };
    for (const {shard, records} of workload.populationBatches({batchSize: options.populationBatch, kind})) {
      const prepared = cells[shard].prepareUpdate(`admin_populate_${kind}`, [records]);
      const subnet = cells[shard].subnetIndex;
      if (group.length && (group.length >= 64 || bytes + prepared.payloadBytes > 6 * 1024 * 1024 ||
        bytesBySubnet[subnet] + prepared.payloadBytes > 1_500_000)) await flush();
      group.push({shard, records, prepared});
      bytes += prepared.payloadBytes;
      bytesBySubnet[subnet] += prepared.payloadBytes;
      encodedPayloadBytes += prepared.payloadBytes;
    }
    await flush();
    progress({phase: 'populated', kind, records: counts[kind], batches: calls[kind]});
  }
  const rows = await states(cells);
  for (let i = 0; i < cells.length; i++) for (const kind of Object.keys(counts)) {
    assert.equal(Number(rows[i][kind]), expected[i][kind], `Populated ${kind} count must match on shard ${i}`);
  }
  assert.equal(counts.users, workload.userCount);
  assert.equal(counts.channels, workload.channelCount);
  assert.equal(sum(rows, 'admitted'), 0, 'Population must not start chat workflows');
  assert.equal(sum(rows, 'channelMessages') + sum(rows, 'directMessages'), 0);
  return {counts, calls, perCanister: expected, wallMillis: performance.now() - start, populationTicks, groups, encodedPayloadBytes,
    scope: 'Admin reducer population; excluded from offered chat ingress and measured time'};
}

export async function canisterLogs(pic, cell) {
  const reply = await pic.client.queryCall({canisterId: Principal.managementCanister(), sender: owner,
    effectivePrincipal: {canisterId: cell.canisterId}, method: 'fetch_canister_logs',
    payload: new Uint8Array(IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: cell.canisterId}]))});
  const records = IDL.decode([IDL.Record({canister_log_records: IDL.Vec(IDL.Record({
    idx: IDL.Nat64, timestamp_nanos: IDL.Nat64, content: IDL.Vec(IDL.Nat8),
  }))})], reply.body)[0].canister_log_records;
  return records.map(record => ({index: record.idx, timestamp: record.timestamp_nanos, text: new TextDecoder().decode(record.content)}));
}
