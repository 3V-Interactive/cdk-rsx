// The pinned profiler exports byte classifications as lossless RGB8 with
// one unfiltered IDAT. Refuse any other encoding or incomplete coverage.
import assert from 'node:assert/strict';
import {inflateSync} from 'node:zlib';

const OS = 4096, REGION = 65536;
const fields = ['envelopes', 'signatures', 'frame', 'entries', 'verifier', 'wire', 'block'];
const rgb = ([r,g,b]) => (r << 16) | (g << 8) | Number(b);
const changed = new Set(['became_nonzero', 'became_zero', 'changed_nonzero', 'newly_allocated_nonzero']);
const zero = new Set(['became_zero', 'unchanged_zero', 'newly_allocated_zero']);

export function pixels(summary, png, visit) {
  assert.equal(summary.kind, 'memory_byte_diff');
  assert.equal(summary.coverage.all_selected_byte_positions_classified, true);
  assert.equal(summary.image.resampled, false);
  assert.equal(png.length, Number(summary.image.png_bytes));
  const width = Number(summary.image.width), height = Number(summary.image.height);
  assert.equal(png.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
  assert.equal(png.readUInt32BE(16), width);
  assert.equal(png.readUInt32BE(20), height);
  assert.deepEqual([...png.subarray(24, 29)], [8,2,0,0,0]);
  assert.equal(png.toString('ascii', 37, 41), 'IDAT');
  const end = 41 + png.readUInt32BE(33);
  assert.equal(png.toString('ascii', end + 8, end + 12), 'IEND');
  const stride = 1 + width * 3;
  const data = inflateSync(png.subarray(41, end), {maxOutputLength: stride * height});
  assert.equal(data.length, stride * height);
  const palette = new Map(summary.palette.map(p => [rgb(p.rgb), p.class]));
  for (const page of summary.pages) {
    const {x, y} = page.byte_pixel_body;
    const start = Number(page.start_address);
    let differences = 0, nonzero = 0;
    for (let row = 0; row < 256; row++) {
      const base = (Number(y) + row) * stride;
      assert.equal(data[base], 0);
      for (let col = 0, at = base + 1 + Number(x) * 3; col < 256; col++, at += 3) {
        const color = data[at] << 16 | data[at + 1] << 8 | data[at + 2];
        const kind = palette.get(color);
        if (!kind || kind === 'outside_allocated') throw Error('Unexpected snapshot pixel');
        const diff = changed.has(kind), live = !zero.has(kind);
        if (diff) differences++;
        if (live) nonzero++;
        if (diff || live) visit(start + row * 256 + col, diff, live);
      }
    }
    const counts = page.counts;
    assert.equal(differences, Number(counts.changed_existing_bytes) + Number(counts.classes.newly_allocated_nonzero));
    assert.equal(nonzero, Number(counts.after_nonzero_bytes));
  }
}

// A dropped frame can be reused by an output or the log entries. Preserve
// overlaps. Count a page once even if multiple spans or leftovers changed.
export function classify(report, method, reuse) {
  const clean = new Set(['verifier']);
  if (method === 'scoped') clean.add('frame');
  if (reuse) { clean.add('wire'); clean.add('block'); }
  const spans = fields.map(name => {
    const [start, len] = report[name];
    if (clean.has(name)) assert.equal(start % REGION, 0);
    return {name, start, end: start + len};
  }).filter(s => s.start < s.end);
  const pages = new Map(), changedBytes = {};
  const tiles = new Set();
  function visit(addr, diff, live) {
    const hits = [];
    for (const s of spans) {
      if (s.start <= addr && addr < s.end) {
        if (live && clean.has(s.name)) throw Error('Non-zero scratch after cleanup in ' + s.name);
        if (diff) hits.push(s.name);
      }
    }
    if (!diff) return;
    // The pinned SDK reserves the first 1 MiB + 32 KiB for stack.
    const name = hits.join('+') || (addr < 1081344 ? 'stack' : 'other');
    changedBytes[name] = (changedBytes[name] ?? 0) + 1;
    const id = Math.floor(addr / OS);
    if (!pages.has(id)) pages.set(id, new Set());
    pages.get(id).add(name);
  }
  function finish() {
    for (const s of spans) {
      if (!clean.has(s.name)) continue;
      for (let addr = s.start; addr < s.end; addr += REGION) {
        assert.ok(tiles.has(addr / REGION), 'Missing scratch boundary snapshot for ' + s.name);
      }
    }
    const bySpan = {};
    for (const [page, owners] of pages) {
      const key = [...owners].sort().join('|');
      (bySpan[key] ??= []).push(page);
    }
    return {bySpan, changedBytes, changedPages: pages.size};
  }
  return {visit, finish, tiles};
}

export async function snapshots(session, id) {
  const {ip_addr, port} = JSON.parse(await session.http.raw('POST', '/memory_access_viewer',
    {ip_addr: '127.0.0.1', port: 0}));
  assert.equal(ip_addr, '127.0.0.1');
  const api = 'http://127.0.0.1:' + port + '/api';
  async function get(path, method = 'GET') {
    const response = await fetch(api + path, {method, signal: AbortSignal.timeout(60000),
      headers: {'Content-Type': 'application/json'}, body: method === 'POST' ? '{}' : undefined});
    if (!response.ok) throw Error(await response.text());
    return response;
  }
  async function take() {
    const response = await get('/instances/' + session.instanceId + '/canisters/' + id.toText() + '/snapshots', 'POST');
    const {snapshot_id} = await response.json();
    assert.ok(snapshot_id);
    return snapshot_id;
  }
  const remove = async key => {
    const response = await get('/memory-snapshots/' + key, 'DELETE');
    assert.equal((await response.json()).deleted, true);
  };
  async function compare(before, after, turn, report, method, reuse, delta) {
    const heap = classify(report, method, reuse);
    const stable = new Set();
    for (const [memory, ranges] of [['heap', turn.dirty_pages], ['stable', turn.stable_dirty_pages]]) {
      for (const [a, b] of ranges) {
        // traceDeltaCall clears its trace after export. Select the actual
        // dirty ranges explicitly across those two trace generations.
        const params = new URLSearchParams({compare_to: before, selection: 'range', memory,
          start_page: a, page_count: Number(b) - Number(a)});
        const path = '/memory-snapshots/' + after;
        const summary = await (await get(path + '?' + params)).json();
        assert.equal(summary.pages.length, Number(b) - Number(a));
        for (const [i, tile] of summary.pages.entries()) {
          assert.equal(tile.memory, memory);
          assert.equal(Number(tile.start_address), (Number(a) + i) * REGION);
          if (memory === 'heap') heap.tiles.add(Number(a) + i);
        }
        const png = Buffer.from(await (await get(path + '/image.png?' + params)).arrayBuffer());
        pixels(summary, png, memory === 'heap' ? heap.visit : (addr, diff) => {
          if (diff) stable.add(Math.floor(addr / OS));
        });
      }
    }
    const result = heap.finish();
    assert.equal(result.changedPages * OS, delta.heapBytes, 'Heap snapshot disagrees with tracker');
    assert.equal(stable.size * OS, delta.stableBytes, 'Stable snapshot disagrees with tracker');
    return {...result, stable: [...stable]};
  }
  return {take, remove, compare};
}
