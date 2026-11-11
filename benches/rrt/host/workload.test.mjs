import assert from 'node:assert/strict';
import {test} from 'node:test';
import {isDeepStrictEqual} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {assertReactorUnauthorized} from '../../../tests/pocketic/reactor-wire.mjs';
import {getBlocks, relayMemos} from '../support/rechain-client.mjs';
import {group, options, states, args, status, snapshot, capture, drive, drained, enqueueMix, checkReceipts, checkCounts,
  owner, upgrade, withPocketIc, kinds, heavyKinds, variant, some, expectVariant} from './support.mjs';
import {load, expectedWork} from './load.mjs';

// Leave room for slow host operations and session cleanup on PR workers.
const check = withPocketIc(test, options(false), 600_000);
// Cold four-subnet Wasm compilation on two-core PR workers needs a larger
// wall-clock deadline; the workload, virtual clock and assertions stay fixed.
const cross = withPocketIc(test, options(true), 900_000);

async function enableTracing(cells, selectedKinds) {
  for (const cell of cells) for (const kind of selectedKinds) {
    assert.equal(await cell.actor.setWorkflowTracing(variant(kind), true), true);
  }
}

function checkCompletedTrace(report, count) {
  const execution = report.snapshot.execution, events = report.history.some.events;
  assert.equal(execution.status.tag, 'Succeeded');
  assert.equal(execution.visitsTruncated, false);
  assert.deepEqual(execution.current, []);
  assert.deepEqual(execution.progress, [], 'Compact traces retain no historical step mapping');
  assert.equal(execution.visits.length, count);
  assert.equal(new Set(execution.visits.map(visit => visit.id)).size, count);
  for (const visit of execution.visits) {
    assert.equal(visit.status.tag, 'Completed');
    assert.equal(visit.nodeId, null);
    const entered = events.find(event => event.sequence === visit.id);
    assert.equal(entered?.kind.tag, 'Entered');
    assert.deepEqual(visit.key, entered.key.some);
  }
}

check('workflow tracing is off by default and only the owner can enable selected workflows', async pic => {
  const cells = await group(pic), cell = cells[0];
  const first = expectVariant(await cell.actor.start(variant('Local'), args(cells, 0, 990)), 'ok');
  await drive(pic, cells);
  const original = await snapshot(cell, 'Local', first);
  assert.deepEqual(original.snapshot.execution.tracing, variant('Off'));
  assert.deepEqual(original.snapshot.execution.visits, []);
  assert.ok(original.snapshot.graph !== null);
  assert.ok(original.status.some.tag === 'Done');
  cell.actor.setPrincipal(Principal.anonymous());
  assert.equal(await cell.actor.setWorkflowTracing(variant('Local'), true), false);
  cell.actor.setPrincipal(owner);
  const unauthorized = expectVariant(await cell.actor.start(variant('Local'), args(cells, 0, 993)), 'ok');
  await drive(pic, cells);
  assert.deepEqual((await snapshot(cell, 'Local', unauthorized)).snapshot.execution.tracing, variant('Off'));
  await enableTracing([cell], ['Local']);
  const second = expectVariant(await cell.actor.start(variant('Local'), args(cells, 0, 991)), 'ok');
  await drive(pic, cells);
  const traced = await snapshot(cell, 'Local', second);
  assert.ok(traced.snapshot.execution.tracing.tag === 'On');
  assert.equal(traced.snapshot.execution.visits.length, 3);
  assert.deepEqual((await snapshot(cell, 'Local', first)).snapshot.execution.tracing, variant('Off'));
  assert.equal(await cell.actor.setWorkflowTracing(variant('Local'), false), true);
  const third = expectVariant(await cell.actor.start(variant('Local'), args(cells, 0, 992)), 'ok');
  await drive(pic, cells);
  assert.deepEqual((await snapshot(cell, 'Local', third)).snapshot.execution.tracing, variant('Off'));
  const metrics = (await cell.actor.state()).workflow;
  assert.equal(metrics.entered, 12n);
  assert.equal(metrics.completed, 12n);
  assert.equal(metrics.succeeded, 4n);
});

