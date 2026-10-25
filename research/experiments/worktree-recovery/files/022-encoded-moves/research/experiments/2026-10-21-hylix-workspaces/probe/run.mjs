// Populated stable-map screen. Whole entry instructions include the SDK and page fees.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const option = (name, fallback) => process.argv.find(v => v.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const source = resolve(option('source-root', '.'));
const stem = resolve(option('artifact', 'rrt/tmp/hylix-round1-20261021/control-probe-build/page_probe'));
const output = resolve(option('output', 'rrt/tmp/hylix-round1-20261021/control-probe'));
const population = Number(option('population', '100000'));
const binary = resolve(option('pocket-ic', 'rrt/tmp/explain-20261021/servers/2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f/pocket-ic'));
assert.ok(Number.isSafeInteger(population) && population >= 4096 && population <= 1000000);
assert.ok(process.env.RRT_PIC_SERVER_URL, 'Select an existing server explicitly');
const load = relative => import(pathToFileURL(`${source}/${relative}`));
const {createSession} = await load('rrt/bench/chat-rsx/bench/session.mjs');
const {verifyBuild} = await load('rrt/bench/chat-rsx/scripts/verify-build.mjs');
const {createWireActor, encodeWireInit} = await load('ver1/tools/wire-client.mjs');
const {readRawTrace, normalizeExecution, rangeCount, summarizeTrace} = await load('rrt/bench/fourcans-rsx/bench/native-memory-trace.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
await mkdir(output, {recursive: false});
const build = await verifyBuild(stem + '.manifest.json');
const wasm = await readFile(stem + '.wasm');
const iface = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
const session = await createSession({binary, subnets: 1});
const {pic} = session;
const calls = [], groups = [];
const accounts = Array.from({length: population}, (_, i) => i * 3);
let id;
let tracingStarted = false;
let tracingStopped = false;
const lookupSum = (start, stride, count, mixed) => {
  let sum = 0;
  for (let i = 0; i < count; i++) {const key = (start + i * stride) % population; sum += mixed ? key * 3 + i % 3 : accounts[key]}
  return BigInt(sum);
};
const transferSum = (start, stride, count) => {
  let sum = 0;
  for (let i = 0; i < count; i++) {
    const from = (start + i * stride) % population, to = (from + 1) % population;
    sum += accounts[from] + accounts[to] + from * 6 + 3;
    const amount = Math.min(accounts[from], 1); accounts[from] -= amount; accounts[to] += amount;
  }
  return BigInt(sum);
};
try {
  id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(wasm), arg: encodeWireInit(iface, [])});
  const app = createWireActor({pic, canisterId: id, interface: iface});
  for (let at = 0; at < population; at += 1000) await app.seed(BigInt(at), BigInt(Math.min(1000, population - at)));
  assert.deepEqual(await app.lengths(), [BigInt(population), BigInt(population), BigInt(population)]);
  console.log(json({phase: 'populated', population, canister: id.toText()}));
  await app.noop(); // Loading warmup, after committed population; no map access.
  const body = {canister_id: Buffer.from(id.toUint8Array()).toString('base64')};
  await pic.client.post('/update/start_memory_access_tracing', body);
  tracingStarted = true;
  async function group(name, samples, operation) {
    await app.noop(); // Separate endpoint baseline; never subtract it or warm between samples.
    calls.push({name: 'noop', group: name, method: 'noop', operations: 0});
    const first = calls.length;
    for (let i = 0; i < samples; i++) {
      const {method, args, expected, operations} = operation(i);
      assert.deepEqual(await app[method](...args), expected, `${name} sample ${i}`);
      calls.push({name, method, args, operations});
    }
    groups.push({name, first, end: calls.length, samples});
  }
  await group('first_lookup', 1, () => ({method: 'lookup', args: [313n, 0n, 1n, false], expected: lookupSum(313, 0, 1, false), operations: 1}));
  for (const [name, stride, mixed] of [['same_key_batch32', 0, false], ['neighbor_batch32', 1, false], ['distant_batch32', 7919, false], ['mixed_maps_batch128', 7919, true]]) {
    const count = mixed ? 128 : 32;
    await group(name, 16, i => ({method: 'lookup', args: [BigInt(17 + i * 997), BigInt(stride), BigInt(count), mixed], expected: lookupSum(17 + i * 997, stride, count, mixed), operations: count}));
  }
  await group('distant_separate_calls', 64, i => {const key = (17 + i * 7907) % population; return {method: 'lookup', args: [BigInt(key), 0n, 1n, false], expected: lookupSum(key, 0, 1, false), operations: 1}});
  await group('scan4096', 8, i => {const start = Math.floor(i * (population - 4096) / 7); return {method: 'scan', args: [BigInt(start), 4096n], expected: BigInt(accounts.slice(start, start + 4096).reduce((a,b) => a+b, 0)), operations: 4096}});
  await group('transfer_separate_calls', 32, i => {const key = (17 + i * 7907) % population; return {method: 'transfer', args: [BigInt(key), 0n, 1n], expected: transferSum(key, 0, 1), operations: 1}});
  await group('transfer_batch32', 8, i => ({method: 'transfer', args: [BigInt(17 + i * 997), 7919n, 32n], expected: transferSum(17 + i * 997, 7919, 32), operations: 32}));
  await group('single_insert', 32, i => ({method: 'insert', args: [BigInt(population + i)], expected: true, operations: 1}));
  await pic.client.post('/update/stop_memory_access_tracing', body);
  tracingStopped = true;
  const {trace, raw} = await readRawTrace(pic, id);
  const compressed = gzipSync(Buffer.from(raw));
  await writeFile(`${output}/trace.json.gz`, compressed);
  assert.equal(trace.server_binary_hash, sha(await readFile(binary)));
  assert.equal(trace.truncated, false); assert.equal(BigInt(trace.dropped_executions), 0n);
  const summary = summarizeTrace(trace);
  const entries = trace.executions.filter(row => row.dirty_pages_tracked && !row.api_type.toLowerCase().includes('query')).map(normalizeExecution);
  assert.equal(entries.length, calls.length);
  for (let i = 0; i < entries.length; i++) {
    assert.equal(entries[i].function, `canister_update ${calls[i].method}`);
    assert.equal(entries[i].module_hash, sha(wasm));
    assert.notEqual(entries[i].outcome, 'error');
    assert.equal(entries[i].page_access_instructions, 80000 * (rangeCount(entries[i].accessed_pages) + rangeCount(entries[i].dirty_pages)));
    Object.assign(calls[i], {instructions: entries[i].instructions, heap_page_instructions: entries[i].page_access_instructions, wasm_pages: entries[i].wasm_memory_size, heap_capacity_bytes: entries[i].wasm_memory_size * 65536});
  }
  const stats = rows => {const sorted = rows.map(v => v.instructions).sort((a,b) => a-b); return {calls: rows.length, operations: rows.reduce((n,v) => n+v.operations, 0), mean: rows.reduce((n,v) => n+v.instructions, 0)/rows.length, p50: sorted[Math.ceil(sorted.length*.5)-1], p95: sorted[Math.ceil(sorted.length*.95)-1], min: sorted[0], max: sorted.at(-1), mean_heap_page_instructions: rows.reduce((n,v) => n+v.heap_page_instructions, 0)/rows.length}};
  const lengths = await app.lengths();
  assert.deepEqual(lengths, [BigInt(population + 32), BigInt(population), BigInt(population)]);
  const stable = await pic.getStableMemory(id);
  const result = {scope: 'Whole committed update entries, SDK/Wire/page fees included; no noop subtraction. Heap page fees only are exported separately. Population committed beforehand; one loading noop before each uninterrupted sample sequence.', population_per_map: population, harness_sha256: sha(await readFile(new URL(import.meta.url))), canister_id: id.toText(), server_sha256: trace.server_binary_hash, server_generation: trace.server_generation, wasm_sha256: sha(wasm), manifest_sha256: sha(await readFile(stem + '.manifest.json')), raw_trace_sha256: sha(Buffer.from(raw)), gzip_trace_sha256: sha(compressed), checked_build_files: build.filesChecked, summary, peak_heap_capacity_bytes: Math.max(...calls.map(c => c.heap_capacity_bytes)), stable_bytes: stable.length, final_lengths: lengths, cases: Object.fromEntries(groups.map(g => [g.name, stats(calls.slice(g.first, g.end))])), noops: stats(calls.filter(c => c.name === 'noop')), calls};
  await writeFile(`${output}/results.json`, json(result));
  console.log(json({phase: 'PASS', cases: result.cases, stable_bytes: result.stable_bytes}));
} catch (error) {
  const failure = {error: error.stack ?? String(error), canister_id: id?.toText(), wasm_sha256: sha(wasm), tracing_started: tracingStarted, completed_calls: calls.length};
  if (tracingStarted) {
    if (!tracingStopped) {
      try {await pic.client.post('/update/stop_memory_access_tracing', {canister_id: Buffer.from(id.toUint8Array()).toString('base64')})}
      catch (stopError) {failure.stop_error = String(stopError)}
    }
    try {
      const {raw} = await readRawTrace(pic, id);
      await writeFile(`${output}/failure-trace.json.gz`, gzipSync(Buffer.from(raw)));
      failure.raw_trace_sha256 = sha(Buffer.from(raw));
    } catch (traceError) {failure.trace_error = String(traceError)}
  }
  await writeFile(`${output}/failure.json`, json(failure));
  throw error;
} finally {await session.shutdown()}
