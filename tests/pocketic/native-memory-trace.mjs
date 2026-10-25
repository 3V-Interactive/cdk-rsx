import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, writeFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {fileURLToPath} from 'node:url';

const body = canisterId => ({canister_id: Buffer.from(canisterId.toUint8Array()).toString('base64')});
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
export const fields = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors'];
const empty = () => Object.fromEntries(fields.map(name => [name, 0]));

// Only the checked aggregation view uses JS numbers. The HTTP archive retains
// the server's exact decimal strings, including timestamps above 2^53.
export function traceInteger(value) {
  assert.ok((typeof value === 'number' && Number.isSafeInteger(value) && value >= 0)
    || (typeof value === 'string' && /^(0|[1-9][0-9]*)$/.test(value)), 'Invalid trace integer');
  const exact = BigInt(value);
  assert.ok(exact <= 18_446_744_073_709_551_615n, 'Trace integer exceeds u64');
  assert.ok(exact <= BigInt(Number.MAX_SAFE_INTEGER), 'Trace integer exceeds exact JS aggregation range');
  return Number(exact);
}
const add = (target, source) => {
  for (const name of fields) target[name] = traceInteger((BigInt(target[name]) + BigInt(source[name])).toString());
};

export function normalizeExecution(row) {
  return {...row, sequence_number: traceInteger(row.sequence_number),
    instructions: traceInteger(row.instructions), page_access_instructions: traceInteger(row.page_access_instructions),
    wasm_memory_size: traceInteger(row.wasm_memory_size),
    accessed_pages: row.accessed_pages.map(range => range.map(traceInteger)),
    dirty_pages: row.dirty_pages.map(range => range.map(traceInteger))};
}

export function rangeCount(ranges) {
  let count = 0, previous = -1;
  for (const range of ranges) {
    assert.equal(range.length, 2);
    const [start, end] = range.map(traceInteger);
    assert.ok(end > start);
    assert.ok(start >= previous, 'Trace ranges must be sorted and disjoint');
    count = traceInteger((BigInt(count) + BigInt(end - start)).toString());
    previous = end;
  }
  return count;
}

export function summarizeTrace(trace) {
  assert.equal(trace.format_version, 2, 'The current trace contract is v2');
  assert.equal(traceInteger(trace.wasm_page_size), 65536);
  const replicated = empty(), discarded = empty(), byApi = {};
  let previous = -1;
  for (const original of trace.executions) {
    const row = normalizeExecution(original);
    assert.ok(row.sequence_number > previous);
    previous = row.sequence_number;
    assert.notEqual(row.attempt?.instructions_available, false, 'Unavailable instruction total');
    assert.notEqual(row.detail_truncated, true, 'Truncated execution detail');
    assert.notEqual(row.attempt?.memory_details_available, false, 'Unavailable memory detail');
    const api = row.api_type.toLowerCase();
    const measured = row.dirty_pages_tracked && !api.includes('query') && !api.includes('inspect')
      && !api.startsWith('composite ');
    const values = {executions: 1, instructions: row.instructions,
      pageAccessInstructions: row.page_access_instructions,
      access64: rangeCount(row.accessed_pages), dirty64: rangeCount(row.dirty_pages),
      errors: row.outcome === 'error' ? 1 : 0};
    for (const value of Object.values(values)) assert.ok(Number.isSafeInteger(value) && value >= 0);
    const target = measured ? replicated : discarded;
    const group = byApi[row.api_type] ??= {...empty(), measured};
    assert.equal(group.measured, measured);
    add(target, values); add(group, values);
  }
  return {replicated, discarded, byApi, firstSequence: trace.executions.length ? traceInteger(trace.executions[0].sequence_number) : null,
    lastSequence: trace.executions.length ? traceInteger(trace.executions.at(-1).sequence_number) : null};
}

// Keep the SDK's existing 202/busy polling, but archive the exact HTTP payload.
// JSON.parse rounds u64 time_nanos; archival must happen before that conversion.
// The caller serializes exports, so no other request can overlap this hook.
export async function readRawTrace(pic, canisterId) {
  const server = pic.client.serverClient, original = server.request;
  let raw;
  server.request = async function(init) {
    const response = await original.call(this, init);
    if (response.ok) {
      const text = await response.clone().text();
      if (/"wasm_page_size"\s*:/.test(text) && /"executions"\s*:/.test(text)) raw = text;
    }
    return response;
  };
  try {
    const trace = await pic.client.post('/read/get_memory_access_trace', body(canisterId));
    assert.equal(typeof raw, 'string', 'Exact trace HTTP payload was not captured');
    return {trace, raw};
  } finally {server.request = original}
}

