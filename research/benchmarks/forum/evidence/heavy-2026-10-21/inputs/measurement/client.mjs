import assert from 'node:assert/strict';
import {spawn, spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {once} from 'node:events';
import {copyFile, mkdir, mkdtemp, open, readFile, rm, writeFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {dirname, join, resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {setTimeout as delay} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {PicHttp, exactCycles, traceCanister} from './pic-http.mjs';
import {idlFactory} from './forum.idl.mjs';

const require = createRequire('/srv/shared/code/icrustmem/rrt/bench/chat-rsx/package.json');
const {PocketIc} = require('@dfinity/pic');
const {IDL} = require('@dfinity/candid');
const {Principal} = require('@dfinity/principal');
export {IDL, Principal, idlFactory};
export {PicHttp, exactCycles, traceCanister} from './pic-http.mjs';
export const PINNED_POCKET_IC_SHA256 = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f';
export const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const saveJson = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

export function seedPrincipal(id) {
  assert.ok(typeof id === 'bigint' && id > 0n && id <= 0xffff_ffff_ffff_ffffn);
  const bytes = Buffer.alloc(9);
  bytes.writeBigUInt64LE(id);
  bytes[8] = 1;
  return Principal.fromUint8Array(bytes);
}

export function createForumActor(pic, canisterId, sender = Principal.anonymous()) {
  const actor = pic.createActor(idlFactory, canisterId);
  actor.setPrincipal(sender);
  return actor;
}

/** Owns exactly one new auto-port server and one instance. Never uses a viewer. */
export async function createSession({outputDir, binaryPath = '/home/devbox/.local/bin/pocket-ic',
  processingTimeoutMs = 900_000} = {}) {
  assert.equal(typeof outputDir, 'string');
  const output = resolve(outputDir);
  await mkdir(output, {recursive: true});
  const owned = join(output, 'session');
  await mkdir(owned); // Refuse accidental reuse, preserving every prior receipt.
  const source = await readFile(binaryPath);
  assert.equal(sha(source), PINNED_POCKET_IC_SHA256, 'PocketIC binary differs from this experiment pin');
  const binary = join(owned, 'pocket-ic');
  await copyFile(binaryPath, binary);
  assert.equal(sha(await readFile(binary)), PINNED_POCKET_IC_SHA256);
  const version = spawnSync(binary, ['--version'], {encoding: 'utf8'});
  assert.equal(version.status, 0, version.stderr);
  const catalog = spawnSync(binary, ['explain', '--compact'], {encoding: 'utf8', maxBuffer: 16 * 1024 * 1024});
  assert.equal(catalog.status, 0, catalog.stderr);
  await writeFile(join(owned, 'computation-catalog.json'), catalog.stdout, {flag: 'wx'});
  // PocketIC puts a NamedTempFile HTTPS-adapter Unix socket in TMPDIR. Linux
  // accepts at most 107 pathname bytes; arbitrary result directories are too long.
  const temporaryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
  const temporaryDirectory = await mkdtemp(join(temporaryRoot, '.pic-'));
  assert.ok(Buffer.byteLength(temporaryDirectory) + 11 <= 107,
    'Measurement checkout path is too long for PocketIC temporary Unix sockets');
  const env = {...process.env, TMPDIR: temporaryDirectory, TMP: temporaryDirectory, TEMP: temporaryDirectory};
  delete env.POCKET_IC_MEMORY_ACCESS_VIEWER_PORT;
  delete env.POCKET_IC_MEMORY_ACCESS_VIEWER_URL;
  const portFile = join(owned, 'port');
  const args = ['--ip-addr', '127.0.0.1', '--port-file', portFile, '--ttl', '3600',
    '--log-levels', 'pocket_ic_server=error,tower_http=error,axum::rejection=error'];
  const logFile = await open(join(owned, 'server.log'), 'wx');
  let logWrites = Promise.resolve();
  const child = spawn(binary, args, {env, stdio: ['ignore', 'pipe', 'pipe']});
  let log = '', launchError;
  const recordLog = bytes => {
    log = (log + bytes).slice(-65_536);
    logWrites = logWrites.then(() => logFile.write(bytes));
  };
  child.stdout.on('data', recordLog);
  child.stderr.on('data', recordLog);
  child.on('error', error => {launchError = error});
  let pic, closed = false;
  async function shutdown() {
    if (closed) return;
    closed = true;
    let teardownError;
    if (pic) {
      try {await pic.tearDown()} catch (error) {teardownError = String(error)}
    }
    if (child.exitCode === null && child.signalCode === null && child.pid) {
      const exited = once(child, 'exit');
      child.kill('SIGTERM');
      const force = setTimeout(() => child.kill('SIGKILL'), 2_000);
      try {await exited} finally {clearTimeout(force)}
    }
    await logWrites;
    await logFile.close();
    // Captures, inputs and receipts are stored in output, not temporary state.
    await rm(temporaryDirectory, {recursive: true, force: true});
    await saveJson(join(owned, 'shutdown.json'), {time: new Date().toISOString(), teardownError,
      serverPid: child.pid, temporaryDirectory, temporaryDirectoryRemoved: true,
      exitCode: child.exitCode, signal: child.signalCode});
  }
  try {
    let port;
    const deadline = Date.now() + 60_000;
    while (!port) {
      if (launchError) throw launchError;
      assert.equal(child.exitCode, null, log);
      try {port = Number(await readFile(portFile, 'utf8'))} catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      assert.ok(Date.now() < deadline, 'Owned PocketIC startup timed out');
      if (!port) await delay(50);
    }
    const serverUrl = `http://127.0.0.1:${port}`;
    const settings = {application: [{state: {type: 'new'},
      enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false}], processingTimeoutMs};
    pic = await PocketIc.create(serverUrl, settings);
    // The pinned JS implementation exposes these properties, although its .d.ts
    // marks them private. No supported typed custom-trace methods exist.
    assert.match(pic.client.instancePath, /^\/instances\/\d+$/);
    const instanceId = Number(pic.client.instancePath.split('/').at(-1));
    const http = new PicHttp(serverUrl, instanceId, processingTimeoutMs);
    // Prevent pic-js from resubmitting an already accepted tick/ingress operation
    // after a result-read error. The public actor API still does Candid wrappers.
    pic.client.post = http.post.bind(http);
    pic.client.get = http.get.bind(http);
    const packagePath = require.resolve('@dfinity/pic/package.json');
    const packageInfo = require('@dfinity/pic/package.json');
    assert.equal(packageInfo.version, '0.16.1');
    const receipt = {started: new Date().toISOString(), serverUrl, instanceId, serverPid: child.pid,
      binaryPath: binary, originalBinaryPath: resolve(binaryPath),
      binarySha256: PINNED_POCKET_IC_SHA256, binaryVersion: version.stdout.trim(),
      catalogSha256: sha(catalog.stdout), temporaryDirectory, settings, node: process.version,
      picPackage: {path: packagePath, version: packageInfo.version, sha256: sha(await readFile(packagePath))},
      topology: await pic.getTopology(),
      scope: 'Owned server and instance. No viewer. Private pic-js HTTP methods replaced by single-submission polling.'};
    await saveJson(join(owned, 'receipt.json'), receipt);
    return {pic, serverUrl, instanceId, http, settings, receipt, outputDir: output, shutdown, captureBusy: false};
  } catch (error) {await shutdown(); throw error}
}

const sumRanges = ranges => ranges.reduce((total, [start, end]) => total + BigInt(end) - BigInt(start), 0n);
const emptyGroup = () => ({executions: 0, instructions: 0n, pageAccessInstructions: 0n,
  accessedPages: 0n, dirtyPages: 0n, roundInstructions: 0n, completed: 0, aborted: 0,
  committed: 0, discarded: 0, unavailableInstructionCounters: 0, unavailableMemoryDetails: 0});

export function summarizeTrace(trace, {expectedCalls = null} = {}) {
  assert.equal(trace.format_version, 2);
  assert.equal(BigInt(trace.wasm_page_size), 65_536n);
  const groups = {replicated: emptyGroup(), query: emptyGroup(), inspection: emptyGroup()};
  const rows = [];
  let previous = -1n;
  for (const row of trace.executions) {
    const sequence = BigInt(row.sequence_number);
    assert.ok(sequence > previous, 'Execution sequence order changed');
    previous = sequence;
    const api = row.api_type.toLowerCase();
    const category = api.includes('inspect') ? 'inspection' :
      (api.includes('non replicated') || api.startsWith('composite ')) ? 'query' : 'replicated';
    const group = groups[category];
    group.executions++;
    const instructionsAvailable = row.attempt?.instructions_available === true;
    const memoryAvailable = row.attempt?.memory_details_available === true && !row.detail_truncated;
    if (instructionsAvailable) group.instructions += BigInt(row.instructions);
    else group.unavailableInstructionCounters++;
    if (memoryAvailable) {
      group.pageAccessInstructions += BigInt(row.page_access_instructions);
      group.accessedPages += sumRanges(row.accessed_pages);
      group.dirtyPages += sumRanges(row.dirty_pages);
    } else group.unavailableMemoryDetails++;
    group.roundInstructions += BigInt(row.attempt?.total_round_instructions ?? '0');
    if (row.attempt?.status === 'completed') group.completed++;
    if (row.attempt?.status === 'aborted') group.aborted++;
    if (row.disposition?.state === 'committed') group.committed++;
    if (row.disposition?.state === 'discarded') group.discarded++;
    rows.push({sequence: row.sequence_number, api: row.api_type, function: row.function, category,
      instructions: instructionsAvailable ? row.instructions : null,
      pageAccessInstructions: memoryAvailable ? row.page_access_instructions : null,
      accessedPages: memoryAvailable ? sumRanges(row.accessed_pages).toString() : null,
      dirtyPages: memoryAvailable ? sumRanges(row.dirty_pages).toString() : null,
      instructionsAvailable, memoryAvailable, detailTruncated: row.detail_truncated,
      attempt: row.attempt, disposition: row.disposition, moduleHash: row.module_hash,
      moduleHashKind: row.module_hash_kind});
  }
  const traceRows = groups.replicated.executions + groups.query.executions;
  const noDrops = BigInt(trace.dropped_executions) === 0n && BigInt(trace.dropped_instructions) === 0n &&
    trace.dropped_instructions_incomplete === false;
  const instructionTotalsComplete = noDrops && !trace.truncated &&
    Object.values(groups).every(group => group.unavailableInstructionCounters === 0);
  return {formatVersion: trace.format_version, serverGeneration: trace.server_generation,
    serverBinaryHash: trace.server_binary_hash, traceGeneration: trace.trace_generation,
    truncated: trace.truncated, droppedExecutions: trace.dropped_executions,
    droppedInstructions: trace.dropped_instructions, droppedInstructionsIncomplete: trace.dropped_instructions_incomplete,
    recordedBytes: trace.recorded_bytes, instructionTotalsComplete,
    memoryDetailsComplete: instructionTotalsComplete && Object.values(groups).every(group => group.unavailableMemoryDetails === 0),
    expectedCalls, observedExecutions: traceRows,
    missingExecutionRows: expectedCalls === null ? null : Math.max(0, expectedCalls - traceRows),
    cacheOrNoWasmExecution: expectedCalls === null ? null : traceRows < expectedCalls,
    runtimeCostsTruncated: trace.runtime_costs_truncated,
    subnetRuntimeCostsTruncated: trace.subnet_runtime_costs_truncated,
    runtimeCostTotalsIncomplete: trace.runtime_cost_totals_incomplete,
    subnetRuntimeCostTotalsIncomplete: trace.subnet_runtime_cost_totals_incomplete,
    groups, rows};
}

function clearSnapshot(http, body, trace) {
  return http.post('/update/clear_memory_access_trace', {...body,
    expected_server_generation: trace.server_generation,
    expected_trace_generation: trace.trace_generation,
    expected_last_sequence_number: trace.executions.at(-1)?.sequence_number ?? null,
    expected_last_runtime_cost_sequence_number: trace.last_runtime_cost_sequence_number});
}

/** Capture one call or bounded async phase. Population belongs before this. */
export async function traceCall(session, {canisterId, label, invoke, profile = false, expectedCalls = null}) {
  assert.match(label, /^[A-Za-z0-9][A-Za-z0-9_.-]*$/);
  assert.equal(typeof invoke, 'function');
  assert.equal(session.captureBusy, false, 'Serialize measurement windows');
  session.captureBusy = true;
  const directory = join(session.outputDir, 'traces', label);
  const body = traceCanister(canisterId);
  try {
    await mkdir(dirname(directory), {recursive: true});
    await mkdir(directory);
    await session.http.post('/update/stop_memory_access_tracing', body);
    const existingRaw = await session.http.postRaw('/read/get_memory_access_trace', body);
    const existing = JSON.parse(existingRaw);
    assert.equal(existing.server_binary_hash, PINNED_POCKET_IC_SHA256);
    if (existing.executions.length || existing.runtime_costs.length || existing.subnet_runtime_costs.length) {
      await writeFile(join(directory, 'prior-trace.json.gz'), gzipSync(existingRaw, {mtime: 0}), {flag: 'wx'});
    }
    await clearSnapshot(session.http, body, existing);
    const beforeCyclesRaw = await session.http.postRaw('/read/get_cycles', body);
    await writeFile(join(directory, 'cycles-before.json'), beforeCyclesRaw, {flag: 'wx'});
    await session.http.post(profile ? '/update/start_instruction_profiling' : '/update/start_memory_access_tracing',
      profile ? {...body, max_executions: 1} : body);
    let value, callError;
    const started = performance.now();
    try {value = await invoke()} catch (error) {callError = error}
    const hostMillis = performance.now() - started;
    await session.http.post('/update/stop_memory_access_tracing', body);
    const raw = await session.http.postRaw('/read/get_memory_access_trace', body);
    const tracePath = join(directory, 'trace.json.gz');
    const compressed = gzipSync(raw, {mtime: 0});
    await writeFile(tracePath, compressed, {flag: 'wx'});
    const trace = JSON.parse(raw);
    assert.equal(trace.server_binary_hash, PINNED_POCKET_IC_SHA256);
    const summary = summarizeTrace(trace, {expectedCalls});
    const afterCyclesRaw = await session.http.postRaw('/read/get_cycles', body);
    await writeFile(join(directory, 'cycles-after.json'), afterCyclesRaw, {flag: 'wx'});
    const metadata = {label, profile, expectedCalls, hostMillis, rawSha256: sha(raw),
      gzipSha256: sha(compressed), rawBytes: Buffer.byteLength(raw), gzipBytes: compressed.length,
      beforeCycles: exactCycles(beforeCyclesRaw), afterCycles: exactCycles(afterCyclesRaw),
      cycleDebit: exactCycles(beforeCyclesRaw) - exactCycles(afterCyclesRaw), callError: callError ? String(callError) : null,
      summary, scope: 'Complete guest execution charges including Candid wrappers, reply/cleanup and page charges. Scheduler round work and cycles remain separate.'};
    await saveJson(join(directory, 'receipt.json'), metadata);
    const measurement = {value, hostMillis, trace, summary, tracePath, metadata};
    if (!summary.instructionTotalsComplete) {
      const error = new Error(`Incomplete trace retained at ${tracePath}; refusing to clear it`);
      error.measurement = measurement;
      throw error;
    }
    await clearSnapshot(session.http, body, trace);
    if (callError) {callError.measurement = measurement; throw callError}
    return measurement;
  } finally {session.captureBusy = false}
}

/** Management/host inspection, outside every business trace and latency window. */
export async function inspectCanister(session, canisterId, {sender = Principal.anonymous(), label} = {}) {
  assert.equal(session.captureBusy, false, 'Inspect outside a business trace');
  const rawCycles = await session.http.postRaw('/read/get_cycles', traceCanister(canisterId));
  const targetSubnetId = await session.pic.getCanisterSubnetId(canisterId);
  assert.ok(targetSubnetId);
  const arg = IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: canisterId}]);
  const rawStatus = await session.pic.updateCall({canisterId: Principal.managementCanister(),
    targetSubnetId, sender, method: 'canister_status', arg});
  const memoryMetrics = IDL.Record(Object.fromEntries(['wasm_memory_size', 'stable_memory_size', 'global_memory_size',
    'wasm_binary_size', 'custom_sections_size', 'canister_history_size', 'wasm_chunk_store_size',
    'snapshots_size', 'log_memory_store_size'].map(name => [name, IDL.Nat])));
  const statusType = IDL.Record({memory_size: IDL.Nat, cycles: IDL.Nat, reserved_cycles: IDL.Nat,
    memory_metrics: memoryMetrics, module_hash: IDL.Opt(IDL.Vec(IDL.Nat8)),
    settings: IDL.Record({wasm_memory_limit: IDL.Nat, memory_allocation: IDL.Nat,
      compute_allocation: IDL.Nat, freezing_threshold: IDL.Nat}),
    query_stats: IDL.Record(Object.fromEntries(['num_calls_total', 'num_instructions_total',
      'request_payload_bytes_total', 'response_payload_bytes_total'].map(name => [name, IDL.Nat])))});
  const [status] = IDL.decode([statusType], rawStatus);
  const result = {canisterId: canisterId.toText(), cyclesBeforeStatus: exactCycles(rawCycles), status,
    rawStatusBase64: Buffer.from(rawStatus).toString('base64'), rawStatusSha256: sha(Buffer.from(rawStatus)),
    units: 'Memory values are IC capacity/accounting bytes, not live allocations or host RSS. Query stats are delayed aggregates.'};
  if (label) {
    assert.match(label, /^[A-Za-z0-9][A-Za-z0-9_.-]*$/);
    const directory = join(session.outputDir, 'inspection');
    await mkdir(directory, {recursive: true});
    await writeFile(join(directory, `${label}.cycles.json`), rawCycles, {flag: 'wx'});
    await saveJson(join(directory, `${label}.json`), result);
  }
  return result;
}