check('heavy graphs join twelve selector replies into one block and preserve the eight-hop block order', async pic => {
  const cells = await group(pic);
  await enableTracing([cells[0]], ['Fanout']);
  for (let i = 1; i < cells.length; i++) await cells[i].actor.start(variant('Local'), args(cells, i, 800));
  await drive(pic, cells);
  const fanout = expectVariant(await cells[0].actor.start(variant('Fanout'), args(cells, 0, 900)), 'ok');
  let {rows} = await drive(pic, cells);
  assert.deepEqual(rows.map(r => r.counts.audit), [0n, 1n, 1n, 1n]);
  assert.deepEqual(rows.map(r => r.counts.close), [1n, 0n, 0n, 0n]);
  assert.equal(rows[0].workflow.completed, 39n);
  assert.equal(rows.reduce((n, r) => n + r.metrics.processedRequests, 0n), 12n);
  const fanoutResult = expectVariant(await status(cells[0], 'Fanout', fanout), 'Done');
  assert.equal(fanoutResult.blocks.length, 1);
  assert.equal(fanoutResult.observations, 12n);
  assert.equal(fanoutResult.observedTotal, 24n);
  const parallel = await snapshot(cells[0], 'Fanout', fanout);
  const calls = parallel.snapshot.graph.some.states.filter(n => /^Call\d+$/.test(n.stableId));
  assert.equal(calls.length, 12);
  checkCompletedTrace(parallel, 39);

  const relay = expectVariant(await cells[0].actor.start(variant('Relay'), args(cells, 0, 901)), 'ok');
  ({rows} = await drive(pic, cells));
  assert.deepEqual(rows.map(r => r.counts.audit), [3n, 3n, 3n, 2n]);
  assert.equal(rows[0].workflow.completed, 53n);
  assert.equal(rows.reduce((n, r) => n + r.metrics.processedRequests, 0n), 17n);
  const result = expectVariant(await status(cells[0], 'Relay', relay), 'Done');
  assert.equal(result.blocks.length, 8);
  const relayBlocks = [];
  for (const [hop, cell] of [0, 1, 0, 2, 0, 3, 2, 1].entries()) {
    const block = (await getBlocks(cells[cell].actor, [{start: result.blocks[hop], length: 1n}])).blocks[0];
    assert.equal(block.id, result.blocks[hop]);
    relayBlocks.push(block.block);
  }
  const memos = relayMemos(relayBlocks);
  assert.equal(memos.length, result.blocks.length);
  for (const [hop, memo] of memos.entries()) {
    assert.equal(memo.workflow, 'relay');
    assert.equal(memo.hop, hop);
    assert.equal(memo.run, 1);
    assert.equal(memo.job, 901);
  }
  assert.ok(rows.every(r => r.workflow.failedExecutions === 0n && r.metrics.callFailures === 0n));
});

check('heavy mixes count received endpoint deliveries, graph visits and permanent blocks independently', async pic => {
  const cells = await group(pic);
  const run = await load(pic, cells, {cyclesPerRound: 1, arrivalRounds: 3, roundMillis: 600, selectedKinds: heavyKinds});
  const expected = expectedWork(run.receipts, cells.length);
  assert.equal(expected.rejected, 0);
  for (const [i, row] of run.rows.entries()) {
    assert.deepEqual(row.counts, expected.cells[i].counts);
    assert.equal(row.workflow.completed, expected.cells[i].steps);
    assert.equal(row.workflow.succeeded, expected.cells[i].workflows);
  }
  assert.equal(run.rows.reduce((n, r) => n + r.total, 0n), 276n);
  assert.equal(run.rows.reduce((n, r) => n + r.workflow.completed, 0n), 5940n);
  assert.equal(run.rows.reduce((n, r) => n + r.metrics.processedRequests + r.metrics.processedNotifications, 0n), 1800n);
  assert.ok(run.rows.every(drained));
});

