import assert from 'node:assert/strict';
import {canisterLogs} from './support.mjs';
import {json} from './metrics.mjs';
import {mapConcurrent} from './io.mjs';

export async function verifyRun({pic, cells, workload, run, options}) {
  const wallStart = performance.now();
  const startTime = await pic.getTime();
  const logs = await mapConcurrent(cells, options.readConcurrency ?? 64, cell => canisterLogs(pic, cell));
  const traps = logs.flatMap((entries, cell) => entries.filter(entry => entry.text.includes('[TRAP]')).map(entry => ({cell, ...entry})));
  assert.equal(traps.length, 0, `Canister traps: ${JSON.stringify(traps, json)}`);
  let checkedMessages = 0, missingFromRetention = 0, prunedWorkflowResults = 0;
  await mapConcurrent(run.sampleResults, options.readConcurrency ?? 64, async sample => {
    if (!sample.status) return;
    if (sample.status.tag === 'Missing') {prunedWorkflowResults++; return}
    assert.ok(sample.status.tag === 'Done' || !run.finished || run.final.failed,
      `Unexpected workflow outcome: ${JSON.stringify(sample, json)}`);
    if (sample.status.tag !== 'Done') return;
    const done = sample.status.value;
    assert.equal(done.target, sample.targetId);
    const message = workload.message(sample.sequence);
    const rows = await cells[sample.targetShard].actor.history(sample.targetId, done.sequence - 1n, 1n);
    if (!rows.length || rows[0].sequence !== done.sequence) {
      const window = await cells[sample.targetShard].actor.window_info(sample.targetId);
      assert.ok(done.sequence < window.next && window.next - done.sequence > window.retained,
        'A committed sampled message may be absent only when it fell outside the retained history');
      missingFromRetention++;
      return;
    }
    const row = rows[0];
    assert.equal(row.sender, sample.senderId);
    assert.equal(row.target, sample.targetId);
    assert.equal(row.nonce, sample.nonce);
    assert.deepEqual(Uint8Array.from(row.body), message.body);
    if (sample.kind === 'channel') assert.equal(await cells[sample.targetShard].actor.membership(sample.senderId, sample.targetId), true);
    checkedMessages++;
  });
  const targets = new Map();
  for (const sample of run.sampleResults) {
    targets.set(sample.targetId.toString(), {shard: sample.targetShard, target: sample.targetId, limit: sample.kind === 'channel' ? 3000 : 300});
    if (sample.kind === 'dm') targets.set(sample.senderId.toString(), {shard: sample.cell, target: sample.senderId, limit: 300});
  }
  let fullWindows = 0;
  await mapConcurrent(targets.values(), options.readConcurrency ?? 64, async ({shard, target, limit}) => {
    const window = await cells[shard].actor.window_info(target);
    assert.ok(window.retained <= BigInt(limit), 'Retained histories must obey their per-target bound');
    if (window.retained === BigInt(limit)) fullWindows++;
  });
  if (options.smoke && run.finished && !run.admissionRejected && !run.ingressErrors) {
    assert.equal(prunedWorkflowResults, 0, 'Smoke must remain small enough to verify every workflow result');
  }
  assert.equal(await pic.getTime(), startTime, 'Correctness reads must not execute replica rounds');
  return {traps: 0, canisterLogEntries: logs.map(entries => entries.length), sampledMessages: run.sampleResults.length,
    checkedMessages, missingFromRetention, prunedWorkflowResults, checkedWindows: targets.size, fullSampledWindows: fullWindows,
    hostWallMillis: performance.now() - wallStart,
    scope: 'Exact global commit/mix counters, sampled workflow outcomes and retained row contents, membership, history bounds and canister trap logs'};
}
