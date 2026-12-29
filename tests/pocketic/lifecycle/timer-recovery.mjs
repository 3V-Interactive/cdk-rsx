import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {test, after} from 'node:test';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {createSession, pocketIcSha256} from '../session.mjs';
import {createWireActor, encodeWireArgs, encodeWireInit} from '../wire-client.mjs';
import {verifyBuild} from '../verify-build.mjs';
import {readRawTrace} from '../native-memory-trace.mjs';

const [stem, binary, resultFile] = process.argv.slice(2);
const {manifest, manifestSha256} = await verifyBuild(`${stem}.manifest.json`);
assert.equal(manifest.package, 'async-probe-canister');
const iface = JSON.parse(await readFile(`${stem}.wire.json`, 'utf8'));
const wasm = gzipSync(await readFile(`${stem}.wasm`));
const arg = encodeWireInit(iface, []);
const observations = [];
const observe = (step, id, fields) => observations.push({step, source: id.toText(), ...fields});
const counts = values => values.map(Number);
const serverSha256 = resultFile && !process.env.RRT_PIC_SERVER_URL ? await pocketIcSha256(binary) : null;
const {pic, shutdown} = await createSession({binary, subnets: 1});
after(async () => {
  await shutdown();
  if (!resultFile) return;
  assert.equal(observations.length, 8, 'incomplete timer replay fixture');
  const report = {
    status: 'PASS', scope: 'starved one-shot and serial timer callback recovery',
    source_commit: manifest.commit, wasm_sha256: manifest.wasmSha256, manifestSha256,
    runner_sha256: createHash('sha256').update(await readFile(import.meta.filename)).digest('hex'),
    serverSha256, intervalMillis: interval, starvedRetryMillis: starvedRetry, observations,
  };
  await writeFile(resultFile, JSON.stringify(report, null, 2) + '\n', {flag: 'wx'});
});

const cycles = 100_000_000_000_000;
const topUp = 10_000_000_000_000;
const thresholdDays = 30;
const hour = 3_600_000;
const day = 24 * hour;
const interval = 1_000;
// The SDK waits this long after a dispatch it could not pay for.
const starvedRetry = 60_000;
const burn = 'timer_keep_liquid_cycles';
const executor = 'canister_update <cdk-rsx internal> timer_executor';
const isHook = row => row.api_type === 'global timer';
const isExecutor = row => row.function === executor;
const isReject = row => /reject callback/i.test(row.api_type);
const describe = rows => rows.map(row => `${row.api_type}/${row.function}`).join(', ');
const rejectedLog = /^\[cdk-rsx-timers\] timer call rejected, retrying \(code 2\): IC0207: .* out of cycles/;
const starvedLog = '[cdk-rsx-timers] unable to schedule timer: not enough liquid cycles';
const logsRequest = IDL.Record({canister_id: IDL.Principal});
const logsResponse = IDL.Record({canister_log_records: IDL.Vec(IDL.Record({
  idx: IDL.Nat64, timestamp_nanos: IDL.Nat64, content: IDL.Vec(IDL.Nat8),
}))});
const statusRequest = IDL.Record({canister_id: IDL.Principal});
const statusResponse = IDL.Record({
  module_hash: IDL.Opt(IDL.Vec(IDL.Nat8)),
  idle_cycles_burned_per_day: IDL.Nat,
});

async function install(settings = {}) {
  const id = await pic.createCanister({cycles, ...settings});
  await pic.installCode({canisterId: id, wasm, arg});
  return {id, actor: createWireActor({pic, canisterId: id, interface: iface})};
}

async function status(id) {
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), sender: Principal.anonymous(),
    effectivePrincipal: {canisterId: id}, method: 'canister_status',
    payload: new Uint8Array(IDL.encode([statusRequest], [{canister_id: id}])),
  });
  const {module_hash: [hash], idle_cycles_burned_per_day: dailyBurn} =
    IDL.decode([statusResponse], reply.body)[0];
  return {module: Buffer.from(hash).toString('hex'), dailyBurn};
}