check('sixteen cells keep exactly 1000 ingress/s across partial weighted mixes', async pic => {
  const cells = await group(pic, {canisters: 16});
  const offered = [];
  const run = await load(pic, cells, {ingressPerRound: 600, arrivalRounds: 2, roundMillis: 600, selectedKinds: heavyKinds,
    onRound: (_rows, round, submitted) => {if (round <= 2) offered.push(submitted)}});
  assert.deepEqual(offered, [600, 1200]);
  assert.equal(run.receipts.length, 1200);
  const expected = expectedWork(run.receipts, cells.length);
  assert.equal(expected.rejected, 0);
  for (const [i, row] of run.rows.entries()) {
    assert.equal(row.admitted, 75n);
    assert.deepEqual(row.counts, expected.cells[i].counts);
    assert.equal(row.workflow.completed, expected.cells[i].steps);
    assert.equal(row.workflow.succeeded, expected.cells[i].workflows);
  }
  assert.equal(run.rows.reduce((n, r) => n + r.total, 0n), 1840n);
  assert.equal(run.rows.reduce((n, r) => n + r.workflow.completed, 0n), 39600n);
  assert.equal(run.rows.reduce((n, r) => n + r.metrics.processedRequests + r.metrics.processedNotifications, 0n), 12000n);
  assert.ok(run.rows.every(drained));
});

check('four cells run five generated graphs, all five actions, typed joins and block-event children on one channel', async pic => {
  const cells = await group(pic);
  await enableTracing(cells, kinds);
  for (const cell of cells) assert.equal(expectVariant(await cell.actor.takt_inspect(variant('Catalog')), 'Catalog').length, 7);
  const receipts = await enqueueMix(pic, cells, 3);
  const {rows} = await drive(pic, cells, rows => rows.every(s => s.admitted === 15n && drained(s)));
  checkCounts(rows, 3);
  assert.equal(rows.reduce((n, row) => n + row.workflow.completed, 0n), 360n);
  assert.ok(rows.every(row => row.workflow.entered === row.workflow.completed && row.workflow.failed === 0n));
  await checkReceipts(cells, receipts);
  const sum = field => rows.reduce((n, r) => n + r.metrics[field], 0n);
  assert.equal(sum('sentRequests'), 48n);
  assert.equal(sum('sentResults'), 48n);
  assert.equal(sum('sentNotifications'), 12n);
  assert.equal(sum('sentEvents'), 12n);
  assert.equal(sum('sentBatches'), sum('receivedBatches'));
  assert.equal(sum('sentBatches'), sum('acknowledgements'));
  assert.equal(sum('callFailures'), 0n);
  assert.ok(sum('sentBatches') < 120n, 'Should pack multiple wire items into some calls');
  assert.ok(rows.some(r => r.transport.peakActiveCalls >= 2n), 'Independent peers must overlap');
  for (const kind of kinds) {
    const r = receipts.find(x => x.cell === 0 && x.kind === kind);
    const report = await capture(cells[0], kind, r.id, kind.toLowerCase() + '-completed');
    checkCompletedTrace(report, {Local: 3, Parallel: 9, Sequence: 5, Scheduled: 4, Child: 5}[kind]);
    if (kind === 'Parallel') {
      const calls = report.snapshot.graph.some.states.filter(n => ['Reserve', 'Deliver'].includes(n.stableId));
      assert.equal(calls.length, 2);
    }
  }
  // Business completion may precede Rechain's coalesced tip publication by
  // one second. Observe the final certified block before testing idle work.
  async function certifiedTips() {
    return Promise.all(cells.map(async cell => {
      const result = await cell.actor.get_tip_certificate(some(0));
      assert.ok('ok' in result && result.ok !== null);
      const tip = result.ok.some.tips.find(item => item.chain === 0)?.tip;
      assert.equal(tip?.tag, 'Tip');
      return tip.value.index;
    }));
  }
  const expectedTips = rows.map(r => r.total - 1n);
  let tips = await certifiedTips();
  if (tips.some((tip, i) => tip !== expectedTips[i])) {
    await pic.advanceTime(1000); await pic.tick(8);
    tips = await certifiedTips();
  }
  assert.deepEqual(tips, expectedTips, 'Every final block must be certified before measuring idle scheduling');
  const quiet = await states(cells);
  assert.ok(quiet.every(drained));
  // Only retained-result and idempotency expiry deadlines now remain. Check
  // all scheduler counters and alarms, including empty turns and timer arms.
  const before = quiet.map(r => r.scheduler);
  for (let interval = 0; interval < 2; interval++) {
    await pic.advanceTime(5000); await pic.tick(8);
    const after = await states(cells);
    assert.ok(after.every(drained));
    assert.deepEqual(after.map(r => r.scheduler), before);
  }
});

