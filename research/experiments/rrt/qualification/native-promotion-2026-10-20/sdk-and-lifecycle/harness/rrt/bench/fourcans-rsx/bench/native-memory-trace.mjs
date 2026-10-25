import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, writeFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {fileURLToPath} from 'node:url';

const body = canisterId => ({canister_id: Buffer.from(canisterId.toUint8Array()).toString('base64')});
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const fields = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors'];
const empty = () => Object.fromEntries(fields.map(name => [name, 0]));

export function rangeCount(ranges) {
  let count = 0, previous = -1;
  for (const [start, end] of ranges) {
    assert.ok(Number.isSafeInteger(start) && Number.isSafeInteger(end) && start >= 0 && end > start);
    assert.ok(start >= previous, 'Trace ranges must be sorted and disjoint');
    count += end - start;
    previous = end;
  }
  return count;
}

export function summarizeTrace(trace) {
  assert.equal(trace.wasm_page_size, 65536);
  const replicated = empty(), discarded = empty(), byApi = {};
  let previous = -1;
  for (const row of trace.executions) {
    assert.ok(Number.isSafeInteger(row.sequence_number) && row.sequence_number > previous);
    previous = row.sequence_number;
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
    for (const name of fields) {target[name] += values[name]; group[name] += values[name]}
  }
  return {replicated, discarded, byApi, firstSequence: trace.executions[0]?.sequence_number ?? null,
    lastSequence: trace.executions.at(-1)?.sequence_number ?? null};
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
  let stopped = false;
  const saved = new Map();
  return {
    async capture(phase, {archive = true} = {}) {
      assert.ok(!saved.has(phase), 'Trace phase already exported');
      const destination = new URL(`${phase}/`, root);
      await mkdir(destination, {recursive: true});
      const files = [], replicated = empty(), discarded = empty(), byApi = {};
      for (const [index, cell] of cells.entries()) {
        const {trace, raw} = await readRawTrace(pic, cell.canisterId);
        const compressed = archive ? gzipSync(Buffer.from(raw)) : null;
        const path = new URL(`${cell.canisterId.toText()}.json.gz`, destination);
        if (archive) await writeFile(path, compressed, {flag: 'wx'});
        let summary;
        try {summary = summarizeTrace(trace)} catch (error) {
          // Totals-only snapshots still retain malformed evidence before failing.
          if (!archive) await writeFile(path, gzipSync(Buffer.from(raw)), {flag: 'wx'});
          throw error;
        }
        files.push({cell: index, canisterId: cell.canisterId.toText(), path: archive ? fileURLToPath(path) : null,
          rawBytes: Buffer.byteLength(raw), rawSha256: sha(raw), gzipSha256: compressed ? sha(compressed) : null, ...summary});
        for (const name of fields) {
          replicated[name] += summary.replicated[name];
          discarded[name] += summary.discarded[name];
        }
        for (const [api, values] of Object.entries(summary.byApi)) {
          const combined = byApi[api] ??= {...empty(), measured: values.measured};
          assert.equal(combined.measured, values.measured);
          for (const name of fields) combined[name] += values[name];
        }
      }
      const result = {phase, rawArchived: archive, replicated, discarded, byApi, files,
        scope: 'Native host heap tracking of complete finished entries; aborted DTS attempts are not emitted. Replicated totals exclude all query/inspect APIs; query/error rows remain in exact raw JSON. Page access is a component of complete instructions, not an additional fee.'};
      await writeFile(new URL('index.json', destination), JSON.stringify(result, null, 2) + '\n', {flag: 'wx'});
      saved.set(phase, result);
      return result;
    },
    async stop() {
      if (stopped) return;
      for (const cell of cells) await pic.client.post('/update/stop_memory_access_tracing', body(cell.canisterId));
      stopped = true;
    },
    has(phase) {return saved.has(phase)},
  };
}
