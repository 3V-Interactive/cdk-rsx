import assert from 'node:assert/strict';
import {test} from 'node:test';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {certificationComplete, combinedTotals, measureMaintenanceTail, regionMaintenanceQuiet, storeReclamationPending} from './maintenance-tail.mjs';

const names = ['local', 'parallel', 'sequence', 'scheduled', 'child', 'fanout', 'relay'];
const regions = needs => Object.fromEntries(names.map(name => [name, {pending: true, needs_collection: needs}]));

test('certification requires the final committed index, never a valid older prefix', () => {
  assert.equal(certificationComplete([1725n, 0n], [1724n, null]), true);
  assert.equal(certificationComplete([1725n], [1710n]), false);
  assert.equal(certificationComplete([1725n], [null]), false);
  assert.throws(() => certificationComplete([1725n], [1725n]));
});

test('region boundary preserves lazy pending debt but requires all seven observed regions', () => {
  assert.equal(regionMaintenanceQuiet(null), true);
  assert.equal(regionMaintenanceQuiet([regions(false)]), true);
  assert.equal(regionMaintenanceQuiet([regions(true)]), false);
  assert.throws(() => regionMaintenanceQuiet([{local: {needs_collection: false, pending: false}}]));
});

test('combined costs add separate intervals and do not mutate primary metrics', () => {
  const primary = Object.freeze({rounds: 85, simulatedMillis: 51000, cyclesCharged: 1000,
    instructions: {total: 500n}});
  const tail = {rounds: 2, simulatedMillis: 1200, cyclesCharged: 40,
    instructions: {total: 7n}};
  const combined = combinedTotals(primary, tail);
  assert.equal(combined.rounds, 87);
  assert.equal(combined.cyclesCharged, 1040);
  assert.equal(combined.messageInstructions, null);
  assert.equal(combined.instructions, 507n);
  assert.equal(primary.rounds, 85);
  assert.equal(primary.instructions.total, 500n);
});

function mock({blocks = 0n, maintenanceRounds = 0, reclamationRounds = null, trap = false} = {}) {
  let ticks = 0, time = 1000, balance = 100000;
  const row = {admitted: 0n, rejected: 0n, total: blocks, fingerprints: blocks, counts: {},
    workflow: {admitted: 0n, succeeded: 0n, failedExecutions: 0n, entered: 0n, completed: 0n, failed: 0n, attempts: 0n},
    metrics: {processedRequests: 0n, processedNotifications: 0n, callFailures: 0n},
    pending: 0n, eventWaits: 0n,
    transport: {outgoing: 0n, incoming: 0n, completions: 0n, activeCalls: 0n},
    scheduler: {ready: 0n, immediateArmed: 0n}};
  const canisterId = Principal.anonymous();
  const cells = [{canisterId, actor: {
    state: async () => reclamationRounds === null ? row : {...row, reclaimPending: ticks < reclamationRounds},
    region_stats: async () => regions(ticks < maintenanceRounds),
    get_tip_certificate: async () => ({ok: null}),
    get_chain_info: async () => ({ok: {log_length: blocks}}),
  }}];
  const logsType = IDL.Record({canister_log_records: IDL.Vec(IDL.Record({
    idx: IDL.Nat64, timestamp_nanos: IDL.Nat64, content: IDL.Vec(IDL.Nat8),
  }))});
  const pic = {
    getTime: async () => time,
    getCyclesBalance: async () => balance,
    advanceTime: async millis => {time += millis},
    tick: async rounds => {assert.equal(rounds, 1); ticks++; balance -= 7},
    getControllers: async () => [canisterId],
    client: {queryCall: async () => ({body: new Uint8Array(IDL.encode([logsType], [{canister_log_records: trap
      ? [{idx: 0n, timestamp_nanos: 0n, content: [...new TextEncoder().encode('[TRAP] failure')]}] : []}]))})},
  };
  return {pic, cells, options: {primary: {perCanister: [row]}, balancesBefore: [balance], timeBefore: time}};
}

test('normal ticks discharge scheduled maintenance while retaining pending flags', async () => {
  const {pic, cells, options} = mock({maintenanceRounds: 2});
  const tail = await measureMaintenanceTail(pic, cells, {...options, regionStats: true});
  assert.equal(tail.finished, true);
  assert.equal(tail.rounds, 2);
  assert.equal(tail.simulatedMillis, 1200);
  assert.equal(tail.cyclesCharged, 14);
  assert.equal(tail.regionStatsBefore[0].fanout.needs_collection, true);
  assert.equal(tail.regionStatsAfter[0].fanout.needs_collection, false);
  assert.equal(tail.regionStatsAfter[0].fanout.pending, true);
  assert.equal(tail.messageInstructions, null);
});

test('uncertified committed work stops at the finite limit and cannot silently pass', async () => {
  const {pic, cells, options} = mock({blocks: 1n});
  const tail = await measureMaintenanceTail(pic, cells, {...options, maxRounds: 2});
  assert.equal(tail.finished, false);
  assert.match(tail.reason, /round limit/);
  assert.equal(tail.rounds, 2);
  assert.equal(tail.cyclesCharged, 14);
  assert.equal(tail.regionStatsBefore, null);
  assert.equal(tail.regionStatsAfter, null);
});

test('Store debt must drain even after business work and publication finish', async () => {
  const {pic, cells, options} = mock({reclamationRounds: 3});
  const tail = await measureMaintenanceTail(pic, cells, options);
  assert.equal(tail.finished, true);
  assert.equal(tail.rounds, 3);
  assert.deepEqual(tail.storeReclamationBefore, [true]);
  assert.deepEqual(tail.storeReclamationAfter, [false]);
  assert.equal(tail.cyclesCharged, 21);
  assert.equal(storeReclamationPending([{}]), null);
  assert.throws(() => storeReclamationPending([{reclaimPending: false}, {}]));
});

test('tail traps retain a failed tail receipt even when the stopping predicate passed', async () => {
  const {pic, cells, options} = mock({trap: true});
  await assert.rejects(measureMaintenanceTail(pic, cells, options), error => {
    assert.equal(error.maintenanceTail.finished, false);
    assert.equal(error.maintenanceTail.traps.length, 1);
    return true;
  });
});
