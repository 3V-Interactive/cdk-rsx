#!/usr/bin/env bun
// Diagnostic prefix of Heavy16. This is not a complete-workload benchmark.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve} from 'node:path';
import {createSession} from '../../tests/pocketic/session.mjs';
import {group, states, enqueueRoots, heavyKinds, json} from '../bench/fourcans-rsx/bench/support.mjs';
import {readRawTrace} from '../../tests/pocketic/native-memory-trace.mjs';

const get = (key, fallback) => process.argv.find(arg => arg.startsWith(`--${key}=`))?.slice(key.length + 3) ?? fallback;
const mode = get('mode', 'on');
assert.ok(['on', 'off'].includes(mode));
const output = resolve(get('output', `research/benchmarks/profiles/${new Date().toISOString().replaceAll(':', '-')}-${mode}`));
const warmupRounds = Number(get('warmup-rounds', '4'));
const captureRounds = Number(get('capture-rounds', '1'));
const maxExecutions = Number(get('profile-count', '2'));
const captureArrivalFlag = get('capture-arrivals', 'true');
assert.ok(['true', 'false'].includes(captureArrivalFlag));
const captureArrivals = captureArrivalFlag === 'true';
const binaryPath = get('pocket-ic', process.env.POCKET_IC_BIN);
const buildPath = get('build-dir', process.env.TAKT_BUILD_DIR);
assert.ok(binaryPath, 'Set POCKET_IC_BIN or --pocket-ic to the selected server binary');
assert.ok(buildPath, 'Set TAKT_BUILD_DIR to the selected build directory before imports');
const binary = resolve(binaryPath);
const build = resolve(buildPath);
const viewer = get('viewer-url', process.env.POCKET_IC_MEMORY_ACCESS_VIEWER_URL);
assert.equal(resolve(process.env.TAKT_BUILD_DIR), build, 'Set TAKT_BUILD_DIR to the selected build directory before imports');
assert.ok(process.env.RRT_PIC_SERVER_URL, 'Reuse an explicitly selected server; this harness never starts or stops a server');
assert.ok([warmupRounds, captureRounds, maxExecutions].every(value => Number.isSafeInteger(value) && value > 0));
assert.ok(maxExecutions <= 10_000);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, json, 2) + '\n';
await mkdir(output, {recursive: true});
const write = (name, value) => writeFile(`${output}/${name}`, stringify(value));
const started = Date.now();
const session = await createSession({stateDirectory: new URL('../tmp/pocketic-state/', import.meta.url), binary, subnets: 1, processingTimeoutMs: 900_000});
const pic = session.pic;
const instanceId = Number(pic.client.instancePath.split('/').at(-1));
const receipt = {mode, started: new Date().toISOString(), instanceId,
  server: process.env.RRT_PIC_SERVER_URL, binary, serverSha256: sha(await readFile(binary)),
  build, wasmSha256: sha(await readFile(`${build}/reactor_cell.wasm`)),
  settings: {canisters: 16, workload: 'heavy', rootsPerRound: 600, roundMillis: 600,
    batchItems: 1024, budget: '500000000', concurrency: 4096, batchBytes: 1900000, callbacks: 40,
    warmupRounds, captureRounds, maxExecutions, captureArrivals},
  scope: 'Heavy16 prefix using unchanged canonical group/enqueueRoots and normal replica limits; not full Heavy16 qualification.'};
await write('run.json', receipt);
console.log(JSON.stringify({phase: 'instance-created', instanceId, mode}));
await pic.setTime(1_800_000_000_000);
const cells = await group(pic, {canisters: 16, batchItems: 1024, budget: 500_000_000n,
  concurrency: 4096, batchBytes: 1_900_000, callbacks: 40});
const selected = cells[0];
receipt.canisters = cells.map(cell => cell.canisterId.toText());
if (viewer) receipt.viewer = `${viewer.replace(/\/$/, '')}/#${instanceId}:${selected.canisterId.toText()}`;
await write('run.json', receipt);
console.log(JSON.stringify({phase: 'group-ready', viewer: receipt.viewer}));
const rounds = [], receipts = [];
for (let round = 1; round <= warmupRounds; round++) {
  receipts.push(...await enqueueRoots(pic, cells, 600, {}, (round - 1) * 600, heavyKinds));
  await pic.advanceTime(600);
  const before = Date.now();
  await pic.tick(1);
  const rows = await states(cells);
  rounds.push({round, hostMillis: Date.now() - before, rows});
  await write('warmup.json', rounds);
  console.log(JSON.stringify({phase: 'warmup', round, hostMillis: Date.now() - before,
    state: rows[0]}, json));
}
await write('before.json', {time: await pic.getTime(), rows: await states(cells),
  cycles: await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)))});
const body = {canister_id: Buffer.from(selected.canisterId.toUint8Array()).toString('base64')};
await pic.client.post('/update/stop_memory_access_tracing', body);
await pic.client.post(mode === 'on' ? '/update/start_instruction_profiling' : '/update/start_memory_access_tracing',
  mode === 'on' ? {...body, max_executions: maxExecutions} : body);
console.log(JSON.stringify({phase: 'capture-start', mode, maxExecutions}));
const captureStarted = Date.now();
for (let offset = 0; offset < captureRounds; offset++) {
  // Continue canonical arrivals or inspect a drainage round, as recorded above.
  const round = warmupRounds + offset + 1;
  if (captureArrivals) receipts.push(...await enqueueRoots(pic, cells, 600, {}, (round - 1) * 600, heavyKinds));
  await pic.advanceTime(600);
  await pic.tick(1);
  console.log(JSON.stringify({phase: 'capture-tick', round, hostMillis: Date.now() - captureStarted}));
}
await pic.client.post('/update/stop_memory_access_tracing', body);
const {trace, raw} = await readRawTrace(pic, selected.canisterId);
const compressed = gzipSync(Buffer.from(raw));
await writeFile(`${output}/trace.json.gz`, compressed);
await write('after.json', {time: await pic.getTime(), rows: await states(cells),
  cycles: await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)))});
const admission = [];
for (const request of receipts) admission.push({cell: request.cell, kind: request.kind, reply: await request.result()});
await write('admission.json', admission);
const profiles = trace.executions.filter(row => row.instruction_profile);
receipt.captureHostMillis = Date.now() - captureStarted;
receipt.hostMillis = Date.now() - started;
receipt.trace = {rawBytes: Buffer.byteLength(raw), gzipBytes: compressed.length,
  rawSha256: sha(raw), gzipSha256: sha(compressed), executions: trace.executions.length,
  profiles: profiles.length, recordedBytes: trace.recorded_bytes,
  droppedExecutions: trace.dropped_executions, droppedInstructions: trace.dropped_instructions};
await write('run.json', receipt);
await write('profile-summary.json', profiles.map(row => ({sequence: row.sequence_number,
  api: row.api_type, function: row.function, instructions: row.instructions,
  outcome: row.outcome, attempt: row.attempt, disposition: row.disposition,
  ledger: row.instruction_profile.ledger, truncated: row.instruction_profile.truncated,
  limitations: row.instruction_profile.limitations})));
console.log(JSON.stringify({phase: 'complete', viewer: receipt.viewer, trace: receipt.trace,
  executions: trace.executions.map(row => ({sequence: row.sequence_number, api: row.api_type,
    function: row.function, instructions: row.instructions, profile: !!row.instruction_profile}))}));
// Deliberately leave this instance, its trace and the externally owned server alive.