check('continuous ingress arrives every 600 ms round, keeps unique commands and measures graph steps independently', async pic => {
  const cells = await group(pic);
  const initial = await states(cells);
  const before = await pic.getTime();
  const run = await load(pic, cells, {cyclesPerRound: 1, arrivalRounds: 6, roundMillis: 600});
  assert.equal(await pic.getTime() - before, run.rounds * 600);
  const expected = expectedWork(run.receipts, cells.length);
  assert.equal(run.receipts.length, 120);
  assert.equal(expected.rejected, 0);
  for (let i = 0; i < cells.length; i++) {
    assert.deepEqual(run.rows[i].counts, expected.cells[i].counts);
    assert.equal(run.rows[i].workflow.completed, expected.cells[i].steps);
    assert.equal(run.rows[i].workflow.succeeded, expected.cells[i].workflows);
    assert.equal(run.rows[i].fingerprints, 72n);
    if (initial[i].rts) assert.ok(run.rows[i].rts.lifetimeInstructions > initial[i].rts.lifetimeInstructions);
    else assert.equal(run.rows[i].rts, undefined, 'Rust does not invent Motoko RTS counters');
  }
  if (initial.every(row => row.rts)) assert.deepEqual((await states(cells)).map(row => row.rts.lifetimeInstructions),
    run.rows.map(row => row.rts.lifetimeInstructions), 'Read-only telemetry must not add to persisted instruction accounting');
  for (let i = 0; i < 6; i++) assert.equal(run.samples[i].rows.reduce((n, row) =>
    n + row.admitted + row.rejected + (row.queuedRequests ?? 0n), 0n), BigInt((i + 1) * 20));
  assert.ok(run.samples[5].rows.some(row => row.pending > 0n), 'Finish feeding before draining the outstanding work');
});

check('eight cells execute every graph and keep blocks locally while calls cross the full group', async pic => {
  const cells = await group(pic, {canisters: 8});
  for (const cell of cells) assert.equal(expectVariant(await cell.actor.takt_inspect(variant('Catalog')), 'Catalog').length, 7);
  const before = await pic.getTime();
  const run = await load(pic, cells, {cyclesPerRound: 1, arrivalRounds: 2, roundMillis: 600});
  assert.equal(await pic.getTime() - before, run.rounds * 600);
  assert.equal(run.receipts.length, 80);
  const expected = expectedWork(run.receipts, cells.length);
  assert.equal(expected.rejected, 0);
  checkCounts(run.rows, 2);
  for (const [i, row] of run.rows.entries()) {
    assert.deepEqual(row.counts, expected.cells[i].counts);
    assert.equal(row.workflow.succeeded, 12n);
    assert.equal(row.workflow.completed, 60n);
    assert.equal(row.workflow.failedExecutions, 0n);
    assert.equal((await cells[i].actor.get_chain_info({from: null}, null)).ok.log_length, 24n);
  }
  await checkReceipts(cells, run.receipts);

  // A non-symmetric probe prevents two disconnected groups of four from
  // accidentally passing the balanced workload's per-cell totals.
  const parallel = expectVariant(await cells[3].actor.start(variant('Parallel'), args(cells, 3, 100)), 'ok');
  const child = expectVariant(await cells[3].actor.start(variant('Child'), args(cells, 3, 101)), 'ok');
  const {rows} = await drive(pic, cells);
  assert.equal((await status(cells[3], 'Parallel', parallel)).tag, 'Done');
  assert.equal((await status(cells[3], 'Child', child)).tag, 'Done');
  for (const [i, row] of rows.entries()) {
    const counts = {...run.rows[i].counts};
    if (i === 3) counts.close += 2n;
    if (i === 4) counts.reserve++;
    if (i === 5) counts.deliver++;
    if (i === 6) counts.audit++;
    assert.deepEqual(row.counts, counts);
    assert.equal(Principal.fromUint8Array(row.lastCaller.some).toText(), owner.toText());
    assert.equal(row.metrics.callFailures, 0n);
    assert.equal(row.metrics.sentBatches, row.metrics.acknowledgements);
    assert.equal((await cells[i].actor.get_chain_info({from: null}, null)).ok.log_length, row.total);
  }
});

