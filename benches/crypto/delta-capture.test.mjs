import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdir, mkdtemp, readFile, rm} from 'node:fs/promises';
import {join} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {committedDelta, execution} from './profile.mjs';

const binaryPath = process.env.CDK_RSX_DELTA_PROFILER;
const skip = binaryPath ? false : 'Set CDK_RSX_DELTA_PROFILER to the pinned system profiler';

async function probe(fixture, run, systemProfile = true) {
  const {createSession, traceCall} = await import('../minima-graph/measurement.mjs');
  const {traceDeltaCall} = await import('./delta-capture.mjs');
  const root = fileURLToPath(new URL('../../tmp/', import.meta.url));
  await mkdir(root, {recursive: true});
  const outputDir = await mkdtemp(join(root, 'crypto-delta-'));
  const wasm = join(outputDir, 'probe.wasm');
  const source = fileURLToPath(new URL(`./fixtures/${fixture}.wat`, import.meta.url));
  execFileSync('wat2wasm', [source, '-o', wasm]);
  const session = await createSession({outputDir, binaryPath, deltaProfiler: true});
  try {
    const {pic} = session;
    const canisterId = await pic.createCanister({cycles: 10_000_000_000_000_000n});
    await pic.installCode({canisterId, wasm: await readFile(wasm), arg: new Uint8Array()});
    const capture = systemProfile ? traceDeltaCall : traceCall;
    const call = (method, profile = false) => capture(session, {canisterId, label: method,
      profile, expectedCalls: 1, invoke: () => pic.updateCall({canisterId, method, arg: new Uint8Array()})});
    await run(call, pic);
  } finally {
    await session.shutdown();
  }
  await rm(outputDir, {recursive: true});
}

test('real profiler isolates heap restore, checkpoint retry and callback commits', {skip},
  t => probe('delta-checkpoint', async (call, pic) => {
    const clean = await call('restore', true);
    const first = execution(clean, 'restore');
    assert.ok(first.dirty_pages.length > 0);
    assert.deepEqual(committedDelta(clean, first), {available: true, bytes: 0, heapBytes: 0,
      stableBytes: 0, slices: 1, crossChecked: true, reason: null});

    // On this application subnet every 500th round ends at a checkpoint.
    const start = Number(clean.systemProfile.rounds.rounds.rows.at(-1).round);
    await pic.tick(499 - start % 500);
    const replay = await call('checkpoint');
    const turn = execution(replay, 'checkpoint');
    assert.equal(turn.executionAccounting.physicalAttempts, 2);
    assert.ok(BigInt(turn.executionAccounting.discardedAttemptRoundInstructions) > 0n);
    assert.deepEqual(committedDelta(replay, turn), {available: true, bytes: 12288, heapBytes: 8192,
      stableBytes: 4096, slices: 2, crossChecked: true, reason: null});
    const rounds = replay.systemProfile.rounds.rounds.rows;
    assert.equal(rounds[0].round_kind, 'CheckpointRound');
    assert.deepEqual(rounds.map(r => r.heap_delta_bytes), ['0', '0', '12288']);
    t.diagnostic(JSON.stringify({message: turn.instructions,
      discarded: turn.executionAccounting.discardedAttemptRoundInstructions}));

    const split = await call('split');
    const slices = split.systemProfile.rounds.rounds.rows.flatMap(r => r.iterations)
      .flatMap(i => i.workers).flatMap(w => w.canisters).flatMap(p => p.slices);
    assert.deepEqual(slices.map(s => [s.kind, s.heap_delta_bytes]),
      [['ingress', '8192'], ['request', '4096'], ['callback', '4096']]);
    assert.throws(() => execution(split, 'split'), /one committed execution/);
    assert.equal(committedDelta(split, split.trace.executions[0]).available, false);
  }));

test('round budget and canister eligibility after a 192 MiB write and optional restore', {skip}, async t => {
  for (const method of ['fill', 'zero']) {
    let control;
    await probe('delta-limit', async call => {
      const m = await call(method), turn = execution(m, method);
      assert.equal(committedDelta(m, turn).available, false);
      const after = await call('after');
      const round = measured => measured.trace.runtime_costs.find(c => c.rule_id === 'ic.scheduler.slice.v1').round;
      control = {instructions: turn.instructions, pages: turn.page_access_instructions,
        rounds: [round(m), round(after)]};
    }, false);
    await probe('delta-limit', async call => {
      const m = await call(method), turn = execution(m, method);
      const bytes = method === 'fill' ? 192 * 1024 * 1024 : 0;
      assert.deepEqual(committedDelta(m, turn), {available: true, bytes, heapBytes: bytes,
        stableBytes: 0, slices: 1, crossChecked: true, reason: null});
      const [round] = m.systemProfile.rounds.rounds.rows;
      assert.equal(round.stop_reasons.includes('iteration_heap_delta_limit'), method === 'fill');
      assert.ok(BigInt(round.remaining_instructions) > 0n);
      const after = await call('after');
      assert.equal(committedDelta(after, execution(after, 'after')).bytes, 0);
      const rounds = after.systemProfile.rounds.rounds.rows;
      assert.deepEqual(rounds.map(r => r.completed_messages), method === 'fill' ? ['0', '1'] : ['1']);
      assert.deepEqual({instructions: turn.instructions, pages: turn.page_access_instructions,
        rounds: [round.round, rounds.at(-1).round]}, control);
      t.diagnostic(JSON.stringify({method, bytes, instructions: turn.instructions,
        pages: turn.page_access_instructions, remaining: round.remaining_instructions,
        rounds: [round, ...rounds].map(r => [r.round, r.stop_reasons, r.completed_messages])}));
    });
  }
});