async function advance(millis, rounds = 10) {
  // The IC clock moves in nanoseconds between PocketIC ticks. Its host API
  // takes milliseconds, so cross the deadline beyond any rounding error.
  if (millis > 0) await pic.advanceTime(millis + 1);
  for (let round = 0; round < rounds; round++) await pic.tick();
}

async function advanceTo(millis, rounds) {
  await advance(millis - await pic.getTime() + 1_000, rounds);
}

const traceBody = id => ({canister_id: Buffer.from(id.toUint8Array()).toString('base64')});
const startTrace = id => pic.client.post('/update/start_memory_access_tracing', traceBody(id));
const stopTrace = id => pic.client.post('/update/stop_memory_access_tracing', traceBody(id));
const executions = async id => (await readRawTrace(pic, id)).trace.executions;

// The management canister serves logs while the canister itself is frozen.
async function logs(id) {
  const reply = await pic.client.queryCall({
    canisterId: Principal.managementCanister(), sender: Principal.anonymous(),
    effectivePrincipal: {canisterId: id}, method: 'fetch_canister_logs',
    payload: new Uint8Array(IDL.encode([logsRequest], [{canister_id: id}])),
  });
  return IDL.decode([logsResponse], reply.body)[0].canister_log_records
    .map(row => new TextDecoder().decode(row.content));
}

const submitBurn = id => pic.client.submitCall({canisterId: id, method: burn,
  sender: Principal.anonymous(), payload: encodeWireArgs(iface, burn, [0n])});

// Call with the first deadline already due and tracing started. The hook runs
// before the ingress burn and its self-calls after it, so every accepted
// self-call is rejected before the private executor. The reject callbacks
// refund enough to resend some of them. `wipe` burns those refunds in the
// next round, when the replica gives ingress its turn before the hook.
async function rejectDueTimers(id, timers, wipe) {
  await submitBurn(id);
  await pic.tick();
  const rows = await executions(id);
  const hook = rows.findIndex(isHook);
  const drop = rows.findIndex(row => row.function === `canister_update ${burn}`);
  assert.ok(hook >= 0 && drop > hook && rows.findIndex(isReject) > drop,
    `expected global wake, balance drop, rejection in that order: ${describe(rows)}`);
  assert.equal(rows.filter(isReject).length, timers, describe(rows));
  if (wipe) await submitBurn(id);
  await advance(0);
  const settled = await executions(id);
  assert.ok(!settled.some(isExecutor), `no timer may enter the private executor: ${describe(settled)}`);
  assert.equal(settled.filter(isReject).length, timers, describe(settled));
  // Each rejection was an out-of-cycles rejection of the SDK's timer request.
  assert.equal((await logs(id)).filter(line => rejectedLog.test(line)).length, timers);
  return settled;
}

const balances = {computeAllocation: 1, freezingThreshold: thresholdDays * 86_400};

test('timers already due while frozen resume on top-up alone', async () => {
  const {id, actor} = await install(balances);
  const period = 24 * hour;
  await actor.timer_once(BigInt(period));
  await actor.timer_periodic(BigInt(period));
  const initial = await status(id);
  await actor.timer_keep_liquid_cycles(0n);
  // Allocation charges are applied periodically, even when time has advanced.
  await advance(period / 2, 150);
  const balance = BigInt(await pic.getCyclesBalance(id));
  const reserve = initial.dailyBurn * BigInt(thresholdDays);
  assert.ok(balance < reserve, `expected a frozen balance, got ${balance} with reserve ${reserve}`);
  await assert.rejects(() => actor.timer_counts(), /frozen/i);
  await startTrace(id);
  await advance(period / 2 + 1_000);
  assert.deepEqual(await executions(id), [], 'a frozen canister must not enter Wasm at its deadline');
  await stopTrace(id);
  await pic.addCycles(id, topUp);
  await advance(0);
  assert.deepEqual(await actor.timer_counts(), [1n, 1n, 1n, 0n, 0n]);
  await advance(period);
  assert.deepEqual(await actor.timer_counts(), [1n, 2n, 2n, 0n, 0n]);
  assert.equal((await status(id)).module, initial.module);
  await pic.stopCanister({canisterId: id});
});

