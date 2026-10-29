import assert from 'node:assert/strict';
import {mkdir, writeFile} from 'node:fs/promises';
import {IDL} from '@icp-sdk/core/candid'; // Fixed IC management protocol only.
import {encodeWireArgs, decodeWireResponse} from '../../../../tests/pocketic/wire-client.mjs';
import {Principal} from '@icp-sdk/core/principal';
import {encodeAwaitCanisterCallRequest} from '@dfinity/pic/dist/pocket-ic-client-types.js';
import {artifact, install, owner} from '../support/harness.mjs';
import {defaultInstructionBudget} from '../support/run-io.mjs';
import {variant, some, expectVariant} from '../../wire-support.mjs';
export {variant, some, expectVariant} from '../../wire-support.mjs';
export {owner, upgrade, withPocketIc} from '../support/harness.mjs';
export const kinds = ['Local', 'Parallel', 'Sequence', 'Scheduled', 'Child'];
// Weighted roots: twelve read fan-outs for each relay, scheduled job and child.
export const heavyKinds = [...Array(12).fill('Fanout'), 'Relay', 'Scheduled', 'Child'];
export const subnet = {state: {type: 'new'}, enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false};
export const options = (crossSubnet, canisters = 4) => ({application: Array.from({length: crossSubnet ? canisters : 1}, () => ({...subnet})), processingTimeoutMs: 120_000});

export async function group(pic, {canisters = 4, batchItems = 64, budget = defaultInstructionBudget, concurrency = 512,
  batchBytes = 1_900_000, callbacks = 40, crossSubnet = false} = {}) {
  assert.ok(Number.isInteger(canisters) && canisters >= 4, 'The workload requires three distinct remote peers per cell');
  const topology = await pic.getTopology();
  const cells = [];
  for (let i = 0; i < canisters; i++) cells.push(await install(pic, 'reactor_cell',
    [owner, BigInt(batchItems), budget, BigInt(concurrency), BigInt(batchBytes), BigInt(callbacks)], {
    cycles: 100_000_000_000_000n, targetSubnetId: topology[crossSubnet ? i : 0].id,
  }));
  for (const cell of cells) for (const peer of cells) if (cell !== peer) assert.equal(await cell.actor.addPeer(peer.canisterId), true);
  const {definitions} = await artifact('reactor_cell');
  for (const cell of cells) {
    // Current RRT queues ingress; the separately maintained HRRT comparison
    // still returns an execution ID directly. Record the measured contract.
    cell.deferredAdmission = definitions.methods.some(method => method.name === 'request_status');
    // Pic JS's deferred awaitCall unconditionally ticks, even for a completed
    // ingress. Use its lower-level read endpoint so the benchmark alone owns
    // rounds. This is a harness dependency on the pinned Ash/Pic JS client.
    cell.submit = async (kind, input) => {
      const call = await pic.client.submitCall({canisterId: cell.canisterId, sender: owner, method: 'start',
        payload: cell.ingress ? cell.ingress.encode(kind,input) : encodeWireArgs(definitions, 'start', [kind, input])});
      let admission;
      return async () => {
        if (admission) return admission;
        // This server's raw_caller uses the newer RawPrincipalId wrapper; the
        // older JS client encodes that optional field incorrectly. Omitting it
        // matches awaitCall and is safe for this harness-owned ingress handle.
        const result = await pic.client.ingressStatus({messageId: encodeAwaitCanisterCallRequest(call)});
        if (!result) return null;
        admission = cell.ingress ? cell.ingress.decode(result.body) : decodeWireResponse(definitions, 'start', result.body);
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
export async function admission(cell, kind, id) {
  if (!cell.deferredAdmission) return {execution: id, receivedAt: null};
  const receipt = (await cell.actor.request_status(id))?.some;
  if (!receipt || receipt.tag === 'Pending') return undefined;
  const started = expectVariant(receipt, 'Started');
  assert.equal(started.workflow.tag, kind, 'Receipt must name the requested workflow');
  return started;
}
// Read-only, after the timed drain. Preserve queue wait instead of reporting
// later workflow admission as though it were receipt of the client request.
export async function receiptTimes(cells, receipts, {onBatch} = {}) {
  const times = cells.map(() => new Map());
  const queued = receipts.filter(r => cells[r.cell].deferredAdmission && r.reply?.tag === 'ok');
  for (let offset = 0; offset < queued.length; offset += 64) {
    await Promise.all(queued.slice(offset, offset + 64).map(async receipt => {
      const started = await admission(cells[receipt.cell], receipt.kind, receipt.id);
      assert.ok(started, 'A drained queued request must have a resolved receipt');
      const key = `${receipt.kind}:${started.execution}`;
      assert.ok(!times[receipt.cell].has(key), 'Distinct requests must not share an execution');
      times[receipt.cell].set(key, started.receivedAt);
    }));
    if (onBatch) await onBatch(Math.min(offset + 64, queued.length));
  }
  return times;
}
export function latencySummary(samples, scope, total) {
  const sorted = samples.toSorted((a, b) => a - b);
  const percentile = p => sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * p) - 1)] ?? null;
  return {scope, samples: sorted.length, total, p50: percentile(0.5), p95: percentile(0.95), maximum: sorted.at(-1) ?? null};
}
export async function status(cell, kind, id) {
  const started = await admission(cell, kind, id);
  return started && expectVariant(expectVariant(await cell.actor.takt_inspect(
    variant(kind, variant('Status', started.execution))), kind), 'Status')?.some;
}
export async function snapshot(cell, kind, id) {
  const started = await admission(cell, kind, id);
  return started && expectVariant(expectVariant(await cell.actor.takt_inspect(
    variant(kind, variant('Snapshot', {id: started.execution, version: null,
      history: some({from: 0n, limit: 128n})}))), kind), 'Snapshot')?.some;
}
export function drained(s) {
  return (s.queuedRequests ?? 0n) === 0n && s.pending === 0n && s.eventWaits === 0n && s.transport.outgoing === 0n && s.transport.incoming === 0n &&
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
  assert.ok(bundle?.snapshot.graph?.some);
  const directory = new URL('../../../tmp/fourcans-captures/', import.meta.url);
  await mkdir(directory, {recursive: true});
  await writeFile(new URL(`${filename}.json`, directory), JSON.stringify({...bundle.snapshot, history: bundle.history?.some,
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
    const result = await cells[i].submit(variant(kind), args(cells, i, cycle * selectedKinds.length + k, extra));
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
    assert.ok(result.tag === 'ok', `${receipt.kind} admission: ${JSON.stringify(result, json)}`);
    receipt.id = result.value;
    assert.ok((await status(cells[receipt.cell], receipt.kind, receipt.id))?.tag === 'Done', `${receipt.kind} did not succeed`);
  }
}
export function expectedCounts(cycles) {
  return {open: BigInt(cycles), reserve: BigInt(cycles * 2), deliver: BigInt(cycles * 2), close: BigInt(cycles * 3), audit: BigInt(cycles * 4)};
}
export function checkCounts(rows, cycles) {
  for (const row of rows) {
    assert.deepEqual(row.counts, expectedCounts(cycles));
    assert.equal(row.total, BigInt(cycles * 12));
    assert.equal(Principal.fromUint8Array(row.lastCaller.some).toText(), owner.toText());
    assert.equal(row.fingerprints, BigInt(cycles * 12));
  }
}
