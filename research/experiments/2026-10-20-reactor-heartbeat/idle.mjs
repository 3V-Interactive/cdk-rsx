// Measure ordinary quiet rounds after startup has drained; no app update loop.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {flagValue} from '../../../rrt/bench/fourcans-rsx/support/run-io.mjs';
import {install, owner, buildDirectory} from '../../../rrt/bench/fourcans-rsx/support/harness.mjs';
import {options, drained, json, variant} from '../../../rrt/bench/fourcans-rsx/bench/support.mjs';
import {session} from '../../../rrt/bench/fourcans-rsx/bench/session.mjs';
import {startNativeMemoryTrace} from '../../../rrt/bench/fourcans-rsx/bench/native-memory-trace.mjs';

const binary = flagValue(process.argv, 'pocket-ic');
const output = pathToFileURL(resolve(flagValue(process.argv, 'output')) + '/');
await mkdir(output); // Refuse to overwrite previous evidence.
const wasm = await readFile(new URL('reactor_cell.wasm', buildDirectory));
const server = await readFile(binary);
const sha = value => createHash('sha256').update(value).digest('hex');
const picSession = await session(options(false), {binary});
const pic = picSession.pic;
let trace;
try {
  const cell = await install(pic, 'reactor_cell', [owner, 1024n, 1500000000n, 4096n, 1900000n, 40n],
    {cycles: 100000000000000n, targetSubnetId: (await pic.getTopology())[0].id});
  // Commit one untimed ordinary update, as in the SDK benchmark convention.
  assert.equal(await cell.actor.setWorkflowTracing(variant('Local'), false), true);
  // Give startup publication/readiness work five normal rounds before timing.
  for (let i = 0; i < 5; i++) {await pic.advanceTime(600); await pic.tick(1)}
  const before = await cell.actor.state();
  await writeFile(new URL('before.json', output), JSON.stringify(before, json, 2)+'\n');
  assert.ok(drained(before) && before.reclaimPending === false);
  const cyclesBefore = await pic.getCyclesBalance(cell.canisterId);
  trace = await startNativeMemoryTrace(pic, [cell], output, 'quiet');
  for (let i = 0; i < 10; i++) {await pic.advanceTime(600); await pic.tick(1)}
  await trace.stop();
  const measured = await trace.capture('idle');
  const cyclesAfter = await pic.getCyclesBalance(cell.canisterId);
  const after = await cell.actor.state();
  assert.ok(drained(after) && after.reclaimPending === false);
  assert.equal(before.scheduler.turns, after.scheduler.turns, 'Quiet heartbeats must not run scheduler turns');
  const result = {scope: 'One empty installed canister; one untimed ordinary update and five startup rounds, then ten quiet 600 ms rounds. No application updates; all completed replicated trace entries count. This measures idle scheduling, not a populated Heavy16 endpoint.',
    wasmSha256: sha(wasm), serverSha256: sha(server), sourceSha256: sha(await readFile(new URL(import.meta.url))),
    rounds: 10, simulatedMillis: 6000, cyclesCharged: cyclesBefore-cyclesAfter,
    before, after, trace: measured};
  await writeFile(new URL('result.json', output), JSON.stringify(result, json, 2)+'\n');
  console.log(JSON.stringify({wasmSha256: result.wasmSha256, rounds: 10, cyclesCharged: result.cyclesCharged,
    ...measured.replicated, instructionsPerCanisterRound: measured.replicated.instructions / 10}, json));
} finally {
  if (trace) await trace.stop();
  await picSession.shutdown();
}