test('self-calls rejected after physical dispatch retry without duplicating periodic schedules', async () => {
  const {id, actor} = await install(balances);
  await actor.timer_once(BigInt(hour));
  await actor.timer_periodic(BigInt(hour));
  const registered = await pic.getTime();
  await startTrace(id);
  await pic.advanceTime(hour + 1);
  await submitBurn(id);
  await pic.tick();
  const rows = await executions(id);
  const wake = rows.findIndex(isHook);
  const drop = rows.findIndex(row => row.function === `canister_update ${burn}`);
  const reject = rows.findIndex(isReject);
  assert.ok(wake >= 0 && drop > wake && reject > drop,
    `expected global wake, balance drop, rejection in that order: ${describe(rows)}`);
  assert.ok(!rows.some(isExecutor), `no executor entry may precede the rejection: ${describe(rows)}`);
  assert.equal(rows.filter(isReject).length, 3);
  assert.equal((await logs(id)).filter(line => rejectedLog.test(line)).length, 3);
  await stopTrace(id);
  // The refunds pay for some retries. The rest wait for the deposit.
  await pic.addCycles(id, topUp);
  await advance(starvedRetry);
  assert.deepEqual(await actor.timer_counts(), [1n, 1n, 1n, 0n, 0n]);
  await advanceTo(registered + 2 * hour);
  assert.deepEqual(await actor.timer_counts(), [1n, 2n, 2n, 0n, 0n]);
  await advanceTo(registered + 3 * hour);
  assert.deepEqual(await actor.timer_counts(), [1n, 3n, 3n, 0n, 0n]);
  await pic.stopCanister({canisterId: id});
});

for (const mixed of [false, true]) {
  const timers = mixed ? 3 : 1;
  const due = mixed ? [1n, 1n, 1n, 0n, 0n] : [1n, 0n, 0n, 0n, 0n];
  const tick = mixed ? 1n : 0n;
  const name = mixed ? 'a one-shot and both interval timers' : 'a lone one-shot';
  test(`${name} rejected for cycles, then frozen by idle charges, run on top-up alone`, async () => {
    const {id, actor} = await install(balances);
    await actor.timer_once(BigInt(day));
    if (mixed) await actor.timer_periodic(BigInt(day));
    const registered = await pic.getTime();
    const initial = await status(id);
    const reserve = initial.dailyBurn * BigInt(thresholdDays);
    await startTrace(id);
    // Let the replica charge for the elapsed day while the canister is funded.
    await advance(day - starvedRetry, 150);
    assert.deepEqual(await executions(id), [], 'nothing may run before the first deadline');

    await pic.advanceTime(starvedRetry + 1);
    const settled = await rejectDueTimers(id, timers, mixed);
    // Alone, the one-shot's refund lets the hook run and decline once. The
    // mixed case burns the refunds, so the hook cannot prepay at all.
    assert.equal(settled.filter(isHook).length, mixed ? 1 : 2, describe(settled));
    assert.deepEqual((await logs(id)).filter(line => !rejectedLog.test(line)), mixed ? [] : [starvedLog]);
    assert.deepEqual(await actor.timer_counts(), [0n, 0n, 0n, 0n, 0n]);
    const starved = BigInt(await pic.getCyclesBalance(id));
    assert.ok(starved > reserve, `the rejection must precede the freeze: ${starved} with reserve ${reserve}`);

    // Idle charges alone take the balance below the reserve.
    await advance(12 * hour, 150);
    const frozen = BigInt(await pic.getCyclesBalance(id));
    assert.ok(frozen > 0n && frozen < reserve, `expected a frozen balance, got ${frozen} with reserve ${reserve}`);
    await assert.rejects(() => actor.timer_counts(), /frozen/i);
    assert.ok(await pic.getTime() < registered + 2 * day, 'the next regular deadline must still be ahead');
    const before = await executions(id);
    assert.ok(!before.some(isExecutor), `no timer may run before the deposit: ${describe(before)}`);
    assert.equal(before.filter(isReject).length, timers);

    // Only the deposit, simulated time and read-only calls from here on. A
    // hook that declined just before the freeze is due within its retry delay.
    await pic.addCycles(id, topUp);
    await advance(starvedRetry);
    assert.deepEqual(await actor.timer_counts(), due);
    assert.equal((await executions(id)).slice(before.length).filter(isExecutor).length, timers);
    await stopTrace(id);
    assert.equal((await status(id)).module, initial.module);
    for (const deadline of [2n, 3n]) {
      await advanceTo(registered + Number(deadline) * day);
      assert.deepEqual(await actor.timer_counts(), [1n, tick * deadline, tick * deadline, 0n, 0n]);
    }
    await pic.stopCanister({canisterId: id});
  });
}

