import assert from 'node:assert/strict';
import {test} from 'node:test';
import {admission, drained, receiptTimes, latencySummary, status} from './support.mjs';
import {load} from './load.mjs';

const idle = {pending: 0n, eventWaits: 0n, transport: {outgoing: 0n, incoming: 0n, completions: 0n, activeCalls: 0n},
  scheduler: {ready: 0n, immediateArmed: 0n}};

test('a queued receipt is not an execution ID or drained work', async () => {
  const cell = {deferredAdmission: true, actor: {request_status: async () => ({some: {tag: 'Pending'}}),
    takt_inspect: () => assert.fail('Pending requests have no engine execution')}};
  assert.equal(await status(cell, 'Local', 99n), undefined);
  assert.equal(drained({...idle, queuedRequests: 1n}), false);
  assert.equal(drained({...idle, queuedRequests: 0n}), true);
});

test('cache ingress acknowledgement before workflow admission advances', async () => {
  let round = 0, polls = 0;
  const pic = {advanceTime: async () => {}, tick: async () => {round++}};
  const cell = {canisterId: 'fixture', submit: async () => async () => {
    polls++;
    assert.equal(round, 1, 'Reply must be cached in its first round');
    return {tag: 'ok', value: 91n};
  }, actor: {state: async () => ({...idle, queuedRequests: round === 1 ? 1n : 0n,
    admitted: round === 1 ? 0n : 1n, rejected: 0n})}};
  const result = await load(pic, [cell], {ingressPerRound: 1, arrivalRounds: 1, roundMillis: 600,
    maxRounds: 2, selectedKinds: ['Local']});
  assert.equal(result.rounds, 2);
  assert.equal(polls, 1);
  assert.equal(result.receipts[0].id, 91n);
});

test('receipt inspection resolves workflow IDs and preserves receive timestamps', async () => {
  const cell = {deferredAdmission: true, actor: {request_status: async id => ({some: {tag: 'Started',
    value: {workflow: {tag: 'Local'}, execution: id + 10n, receivedAt: 1_000n}}})}};
  assert.deepEqual(await admission(cell, 'Local', 7n), {workflow: {tag: 'Local'}, execution: 17n, receivedAt: 1_000n});
  const times = await receiptTimes([cell], [{cell: 0, kind: 'Local', id: 7n, reply: {tag: 'ok', value: 7n}}]);
  assert.equal(times[0].get('Local:17'), 1_000n);
  await assert.rejects(admission(cell, 'Child', 7n), /Receipt must name/);
});

test('receipt trace export waits for settled batches and preserves every receipt', async () => {
  const requested = [], batches = [];
  let inFlight = 0, exporting = false;
  const cells = [0, 1].map(cell => ({deferredAdmission: true, actor: {request_status: async id => {
    assert.equal(exporting, false, 'The next query batch must wait for trace export');
    requested.push([cell, id]);
    inFlight++;
    await new Promise(resolve => setImmediate(resolve));
    inFlight--;
    return {some: {tag: 'Started', value: {
      workflow: {tag: 'Local'}, execution: id + 1000n, receivedAt: id + 2000n,
    }}};
  }}}));
  cells.push({deferredAdmission: false, actor: {request_status: () => assert.fail('Direct admission needs no receipt query')}});
  const receipts = Array.from({length: 130}, (_, i) => ({
    cell: i % 2, kind: 'Local', id: BigInt(i), reply: {tag: 'ok', value: BigInt(i)},
  }));
  receipts.push({cell: 2, kind: 'Local', id: 130n, reply: {tag: 'ok', value: 130n}},
    {cell: 0, kind: 'Local', id: 131n, reply: {tag: 'err', value: 'rejected'}});
  const times = await receiptTimes(cells, receipts, {onBatch: async count => {
    assert.equal(inFlight, 0, 'Every query in the batch must have settled');
    assert.equal(requested.length, count);
    batches.push(count);
    exporting = true;
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(requested.length, count, 'Export must not introduce another guest call');
    exporting = false;
  }});
  assert.deepEqual(batches, [64, 128, 130]);
  assert.deepEqual(requested, receipts.slice(0, 130).map(receipt => [receipt.cell, receipt.id]));
  assert.equal(times.reduce((total, map) => total + map.size, 0), 130);
  for (let i = 0; i < 130; i++) assert.equal(times[i % 2].get(`Local:${i + 1000}`), BigInt(i + 2000));
});

test('failed receipt trace export stops before the next query batch', async () => {
  let queries = 0;
  const cell = {deferredAdmission: true, actor: {request_status: async id => {
    queries++;
    return {some: {tag: 'Started', value: {workflow: {tag: 'Local'}, execution: id, receivedAt: 0n}}};
  }}};
  const receipts = Array.from({length: 65}, (_, i) => ({
    cell: 0, kind: 'Local', id: BigInt(i), reply: {tag: 'ok', value: BigInt(i)},
  }));
  await assert.rejects(receiptTimes([cell], receipts, {onBatch: async () => {throw new Error('export failed')}}), /export failed/);
  assert.equal(queries, 64);
});

test('latency samples identify empty and partial retained sets', () => {
  assert.deepEqual(latencySummary([30, 10, 20], 'received', 4),
    {scope: 'received', samples: 3, total: 4, p50: 20, p95: 30, maximum: 30});
  assert.deepEqual(latencySummary([], 'received', 4),
    {scope: 'received', samples: 0, total: 4, p50: null, p95: null, maximum: null});
});
