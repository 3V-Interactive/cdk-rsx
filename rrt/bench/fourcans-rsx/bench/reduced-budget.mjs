// Explicit PIC16 qualification, separate from the unchanged source 1M test.
import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {session} from './session.mjs';
import {group, options, enqueueMix, drive, drained, checkCounts, checkReceipts, json} from './support.mjs';
import {buildDirectory} from '../support/harness.mjs';

const budget = BigInt(process.env.TAKT_TEST_BUDGET ?? '5000000');
assert.ok(budget >= 2_000_000n);
const binary = process.env.POCKET_IC_BIN ?? fileURLToPath(new URL('../../../../cdk-rsx/ver1/tmp/pocketic16/pocket-ic', import.meta.url));
const serverHash = createHash('sha256');
for await (const bytes of createReadStream(binary)) serverHash.update(bytes);
const run = await session(options(false), {binary});
try {
  const cells = await group(run.pic, {budget});
  const receipts = await enqueueMix(run.pic, cells, 2);
  const result = await drive(run.pic, cells, rows => rows.every(s => s.admitted === 10n && drained(s)),
    {roundMillis: 100, maxRounds: 100, returnPartial: true});
  if (result.finished) {
    checkCounts(result.rows, 2);
    assert.ok(result.rows.some(r => r.scheduler.instructionYields > 0n));
    assert.ok(result.rows.every(r => r.scheduler.callbackUnits === 0n && r.scheduler.permits === 0n));
    await checkReceipts(cells, receipts);
  }
  const wasm = await readFile(new URL('reactor_cell.wasm', buildDirectory));
  const output = {measuredAt: new Date().toISOString(), budget,
    pocketIc: {path: binary, sha256: serverHash.digest('hex')},
    runnerSha256: createHash('sha256').update(await readFile(new URL(import.meta.url))).digest('hex'),
    reason: 'Original 1M source test cannot enter work on PIC16; its failure is preserved separately. This explicit higher-budget qualification retains the same workload and business assertions.',
    wasmSha256: createHash('sha256').update(wasm).digest('hex'), ...result};
  await writeFile(process.env.TAKT_TEST_OUTPUT ?? '../../tmp/fourcans-reduced-budget.json', JSON.stringify(output, json, 2) + '\n');
  console.log(JSON.stringify({finished: result.finished, rounds: result.rounds, budget,
    steps: result.rows.reduce((n,r) => n+r.workflow.completed, 0n),
    instructionYields: result.rows.map(r => r.scheduler.instructionYields)}, json));
  assert.ok(result.finished, 'Higher-budget workload must drain');
} finally {
  await run.shutdown();
}