test('a rejected timer canceled before its retry runs stays gone while its sibling runs', async () => {
  const {id, actor} = await install(balances);
  await actor.timer_once(BigInt(day));
  await actor.timer_periodic(BigInt(day));
  const registered = await pic.getTime();
  await advance(day - starvedRetry, 150);
  await startTrace(id);
  await pic.advanceTime(starvedRetry + 1);
  const before = await rejectDueTimers(id, 3, true);

  // The funded hook redispatches all three retries. The cancellation then
  // runs ahead of their self-calls in the same round.
  await pic.addCycles(id, topUp);
  await pic.advanceTime(starvedRetry + 1);
  const cancel = 'timer_cancel_saved';
  await pic.client.submitCall({canisterId: id, method: cancel, sender: Principal.anonymous(),
    payload: encodeWireArgs(iface, cancel, [])});
  await advance(0);
  const rows = (await executions(id)).slice(before.length);
  const wake = rows.findIndex(isHook);
  const canceled = rows.findIndex(row => row.function === `canister_update ${cancel}`);
  const run = rows.findIndex(isExecutor);
  assert.ok(wake >= 0 && canceled > wake && run > canceled,
    `expected redispatch, cancellation, executor in that order: ${describe(rows)}`);
  assert.equal(rows.filter(isExecutor).length, 3);
  await stopTrace(id);
  assert.deepEqual(await actor.timer_counts(), [0n, 0n, 1n, 0n, 0n]);
  // The canceled interval's queued successor must not fire either.
  await advanceTo(registered + 2 * day);
  assert.deepEqual(await actor.timer_counts(), [0n, 0n, 2n, 0n, 0n]);
  await pic.stopCanister({canisterId: id});
});

test('a due timer that cannot dispatch backs off and retains its one-shot across top-up', async () => {
  const {id, actor} = await install(balances);
  await actor.timer_once(BigInt(interval));
  // Leave a small amount above the hook's prepayment on the pinned application
  // subnet. It can enter the hook, but lacks the cycles for its self-call.
  await actor.timer_keep_liquid_cycles(100_000_000n);
  await startTrace(id);
  await advance(interval);
  let rows = await executions(id);
  assert.ok(rows.every(isHook), `a declined enqueue must have no timer executor or callback: ${describe(rows)}`);
  assert.equal(rows.length, 1, 'the hook must not run again in every round while it cannot dispatch');
  const declined = step => observe(step, id, {
    hooks: rows.filter(isHook).length, executors: rows.filter(isExecutor).length,
    rejects: rows.filter(isReject).length,
  });
  declined('declined');
  // Each later attempt waits for the retry delay and stays out of the log.
  await advance(starvedRetry);
  rows = await executions(id);
  assert.ok(rows.every(isHook) && rows.length === 2, `expected one retry of the hook: ${describe(rows)}`);
  declined('declinedAgain');
  const lines = await logs(id);
  assert.deepEqual(lines, [starvedLog], 'the SDK liquid-balance gate declines before call_perform');
  await pic.addCycles(id, topUp);
  await advance(0);
  const funded = await actor.timer_counts();
  assert.equal(funded[0], 0n, 'a deposit cannot run Wasm before the retry is due');
  observe('funded', id, {counts: counts(funded)});
  await advance(starvedRetry);
  await stopTrace(id);
  const fired = await actor.timer_counts();
  assert.equal(fired[0], 1n);
  observe('fired', id, {counts: counts(fired)});
  await advance(interval);
  const quiet = await actor.timer_counts();
  assert.equal(quiet[0], 1n);
  observe('quiet', id, {counts: counts(quiet)});
});