cross('the same graphs work across four application subnets and preserve the originating user at the child', async pic => {
  const cells = await group(pic, {crossSubnet: true});
  const receipts = await enqueueMix(pic, cells, 1);
  const {rows} = await drive(pic, cells, rows => rows.every(s => s.admitted === 5n && drained(s)));
  checkCounts(rows, 1);
  await checkReceipts(cells, receipts);
  const parent = receipts.find(x => x.cell === 0 && x.kind === 'Child');
  await capture(cells[0], 'Child', parent.id, 'cross-subnet-child');
});

check('stopping a child peer preserves fairness; pending KEEP is rejected and drained KEEP preserves the completed wait', async pic => {
  const cells = await group(pic);
  await enableTracing([cells[0]], ['Child']);
  const [a, , , d] = cells;
  const id = expectVariant(await a.actor.start(variant('Child'), args(cells, 0, 42, {delayMillis: 20000n})), 'ok');
  await drive(pic, cells, rows => rows[3].pending === 1n && rows[0].eventWaits === 1n && rows.every(r => r.transport.activeCalls === 0n));
  const saved = await snapshot(a, 'Child', id);
  const wait = saved.snapshot.execution.current.find(v => v.nodeId?.some === saved.snapshot.graph.some.states.find(n => n.stableId === 'AwaitBlock').id);
  assert.ok(wait.status.tag === 'Waiting');
  await capture(a, 'Child', id, 'child-waiting');
  await pic.stopCanister({canisterId: d.canisterId});
  // Parallel uses B/C; D being offline must not create head-of-line blocking.
  const other = expectVariant(await a.actor.start(variant('Parallel'), args(cells, 0, 43)), 'ok');
  await drive(pic, cells.slice(0, 3), rows => rows[0].counts.close === 1n && rows[0].pending === 1n && rows.every(r => r.transport.activeCalls === 0n));
  assert.equal((await status(a, 'Parallel', other)).tag, 'Done');
  await assert.rejects(upgrade(pic, a), /root drain gate:.*typed-root KEEP requires full business and transport drain/);
  const rejected = await snapshot(a, 'Child', id);
  const preserved = rejected.snapshot.execution.current.find(v => isDeepStrictEqual(v.key, wait.key));
  assert.deepEqual(preserved, wait, 'Rejected KEEP preserves the exact waiting identity and deadline');
  assert.equal((await a.actor.state()).eventWaits, 1n);
  await pic.startCanister({canisterId: d.canisterId});
  await pic.advanceTime(20_000);
  await drive(pic, cells);
  const finished = await snapshot(a, 'Child', id);
  assert.ok(finished.status.some.tag === 'Done');
  const resumed = finished.snapshot.execution.visits.find(v => isDeepStrictEqual(v.key, wait.key));
  assert.ok(resumed, 'The completed wait retains its durable identity');
  assert.ok(resumed.status.tag === 'Completed');
  assert.deepEqual(resumed.key, wait.key);
  assert.equal((await d.actor.state()).counts.audit, 1n);
  await upgrade(pic, a);
  await upgrade(pic, d);
  const kept = await capture(a, 'Child', id, 'child-drained-keep');
  assert.deepEqual(kept.status, finished.status);
  assert.deepEqual(kept.snapshot.execution.visits, finished.snapshot.execution.visits);
  assert.equal((await d.actor.state()).counts.audit, 1n);
  assert.equal((await a.actor.state()).counts.close, 2n);
});

