// Populated business maps through normal SDK endpoints. No raw Store operations.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync, gunzipSync} from 'node:zlib';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {LedgerModel} from './model.mjs';
import {populationPlan} from './population.mjs';

const allowedOptions = ['source-root', 'artifact', 'output', 'population', 'pocket-ic',
  'population-order', 'population-seed'];
assert.ok(process.argv.slice(2).every(arg => allowedOptions.some(name => arg.startsWith(`--${name}=`))),
  'Unknown population-probe option');
const option = (name, fallback) => process.argv.find(v => v.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const source = resolve(option('source-root', '.'));
const stem = resolve(option('artifact', 'rrt/tmp/hylix-round4-20261021/population-control-build/map_population_probe'));
const output = resolve(option('output', 'rrt/tmp/hylix-round4-20261021/population-control'));
const population = Number(option('population', '100000')); // Per map: 300k/3M total at 100k/1M.
const binary = resolve(option('pocket-ic', 'rrt/tmp/explain-20261021/servers/2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f/pocket-ic'));
const populationSchedule = populationPlan(population, process.argv.slice(2));
assert.ok(process.env.RRT_PIC_SERVER_URL, 'Select an existing server explicitly');
const load = relative => import(pathToFileURL(join(source, relative)));
const {createSession} = await load('rrt/bench/chat-rsx/bench/session.mjs');
const {verifyBuild} = await load('rrt/bench/chat-rsx/scripts/verify-build.mjs');
const {resources} = await load('rrt/bench/chat-rsx/bench/resources.mjs');
const {owner} = await load('rrt/bench/chat-rsx/bench/support.mjs');
const {createWireActor, encodeWireInit} = await load('ver1/tools/wire-client.mjs');
const {startNativeMemoryTrace, readRawTrace, normalizeExecution, rangeCount, summarizeTrace, traceInteger}
  = await load('rrt/bench/fourcans-rsx/bench/native-memory-trace.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const driverProvenance = {
  harness_sha256: sha(await readFile(new URL(import.meta.url))),
  model_sha256: sha(await readFile(new URL('./model.mjs', import.meta.url))),
  population_helper_sha256: sha(await readFile(new URL('./population.mjs', import.meta.url))),
  harness_source_url: import.meta.url, runtime_helper_source_root: source,
  harness_predecessor: {commit: '8bab0ab94310e6680f57a181b990fb9636d6f359',
    harness_sha256: '1ec18bb21a3de61db5cb76e52cae7cafc8ef683b38612f5a94f3f5b070c84c7e'},
};
const populationMetadata = {
  population_order: populationSchedule.order, population_seed: populationSchedule.seed,
  population_chunk_size: populationSchedule.chunkSize,
  population_chunk_count: populationSchedule.chunks.length,
  population_within_chunk_order: populationSchedule.withinChunkOrder,
  population_order_algorithm: populationSchedule.algorithm,
  population_schedule_sha256: sha(Buffer.from(json(populationSchedule.chunks))),
};
await mkdir(output, {recursive: false});
const build = await verifyBuild(stem + '.manifest.json');
assert.equal(build.manifest.sourceUnchangedDuringBuild, true);
assert.equal(build.manifest.canonicalBuild?.package, 'hylix-map-population-probe',
  'Rebuild the population fixture for this runtime; ascending-only artifacts cannot seed disjoint chunks');
const wasm = await readFile(stem + '.wasm');
const wasmSha = sha(wasm), serverSha = sha(await readFile(binary));
const iface = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
const clients = {};
for (const [name, version] of [['@dfinity/pic', '0.16.1'], ['@icp-sdk/core', '6.1.0']]) {
  const path = join(source, 'rrt/bench/chat-rsx/node_modules', name, 'package.json');
  const bytes = await readFile(path), actual = JSON.parse(bytes).version;
  assert.equal(actual, version, `${name} must use the pinned installed client`);
  clients[name] = {version: actual, package_sha256: sha(bytes)};
}
const session = await createSession({binary, subnets: 1});
const {pic} = session, calls = [], groups = [], model = new LedgerModel(population);
let id, traceSession, tracingStopped = false;
const balance = async () => {
  const value = await pic.getCyclesBalance(id);
  assert.ok(Number.isSafeInteger(value) && value >= 0, 'Cycle balance must be exactly represented');
  return BigInt(value);
};
const args = (...values) => values.map(value => typeof value === 'number' ? BigInt(value) : value);
const sum = values => values.reduce((total, value) => {
  const next = total + value; assert.ok(Number.isSafeInteger(next)); return next;
}, 0);
function stats(rows) {
  assert.ok(rows.length);
  const ordered = rows.map(row => row.instructions).sort((a, b) => a - b);
  const result = {calls: rows.length, operations: sum(rows.map(row => row.operations)),
    total_instructions: sum(ordered), mean_instructions: sum(ordered) / rows.length,
    p50_instructions: ordered[Math.ceil(rows.length * .5) - 1],
    p95_instructions: ordered[Math.ceil(rows.length * .95) - 1],
    min_instructions: ordered[0], max_instructions: ordered.at(-1),
    mean_heap_page_instructions: sum(rows.map(row => row.heap_page_instructions)) / rows.length};
  if (rows.every(row => row.observed_cycle_debit !== undefined)) {
    result.observed_cycle_debit = rows.reduce((total, row) => total + row.observed_cycle_debit, 0n);
    result.mean_client_call_latency_ms = rows.reduce((total, row) => total + row.client_call_latency_ms, 0) / rows.length;
  }
  return result;
}
try {
  id = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
  await pic.installCode({sender: owner, canisterId: id, wasm: gzipSync(wasm), arg: encodeWireInit(iface, [])});
  const app = createWireActor({pic, canisterId: id, interface: iface, sender: owner});
  const cell = {index: 0, canisterId: id};
  let committed = 0;
  for (const [index, chunk] of populationSchedule.chunks.entries()) {
    await app.seed(BigInt(chunk.start), BigInt(chunk.count));
    committed += chunk.count;
    if (index % 100 === 0) console.log(json({phase: 'population', committed_per_map: committed}));
  }
  assert.deepEqual(await app.lengths(), model.lengths());
  const populatedResources = await resources(pic, [cell]);
  console.log(json({phase: 'populated', population_per_map: population, total_entries: population * 3, canister: id.toText()}));
  // Archive and guarded-clear after each group, bounding trace retention.
  traceSession = await startNativeMemoryTrace(pic, [cell], pathToFileURL(output + '/'), 'mutation');
  async function group(name, samples, operation, label = name) {
    await app.noop(); // One untimed loading noop before the uninterrupted sequence.
    calls.push({name: 'noop', group: name, method: 'noop', operations: 0});
    const first = calls.length;
    let before = await balance(); // Cycle baseline follows that noop.
    for (let index = 0; index < samples; index++) {
      const request = operation(index); // Oracle/key selection stays outside the call timer.
      const row = {name, method: request.method, args: request.args, operations: request.operations, expected: request.expected};
      calls.push(row); // Preserve attempted/failing calls in partial evidence.
      const started = performance.now();
      const actual = await app[row.method](...row.args);
      row.client_call_latency_ms = performance.now() - started;
      const after = await balance();
      row.observed_cycle_debit = before - after; before = after;
      assert.ok(row.observed_cycle_debit >= 0n);
      assert.deepEqual(actual, request.expected, `${name} sample ${index}`);
      row.checked = true;
    }
    const current = {name, label, first, end: calls.length, samples}; groups.push(current);
    await traceSession.flush();
    current.capacity_after = await resources(pic, [cell]); // Outside the sequence.
  }
  await group('first_lookup', 1, () => ({method: 'lookup', args: [313n, 0n, 1n, false], expected: model.lookup(313, 0, 1, false), operations: 1}));
  for (const [name, stride, mixed] of [['same_key_batch32', 0, false], ['neighbor_batch32', 1, false], ['distant_batch32', 7919, false], ['mixed_maps_batch128', 7919, true]]) {
    const count = mixed ? 128 : 32;
    await group(name, 16, index => ({method: 'lookup', args: args(17 + index * 997, stride, count, mixed), expected: model.lookup(17 + index * 997, stride, count, mixed), operations: count}));
  }
  await group('distant_separate_calls', 64, index => {
    const key = (17 + index * 7907) % population;
    return {method: 'lookup', args: args(key, 0, 1, false), expected: model.lookup(key, 0, 1, false), operations: 1};
  });
  await group('scan4096', 8, index => {
    const start = Math.floor(index * (population - 4096) / 7);
    return {method: 'scan', args: args(start, 4096), expected: model.scan(start, 4096), operations: 4096};
  });
  await group('transfer_separate_calls', 32, index => {
    const key = (17 + index * 7907) % population;
    return {method: 'transfer', args: args(key, 0, 1), expected: model.transfer(key, 0, 1), operations: 1};
  });
  await group('transfer_batch32', 8, index => ({method: 'transfer', args: args(17 + index * 997, 7919, 32), expected: model.transfer(17 + index * 997, 7919, 32), operations: 32}));
  await group('single_insert', 32, index => ({method: 'insert', args: args(population + index), expected: model.insert(population + index), operations: 1}));
  // One permutation stream gives disjoint distributed removals at 100k/1M.
  let next = 0;
  const removeRequest = count => {
    const keys = Array.from({length: count}, () => BigInt((17 + next++ * 7907) % population));
    return {method: 'remove', args: [keys], expected: model.remove(keys), operations: count};
  };
  await group('distributed_remove_separate_calls', 256, () => removeRequest(1));
  await group('distributed_remove_batch32', 64, () => removeRequest(32));
  await group('absent_remove_batch32', 64, index => {
    const keys = Array.from({length: 32}, (_, offset) => BigInt(population + 32 + index * 32 + offset));
    return {method: 'remove', args: [keys], expected: model.remove(keys), operations: 32};
  });
  const edgeRequest = (index, count) => {
    if (index % 2 === 0) return {method: 'pop_first', args: args(count), expected: model.popFirst(count), operations: count};
    const keys = model.maximumKeys(count);
    assert.equal(keys.length, count);
    return {method: 'remove', args: [keys], expected: model.remove(keys), operations: count};
  };
  const edgeLabel = 'alternating pop_first and known-maximum remove_entry';
  await group('alternating_edges_separate_calls', 128, index => edgeRequest(index, 1), edgeLabel);
  await group('alternating_edges_batch32', 32, index => edgeRequest(index, 32), edgeLabel);
  await traceSession.stop(); tracingStopped = true;
  const traceIndex = await traceSession.capture('complete');
  const entries = [];
  for (const shard of traceIndex.files[0].shards) {
    const compressed = await readFile(shard.path), raw = gunzipSync(compressed);
    assert.equal(sha(raw), shard.rawSha256); assert.equal(sha(compressed), shard.gzipSha256);
    const trace = JSON.parse(raw);
    assert.equal(trace.server_binary_hash, serverSha);
    summarizeTrace(trace);
    entries.push(...trace.executions.filter(row => row.dirty_pages_tracked && !row.api_type.toLowerCase().includes('query')).map(normalizeExecution));
  }
  assert.equal(entries.length, calls.length);
  for (let index = 0; index < entries.length; index++) {
    const entry = entries[index], row = calls[index];
    assert.equal(entry.function, `canister_update ${row.method}`);
    assert.equal(entry.module_hash, wasmSha); assert.equal(entry.outcome, 'reply');
    assert.equal(entry.disposition.state, 'committed');
    assert.equal(entry.attempt.status, 'completed');
    Object.assign(row, {instructions: entry.instructions, heap_page_instructions: entry.page_access_instructions,
      accessed_heap_regions: rangeCount(entry.accessed_pages), dirty_heap_regions: rangeCount(entry.dirty_pages),
      heap_capacity_bytes: entry.wasm_memory_size * 65536});
  }
  const finalLengths = await app.lengths(); assert.deepEqual(finalLengths, model.lengths());
  // Exhaustive final contents, including untouched maps, outside tracing.
  const audit = [];
  for (let plane = 0; plane < 3; plane++) {
    let start = 0, checked = 0; const digest = createHash('sha256');
    while (true) {
      const actual = await app.entries(plane, BigInt(start), 4096n);
      const expected = model.entries(plane, start, 4096);
      assert.deepEqual(actual, expected, `final plane ${plane} page from ${start}`);
      digest.update(json(actual)); checked += actual.length;
      if (actual.length < 4096) break;
      start = Number(actual.at(-1)[0]) + 1;
    }
    assert.equal(BigInt(checked), finalLengths[plane]);
    audit.push({plane, checked_entries: checked, content_sha256: digest.digest('hex')});
  }
  const finalResources = await resources(pic, [cell]);
  const capacities = [populatedResources, ...groups.map(group => group.capacity_after), finalResources];
  const peak = name => Math.max(...capacities.map(snapshot => traceInteger(snapshot.rows[0].memory_metrics[name].toString())));
  const result = {
    scope: 'Complete committed update entries include SDK/Wire and heap/stable costs; heap page instructions are a separate component, never subtracted. Cycle debits are observed whole-call cycles, not instruction counts. Client-call latency excludes oracle/key selection. Population committed before tracing; one untimed noop precedes each uninterrupted sequence. Trace export/clear and management capacity observers occur only between sequences. Final exhaustive queries occur after tracing stops.',
    population_per_map: population, initial_total_entries: population * 3,
    ...populationMetadata, ...driverProvenance,
    canister_id: id.toText(), clients, server_sha256: traceIndex.identity.serverBinaryHash,
    server_generation: traceIndex.identity.serverGeneration, wasm_sha256: wasmSha,
    manifest_sha256: sha(await readFile(stem + '.manifest.json')), checked_build_files: build.filesChecked,
    trace_index: join(output, 'memory-trace/mutation/complete/index.json'),
    peak_heap_capacity_bytes: Math.max(peak('wasm_memory_size'), ...calls.map(row => row.heap_capacity_bytes)),
    peak_stable_capacity_bytes: peak('stable_memory_size'), populated_resources: populatedResources,
    final_resources: finalResources, final_lengths: finalLengths, exact_final_audit: audit,
    cases: Object.fromEntries(groups.map(group => [group.name, {...stats(calls.slice(group.first, group.end)), label: group.label, capacity_after: group.capacity_after}])),
    noops: stats(calls.filter(row => row.name === 'noop')), calls,
  };
  await writeFile(join(output, 'results.json'), json(result));
  console.log(json({phase: 'PASS', cases: result.cases, final_lengths: finalLengths, peak_stable_capacity_bytes: result.peak_stable_capacity_bytes}));
} catch (error) {
  const failure = {error: error.stack ?? String(error), canister_id: id?.toText(), wasm_sha256: wasmSha,
    population_per_map: population, ...populationMetadata, ...driverProvenance,
    tracing_started: Boolean(traceSession), completed_calls: calls.filter(row => row.checked).length, groups, calls};
  if (traceSession) {
    if (!tracingStopped) {
      try {await traceSession.stop()} catch (stopError) {failure.stop_error = String(stopError)}
    }
    try {
      const {raw} = await readRawTrace(pic, id), compressed = gzipSync(Buffer.from(raw));
      await writeFile(join(output, 'failure-trace.json.gz'), compressed, {flag: 'wx'});
      failure.raw_trace_sha256 = sha(Buffer.from(raw)); failure.gzip_trace_sha256 = sha(compressed);
    } catch (traceError) {failure.trace_error = String(traceError)}
  }
  await writeFile(join(output, 'failure.json'), json(failure));
  throw error;
} finally {await session.shutdown()}