test('ordinary stop and start keep the pending one-shot and interval timers', async () => {
  const {id, actor} = await install();
  await actor.timer_once(BigInt(interval));
  await actor.timer_periodic(BigInt(interval));
  await pic.stopCanister({canisterId: id});
  await advance(interval + 1);
  await assert.rejects(() => actor.echo(1n), /stopped/i);
  await pic.startCanister({canisterId: id});
  await advance(0);
  assert.deepEqual(await actor.timer_counts(), [1n, 1n, 1n, 0n, 0n]);
  await advance(interval);
  assert.deepEqual(await actor.timer_counts(), [1n, 2n, 2n, 0n, 0n]);
  await pic.stopCanister({canisterId: id});
});

test('registering later work revives a retained deadline after loss of the physical wake', async () => {
  const {id, actor} = await install();
  await actor.timer_once(BigInt(interval));
  assert.ok(await actor.timer_disarm() > 0n);
  await advance(interval + 1);
  assert.equal((await actor.timer_counts())[0], 0n);
  await pic.addCycles(id, topUp);
  await advance(interval);
  assert.equal((await actor.timer_counts())[0], 0n, 'a deposit cannot run Wasm without a wake');
  await actor.timer_once(BigInt(interval));
  await advance(0);
  assert.equal((await actor.timer_counts())[0], 1n, 'the original deadline must fire before the newly registered one');
  await advance(interval);
  assert.equal((await actor.timer_counts())[0], 2n);
});

test('serial timers resume their own cadence after a real callback trap', async () => {
  const {id, actor} = await install();
  const peer = await install();
  await actor.timer_serial_with_trap_after_await(peer.id, BigInt(interval));
  const checkSerial = async (step, expected) => {
    const values = await actor.timer_counts();
    assert.deepEqual(values.slice(3), expected);
    observe(step, id, {peer: peer.id.toText(), counts: counts(values)});
  };
  await advance(interval);
  await checkSerial('serialTrap', [1n, 0n]);
  await actor.timer_allow_completion();
  await advance(interval);
  await checkSerial('serialResume', [2n, 1n]);
  await advance(interval);
  await checkSerial('serialNext', [3n, 2n]);
  await pic.stopCanister({canisterId: id});
});

test('after top-up, the global timer commits dispatch before application work is polled', async () => {
  const {id, actor} = await install(balances);
  const period = 24 * hour;
  await actor.timer_once(BigInt(period));
  await actor.timer_queue_migratory_work();
  assert.equal(await actor.timer_migratory_argument_bytes(), 0n);
  await advance(period / 2, 150);
  await assert.rejects(() => actor.timer_counts(), /frozen/i);
  await startTrace(id);
  await advance(period / 2 + 1_000);
  await pic.addCycles(id, topUp);
  await advance(0);
  const wake = (await executions(id)).find(isHook);
  assert.ok(wake, 'the IC must execute the global timer');
  assert.notEqual(wake.outcome, 'error', 'the global timer must commit its dispatch');
  assert.equal((await actor.timer_counts())[0], 1n);
  assert.ok(await actor.timer_migratory_argument_bytes() > 0n);
  await advance(interval);
  assert.equal((await actor.timer_counts())[0], 1n);
});

test('one-shots dispatched across stop and restart run exactly once', async () => {
  const {id, actor} = await install();
  const total = 24;
  await actor.timer_batch(BigInt(hour), total);
  await startTrace(id);
  await advance(hour, 1);
  await pic.stopCanister({canisterId: id});
  const rows = await executions(id);
  await stopTrace(id);
  assert.ok(rows.some(isHook) && rows.some(isReject), 'stop must interrupt a dispatched batch');
  await pic.startCanister({canisterId: id});
  await advance(0, 50);
  assert.equal((await actor.timer_counts())[0], BigInt(total));
  await advance(hour);
  assert.equal((await actor.timer_counts())[0], BigInt(total));
  await pic.stopCanister({canisterId: id});
});