check('definitive participant rejection follows the graph catch; even scheduled work takes its remote choice', async pic => {
  const cells = await group(pic);
  const rejected = expectVariant(await cells[0].actor.start(variant('Sequence'), args(cells, 0, 51, {units: 0n})), 'ok');
  const selected = expectVariant(await cells[2].actor.start(variant('Scheduled'), args(cells, 2, 52, {units: 2n})), 'ok');
  await drive(pic, cells);
  assert.equal((await status(cells[0], 'Sequence', rejected)).tag, 'Failed');
  assert.equal((await status(cells[2], 'Scheduled', selected)).tag, 'Done');
  assert.equal((await cells[1].actor.state()).total, 0n);
  assert.equal((await cells[2].actor.state()).counts.audit, 1n);
  assert.equal((await cells[3].actor.state()).counts.audit, 1n);
  await capture(cells[0], 'Sequence', rejected, 'sequence-rejected');
  await capture(cells[2], 'Scheduled', selected, 'scheduled-remote');
  cells[0].actor.setPrincipal(Principal.anonymous());
  assert.equal(await cells[0].actor.addPeer(Principal.anonymous()), false);
  await assertReactorUnauthorized(pic, cells[0].canisterId, Principal.anonymous());
  assert.equal(await status(cells[0], 'Child', 0n), undefined);
});

check('a reduced soft instruction budget yields without losing parallel, child or reducer work', async pic => {
  // Keep this workload above the yield threshold with compiler-accelerated maps and codecs.
  const cells = await group(pic, {budget: 1_000_000n});
  const receipts = await enqueueMix(pic, cells, 2);
  const {rows} = await drive(pic, cells, rows => rows.every(s => s.admitted === 10n && drained(s)), {roundMillis: 100});
  checkCounts(rows, 2);
  assert.ok(rows.some(r => r.scheduler.instructionYields > 0n));
  assert.ok(rows.every(r => r.scheduler.callbackUnits === 0n && r.scheduler.permits === 0n));
  await checkReceipts(cells, receipts);
});

check('business retries reuse the exact saved request; only the successful dispatch creates a block', async pic => {
  const cells = await group(pic);
  await enableTracing([cells[0]], ['Sequence']);
  assert.equal(await cells[1].actor.test_reject_next(2n), true);
  const id = expectVariant(await cells[0].actor.start(variant('Sequence'), args(cells, 0, 75)), 'ok');
  await drive(pic, cells, undefined, {roundMillis: 100});
  const report = await capture(cells[0], 'Sequence', id, 'sequence-retried');
  assert.ok(report.status.some.tag === 'Done');
  const retried = report.snapshot.execution.visits.filter(v => v.attemptCount === 3n);
  assert.equal(retried.length, 1);
  const [visit] = retried;
  assert.equal(visit.status.tag, 'Completed');
  assert.equal(visit.attemptCount, 3n);
  assert.deepEqual(visit.attempts.map(attempt => attempt.attempt), [1n, 2n, 3n]);
  const totals = (await cells[0].actor.state()).workflow;
  assert.equal(totals.completed, 5n, 'Retrying a task must not count another completed graph visit');
  assert.equal(totals.attempts, 6n);
  const attempts = report.history.some.events.filter(e => e.visit?.some === visit.id && e.kind.tag === 'AttemptStarted');
  assert.equal(attempts.length, 3);
  assert.ok(attempts.every(event => isDeepStrictEqual(event.key.some, visit.key)));
  const peer = await cells[1].actor.state();
  assert.equal(peer.retryBytesMatch, true);
  assert.equal(peer.counts.reserve, 1n);
  assert.equal(peer.fingerprints, 1n);
});

