import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdir, mkdtemp, readFile, readdir, rm} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {readRawTrace, summarizeTrace, startNativeMemoryTrace, traceInteger, rangeCount} from './native-memory-trace.mjs';

const canisterId = {toUint8Array: () => new Uint8Array([1]), toText: () => 'test-canister'};
const row = (sequence_number, api_type = 'update', dirty_pages_tracked = true, outcome = 'reply') => ({
  sequence_number, api_type, dirty_pages_tracked, outcome, wasm_memory_size: '64',
  module_hash_kind: 'installed_uncompressed_sha256', module_hash: 'b'.repeat(64),
  instructions: '900000', page_access_instructions: '240000',
  accessed_pages: [['1', 3]], dirty_pages: [[2, '3']],
});
const fixture = (executions, trace_generation = '0') => ({format_version: 2, wasm_page_size: '65536',
  recorded_bytes: '4096',
  server_generation: 'test-server', server_binary_hash: 'a'.repeat(64), trace_generation,
  truncated: false, dropped_executions: '0', dropped_instructions: '0', dropped_instructions_incomplete: false,
  runtime_costs_truncated: false, subnet_runtime_costs_truncated: false,
  runtime_cost_totals_incomplete: false, subnet_runtime_cost_totals_incomplete: false,
  last_runtime_cost_sequence_number: '99', charge_rules: {}, modules: {}, runtime_configurations: {}, executions});

test('exact HTTP archive keeps u64 timestamps while client polling remains active', async () => {
  const raw = '{"wasm_page_size":65536,"executions":[{"time_nanos":"1740000000000000001"}]}';
  let reads = 0;
  const server = {async request() {reads++; return new Response(reads === 1 ? '{"state_label":"x","op_id":"y"}' : raw)}};
  const original = server.request;
  const pic = {client: {serverClient: server, async post() {
    await server.request({path: '/instances/0/read/get_memory_access_trace'});
    return (await server.request({path: '/read_graph/x/y'})).json();
  }}};
  assert.equal((await readRawTrace(pic, canisterId)).raw, raw);
  assert.equal(server.request, original);
});

test('integer normalization is exact and rejects overflow and malformed ranges', () => {
  assert.equal(traceInteger('9007199254740991'), Number.MAX_SAFE_INTEGER);
  assert.equal(traceInteger(65536), 65536);
  for (const value of ['9007199254740992', '18446744073709551616', 9007199254740992, '-1', '01', '1.0'])
    assert.throws(() => traceInteger(value));
  assert.equal(rangeCount([['0', 2], [2, '5']]), 5);
  for (const ranges of [[[0, 0]], [[2, 1]], [[0, 3], [2, 4]], [[0, '9007199254740992']]])
    assert.throws(() => rangeCount(ranges));
});

test('v2 mixed integer rows separate replicated work and preserve errors', () => {
  const after = summarizeTrace(fixture([
    row('0'), row(1, 'stateful query'), row('2', 'reply callback', true, 'error'),
    row(3, 'non replicated query', false), row('4', 'composite reply callback'),
  ]));
  assert.equal(after.replicated.executions, 2); assert.equal(after.discarded.executions, 3);
  assert.deepEqual(after.replicated, {executions: 2, instructions: 1800000,
    pageAccessInstructions: 480000, access64: 4, dirty64: 2, errors: 1});
  assert.equal(after.firstSequence, 0); assert.equal(after.lastSequence, 4);
  assert.throws(() => summarizeTrace(fixture([row('2'), row('1')])));
});

async function withDirectory(body) {
  await mkdir(new URL('../tmp/', import.meta.url), {recursive: true});
  const directory = await mkdtemp(new URL('../tmp/native-trace-test-', import.meta.url));
  try {await body(directory)} finally {await rm(directory, {recursive: true, force: true})}
}

function mockPic(snapshots, onClear = async () => {}) {
  let next = 0;
  const server = {async request() {return new Response(JSON.stringify(snapshots[next]))}};
  return {client: {serverClient: server, async post(path, body) {
    if (path.includes('get_memory_access_trace')) return (await server.request({})).json();
    if (path.includes('clear_memory_access_trace')) {await onClear(body, snapshots[next]); next++}
  }}};
}

test('shards reconcile across guarded clears and immutable primary/tail boundaries', async () => withDirectory(async directory => {
  const snapshots = [fixture([row('1')]), fixture([row('3')], '1'), fixture([row('5')], '2')];
  let clears = 0;
  const pic = mockPic(snapshots, async (body, snapshot) => {
    assert.equal(body.expected_server_generation, snapshot.server_generation);
    assert.equal(body.expected_trace_generation, snapshot.trace_generation);
    assert.equal(body.expected_last_sequence_number, snapshot.executions.at(-1).sequence_number);
    assert.equal(body.expected_last_runtime_cost_sequence_number, '99');
    const names = await readdir(`${directory}/memory-trace/test/shards`);
    assert.ok(names.includes(`${String(clears).padStart(5, '0')}-0.json.gz`));
    assert.ok(names.includes(`${String(clears).padStart(5, '0')}-0.json`));
    clears++;
  });
  const trace = await startNativeMemoryTrace(pic, [{canisterId}], pathToFileURL(directory + '/'), 'test');
  await trace.flush();
  const primary = await trace.capture('primary');
  assert.equal(primary.replicated.executions, 2); assert.equal(primary.files[0].shards.length, 2);
  await trace.stop();
  const completed = await trace.capture('completed');
  assert.equal(completed.replicated.executions, 3); assert.equal(completed.files[0].shards.length, 3);
  assert.equal(primary.replicated.executions, 2, 'A later export cannot mutate the primary receipt');
  assert.equal(clears, 3);
  for (const [index, shard] of completed.files[0].shards.entries())
    assert.deepEqual(JSON.parse(gunzipSync(await readFile(shard.path))), snapshots[index]);
}));

test('truncated evidence is archived and never cleared', async () => withDirectory(async directory => {
  const snapshot = {...fixture([row('1')]), dropped_executions: '1'};
  let clears = 0;
  const pic = mockPic([snapshot], async () => {clears++});
  const trace = await startNativeMemoryTrace(pic, [{canisterId}], pathToFileURL(directory + '/'), 'test');
  await assert.rejects(trace.flush(), /dropped/);
  assert.equal(clears, 0);
  const raw = await readFile(`${directory}/memory-trace/test/shards/00000-0.json.gz`);
  assert.deepEqual(JSON.parse(gunzipSync(raw)), snapshot);
  await trace.stop();
}));

test('an unsafe instruction aggregate cannot pass a successful shard receipt', () => {
  const large = {...row('1'), instructions: String(Number.MAX_SAFE_INTEGER)};
  assert.throws(() => summarizeTrace(fixture([large, {...large, sequence_number: '2'}])), /exact JS/);
});

test('a stale snapshot clear fails after preserving the raw snapshot and receipt', async () => withDirectory(async directory => {
  let attempts = 0;
  const pic = mockPic([fixture([row('1')])], async () => {attempts++; throw new Error('snapshot changed')});
  const trace = await startNativeMemoryTrace(pic, [{canisterId}], pathToFileURL(directory + '/'), 'test');
  await assert.rejects(trace.flush(), /snapshot changed/);
  assert.equal(attempts, 1, 'A failed clear is never silently retried');
  const files = await readdir(`${directory}/memory-trace/test/shards`);
  assert.ok(files.includes('00000-0.json.gz')); assert.ok(files.includes('00000-0.json'));
  await trace.stop();
}));
