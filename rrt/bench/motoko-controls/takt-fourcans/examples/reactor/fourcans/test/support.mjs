import assert from 'node:assert/strict';
import {mkdir, writeFile} from 'node:fs/promises';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {encodeAwaitCanisterCallRequest} from '../../../../../ash/node_modules/@dfinity/pic/dist/pocket-ic-client-types.js';
import {artifact, install, owner} from '../../../../checks/support/harness.mjs';
export {owner, upgrade, withPocketIc} from '../../../../checks/support/harness.mjs';
export const kinds = ['Local', 'Parallel', 'Sequence', 'Scheduled', 'Child'];
// Weighted roots: twelve read fan-outs for each relay, scheduled job and child.
export const heavyKinds = [...Array(12).fill('Fanout'), 'Relay', 'Scheduled', 'Child'];
export const subnet = {state: {type: 'new'}, enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false};
export const options = (crossSubnet, canisters = 4) => ({application: Array.from({length: crossSubnet ? canisters : 1}, () => ({...subnet})), processingTimeoutMs: 120_000});

export async function group(pic, {canisters = 4, batchItems = 64, budget = 1_000_000_000n, concurrency = 512,
  batchBytes = 1_900_000, callbacks = 40, crossSubnet = false} = {}) {
  assert.ok(Number.isInteger(canisters) && canisters >= 4, 'The workload requires three distinct remote peers per cell');
  const topology = await pic.getTopology();
  const cells = [];
  for (let i = 0; i < canisters; i++) cells.push(await install(pic, 'reactor_cell',
    [owner, BigInt(batchItems), budget, BigInt(concurrency), BigInt(batchBytes), BigInt(callbacks)], {
    cycles: 100_000_000_000_000n, targetSubnetId: topology[crossSubnet ? i : 0].id,
  }));
  for (const cell of cells) for (const peer of cells) if (cell !== peer) assert.equal(await cell.actor.addPeer(peer.canisterId), true);
  const {definitions: {idlFactory}} = await artifact('reactor_cell');
  const start = idlFactory({IDL})._fields.find(([name]) => name === 'start')[1];
  for (const cell of cells) {
    // Pic JS's deferred awaitCall unconditionally ticks, even for a completed
    // ingress. Use its lower-level read endpoint so the benchmark alone owns
    // rounds. This is a harness dependency on the pinned Ash/Pic JS client.
    cell.submit = async (kind, input) => {
      const call = await pic.client.submitCall({canisterId: cell.canisterId, sender: owner, method: 'start',
        payload: new Uint8Array(IDL.encode(start.argTypes, [kind, input]))});
      let admission;
      return async () => {
        if (admission) return admission;
        // This server's raw_caller uses the newer RawPrincipalId wrapper; the
        // older JS client encodes that optional field incorrectly. Omitting it
        // matches awaitCall and is safe for this harness-owned ingress handle.
        const result = await pic.client.ingressStatus({messageId: encodeAwaitCanisterCallRequest(call)});
        if (!result) return null;
        admission = IDL.decode(start.retTypes, result.body)[0];
        return admission;
      };
    };
  }
  return cells;
}
export const states = cells => Promise.all(cells.map(cell => cell.actor.state()));
export function args(cells, i, job, extra = {}) {
  return {run: 1n, job: BigInt(job), units: 1n, delayMillis: 2000n,
    left: cells[(i + 1) % cells.length].canisterId, right: cells[(i + 2) % cells.length].canisterId,
    child: cells[(i + 3) % cells.length].canisterId, ...extra};
}
export const status = async (cell, kind, id) => (await cell.actor.takt_inspect({[kind]: {Status: id}}))[kind].Status[0];
export const snapshot = async (cell, kind, id) => (await cell.actor.takt_inspect({[kind]: {Snapshot: {id, version: [], history: [{from: 0n, limit: 128n}]}}}))[kind].Snapshot[0];
export function drained(s) {
  return s.pending === 0n && s.eventWaits === 0n && s.transport.outgoing === 0n && s.transport.incoming === 0n &&
    s.transport.completions === 0n && s.transport.activeCalls === 0n && s.scheduler.ready === 0n && s.scheduler.immediateArmed === 0n;
}
export async function drive(pic, cells, predicate = rows => rows.every(drained), {roundMillis = 1000, maxRounds = 1200, beforeRound, onRound, returnPartial = false} = {}) {
  const samples = [];
  for (let round = 1; round <= maxRounds; round++) {
    if (beforeRound) await beforeRound(round);
    await pic.advanceTime(roundMillis);
    await pic.tick(1); // Exactly one replica round. Never await an update here.
    const rows = await states(cells);
    samples.push({round, rows});
    if (onRound) await onRound(rows, round);
    if (predicate(rows)) return {finished: true, rounds: round, simulatedMillis: round * roundMillis, samples, rows};
  }
  const rows = await states(cells);
  if (returnPartial) return {finished: false, rounds: maxRounds, simulatedMillis: maxRounds * roundMillis, samples, rows};
  throw new Error('Workload did not drain: ' + JSON.stringify(rows, json));
}
export async function canisterLogs(pic, cell) {
  const [controller] = await pic.getControllers(cell.canisterId);
  const reply = await pic.client.queryCall({canisterId: Principal.managementCanister(), sender: controller,
    effectivePrincipal: {canisterId: cell.canisterId}, method: 'fetch_canister_logs',
    payload: new Uint8Array(IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: cell.canisterId}]))});
  const records = IDL.decode([IDL.Record({canister_log_records: IDL.Vec(IDL.Record({
    idx: IDL.Nat64, timestamp_nanos: IDL.Nat64, content: IDL.Vec(IDL.Nat8),
  }))})], reply.body)[0].canister_log_records;
  return records.map(record => ({index: record.idx, timestamp: record.timestamp_nanos,
    text: new TextDecoder().decode(record.content)}));
}
export const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
export async function capture(cell, kind, id, filename) {
  const bundle = await snapshot(cell, kind, id);
  assert.ok(bundle?.snapshot.graph[0]);
  const directory = new URL('./captures/', import.meta.url);
  await mkdir(directory, {recursive: true});
  await writeFile(new URL(`${filename}.json`, directory), JSON.stringify({...bundle.snapshot, history: bundle.history[0],
    source: 'Reactor integration, compiled graph and actual PocketIC execution'}, json, 2) + '\n');
  return bundle;
}
export async function enqueueRoots(pic, cells, count, extra = {}, start = 0, selectedKinds = kinds) {
  assert.ok(Number.isSafeInteger(count) && count > 0 && Number.isSafeInteger(start) && start >= 0);
  const receipts = [];
  const mixSize = cells.length * selectedKinds.length;
  for (let offset = 0; offset < count; offset++) {
    const index = start + offset, cycle = Math.floor(index / mixSize);
    const i = Math.floor(index / selectedKinds.length) % cells.length, k = index % selectedKinds.length;
    const kind = selectedKinds[k];
    const result = await cells[i].submit({[kind]: null}, args(cells, i, cycle * selectedKinds.length + k, extra));
    receipts.push({cell: i, kind, result});
  }
  return receipts;
}
export async function enqueueMix(pic, cells, cycles, extra = {}, startCycle = 0, selectedKinds = kinds) {
  const mixSize = cells.length * selectedKinds.length;
  return enqueueRoots(pic, cells, cycles * mixSize, extra, startCycle * mixSize, selectedKinds);
}
export async function checkReceipts(cells, receipts) {
  for (const receipt of receipts) {
    const result = await receipt.result();
    assert.ok(result, 'Read admission results before IC ingress history expires');
    assert.ok('ok' in result, `${receipt.kind} admission: ${JSON.stringify(result, json)}`);
    receipt.id = result.ok;
    assert.ok('Done' in (await status(cells[receipt.cell], receipt.kind, receipt.id)), `${receipt.kind} did not succeed`);
  }
}
export function expectedCounts(cycles) {
  return {open: BigInt(cycles), reserve: BigInt(cycles * 2), deliver: BigInt(cycles * 2), close: BigInt(cycles * 3), audit: BigInt(cycles * 4)};
}
export function checkCounts(rows, cycles) {
  for (const row of rows) {
    assert.deepEqual(row.counts, expectedCounts(cycles));
    assert.equal(row.total, BigInt(cycles * 12));
    assert.equal(row.lastCaller[0].toText(), owner.toText());
    assert.equal(row.fingerprints, BigInt(cycles * 12));
  }
}