export async function startNativeMemoryTrace(pic, cells, directory, prefix) {
  for (const cell of cells) await pic.client.post('/update/start_memory_access_tracing', body(cell.canisterId));
  const root = new URL(`memory-trace/${prefix}/`, directory);
  const shardRoot = new URL('shards/', root);
  await mkdir(shardRoot, {recursive: true});
  let stopped = false;
  let flushing = false, epoch = 0;
  const saved = new Map();
  const files = cells.map((cell, index) => ({cell: index, canisterId: cell.canisterId.toText(),
    replicated: empty(), discarded: empty(), byApi: {}, firstSequence: null, lastSequence: null, shards: []}));
  let identity = null;
  const dictionaries = new Map();
  async function flush() {
    assert.ok(!flushing, 'Trace exports must be serialized');
    flushing = true;
    try {
      for (const [index, cell] of cells.entries()) {
        const {trace, raw} = await readRawTrace(pic, cell.canisterId);
        const compressed = gzipSync(Buffer.from(raw));
        const path = new URL(`${String(epoch).padStart(5, '0')}-${index}.json.gz`, shardRoot);
        // Preserve malformed/truncated evidence too, and never clear it.
        await writeFile(path, compressed, {flag: 'wx'});
        const summary = summarizeTrace(trace);
        assert.equal(trace.truncated, false, 'Trace detail was truncated');
        assert.equal(traceInteger(trace.dropped_executions), 0, 'Trace executions were dropped');
        assert.equal(traceInteger(trace.dropped_instructions), 0, 'Trace instructions were dropped');
        assert.equal(trace.dropped_instructions_incomplete, false);
        for (const flag of ['runtime_costs_truncated', 'subnet_runtime_costs_truncated',
          'runtime_cost_totals_incomplete', 'subnet_runtime_cost_totals_incomplete']) assert.equal(trace[flag], false, flag);
        const currentIdentity = {serverGeneration: trace.server_generation, serverBinaryHash: trace.server_binary_hash};
        assert.equal(typeof currentIdentity.serverGeneration, 'string');
        assert.match(currentIdentity.serverBinaryHash, /^[a-f0-9]{64}$/);
        if (identity) assert.deepEqual(currentIdentity, identity); else identity = currentIdentity;
        for (const name of ['charge_rules', 'runtime_configurations', 'modules']) {
          const digest = sha(JSON.stringify(trace[name]));
          const key = `${name}:${digest}`;
          if (!dictionaries.has(key)) dictionaries.set(key, {kind: name, sha256: digest, firstShard: fileURLToPath(path)});
        }
        for (const execution of trace.executions) {
          assert.equal(execution.module_hash_kind, 'installed_uncompressed_sha256');
          assert.match(execution.module_hash, /^[a-f0-9]{64}$/);
          const key = `installed_module:${execution.module_hash}`;
          if (!dictionaries.has(key)) dictionaries.set(key, {kind: 'installed_module',
            sha256: execution.module_hash, firstShard: fileURLToPath(path)});
        }
        const current = files[index];
        if (summary.firstSequence !== null && current.lastSequence !== null)
          assert.ok(summary.firstSequence > current.lastSequence, 'A shard overlaps an archived execution');
        const shard = {path: fileURLToPath(path), rawBytes: Buffer.byteLength(raw), rawSha256: sha(raw),
          gzipSha256: sha(compressed), traceGeneration: trace.trace_generation,
          recordedBytes: traceInteger(trace.recorded_bytes),
          lastRuntimeCostSequence: trace.last_runtime_cost_sequence_number, ...summary};
        // Save the receipt before clearing. Read the next canister afterwards:
        // clearing the final nonempty trace also advances shared runtime state.
        await writeFile(new URL(`${String(epoch).padStart(5, '0')}-${index}.json`, shardRoot),
          JSON.stringify({identity, cell: index, ...shard}, null, 2) + '\n', {flag: 'wx'});
        await pic.client.post('/update/clear_memory_access_trace', {...body(cell.canisterId),
          expected_server_generation: trace.server_generation,
          expected_trace_generation: trace.trace_generation,
          expected_last_sequence_number: trace.executions.at(-1)?.sequence_number ?? null,
          expected_last_runtime_cost_sequence_number: trace.last_runtime_cost_sequence_number});
        const target = files[index];
        add(target.replicated, shard.replicated); add(target.discarded, shard.discarded);
        for (const [api, values] of Object.entries(shard.byApi)) {
          const combined = target.byApi[api] ??= {...empty(), measured: values.measured};
          assert.equal(combined.measured, values.measured); add(combined, values);
        }
        target.firstSequence ??= shard.firstSequence;
        if (shard.lastSequence !== null) target.lastSequence = shard.lastSequence;
        target.shards.push(shard);
      }
      epoch++;
    } finally {flushing = false}
  }
  return {
    flush,
    async capture(phase) {
      assert.ok(!saved.has(phase), 'Trace phase already exported');
      await flush();
      const destination = new URL(`${phase}/`, root);
      await mkdir(destination, {recursive: true});
      const replicated = empty(), discarded = empty(), byApi = {};
      for (const file of files) {
        add(replicated, file.replicated); add(discarded, file.discarded);
        for (const [api, values] of Object.entries(file.byApi)) {
          const combined = byApi[api] ??= {...empty(), measured: values.measured};
          assert.equal(combined.measured, values.measured); add(combined, values);
        }
      }
      const result = structuredClone({format: 'native-memory-trace-shards-v2', phase,
        rawArchived: true, identity, dictionaries: [...dictionaries.values()], replicated, discarded, byApi, files,
        scope: 'Cumulative complete finished entries archived between replica rounds and cleared with all snapshot guards. Exact raw v2 JSON retains decimal counters. Replicated totals exclude query/inspect APIs; page fees are included in complete instructions. Clears do not reset in-flight physical accounting.'});
      await writeFile(new URL('index.json', destination), JSON.stringify(result, null, 2) + '\n', {flag: 'wx'});
      saved.set(phase, result); return result;
    },
    async stop() {
      if (stopped) return;
      for (const cell of cells) await pic.client.post('/update/stop_memory_access_tracing', body(cell.canisterId));
      stopped = true;
    },
    has(phase) {return saved.has(phase)},
  };
}