check('a child request to an unregistered peer creates neither an event mailbox nor a subscription', async pic => {
  const cells = await group(pic);
  const unknown = Principal.fromUint8Array(Uint8Array.of(99, 1));
  const id = expectVariant(await cells[0].actor.start(variant('Child'), args(cells, 0, 76, {child: unknown})), 'ok');
  await drive(pic, cells, rows => rows.every(row => (row.queuedRequests ?? 0n) === 0n));
  const state = await cells[0].actor.state();
  assert.equal(state.eventWaits, 0n);
  assert.equal(state.transport.completions, 0n);
  assert.equal(state.transport.outgoing, 0n);
  assert.equal(state.counts.close, 0n);
  assert.notEqual((await status(cells[0], 'Child', id)).tag, 'Done');
});

check('an offline child start preserves fairness; pending KEEP is rejected and drained KEEP preserves completed operations', async pic => {
  const cells = await group(pic);
  await enableTracing([cells[0]], ['Child']);
  const [a, , , d] = cells;
  await pic.stopCanister({canisterId: d.canisterId});
  const child = expectVariant(await a.actor.start(variant('Child'), args(cells, 0, 91)), 'ok');
  const parallel = expectVariant(await a.actor.start(variant('Parallel'), args(cells, 0, 92)), 'ok');
  await drive(pic, cells.slice(0, 3), rows => rows[0].counts.close === 1n && rows[0].metrics.callFailures > 0n &&
    rows.every(r => r.transport.activeCalls === 0n && r.scheduler.callbackUnits === 0n));
  assert.equal((await status(a, 'Parallel', parallel)).tag, 'Done');
  assert.equal((await a.actor.state()).eventWaits, 1n);
  const before = await snapshot(a, 'Child', child);
  await assert.rejects(upgrade(pic, a), /root drain gate:.*typed-root KEEP requires full business and transport drain/);
  const rejected = await snapshot(a, 'Child', child);
  assert.deepEqual(rejected.snapshot.execution.current, before.snapshot.execution.current,
    'Rejected KEEP preserves the waiting identity and retry/deadline state');
  assert.deepEqual(rejected.snapshot.execution.visits, before.snapshot.execution.visits);
  assert.equal((await a.actor.state()).eventWaits, 1n);
  await pic.startCanister({canisterId: d.canisterId});
  await pic.advanceTime(65_000);
  await drive(pic, cells);
  const after = await capture(a, 'Child', child, 'child-offline-recovered');
  assert.ok(after.status.some.tag === 'Done');
  assert.equal((await d.actor.state()).counts.audit, 1n);
  assert.equal((await a.actor.state()).counts.close, 2n);
  const completed = before.snapshot.execution.visits.filter(v => v.status.tag === 'Completed');
  assert.equal(completed.length, 2, 'Prepare and Schedule completed before waiting for the child');
  for (const original of completed) {
    assert.equal(original.attemptCount, 1n);
    const restored = after.snapshot.execution.visits.find(v => v.id === original.id);
    assert.ok(restored, 'A completed operation retains its original trace identity');
    assert.deepEqual(restored.key, original.key);
    assert.equal(restored.attemptCount, original.attemptCount, 'Delivery retries must not reexecute completed workflow operations');
  }
  await upgrade(pic, a);
  const kept = await capture(a, 'Child', child, 'child-offline-drained-keep');
  assert.deepEqual(kept.status, after.status);
  assert.deepEqual(kept.snapshot.execution.visits, after.snapshot.execution.visits);
  assert.equal((await d.actor.state()).counts.audit, 1n);
  assert.equal((await a.actor.state()).counts.close, 2n);
});
