#!/usr/bin/env node
// Standalone sketch-owner experiment. Original table owners remain unpopulated.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, readdir, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {loadArtifact, methodCore, stats, executionRows, profileDetails} from './run.mjs';
import {createSession, inspectCanister, json, traceCall} from './measurement.mjs';
import {createWireActor} from '../../tests/pocketic/wire-client.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const N = 100_000, SAMPLES = 32, MASK = (1n << 64n) - 1n;
const STARTS = Array.from({length: SAMPLES}, (_, sample) => BigInt((sample + 1) * 7919 + 17));
const FILTERS = [[1, 'counting'], [2, 'cuckoo'], [3, 'binary-fuse'], [4, 'bloom-128k'], [6, 'bloom-512k']];
const BATCH_LOOKUP = new Set([0, 1, 3, 4, 6]);
const ROW_DOMAINS = [0x243f6a8885a308d3n, 0x13198a2e03707344n, 0xa4093822299f31d0n, 0x082efa98ec4e6c89n];
const P1 = 0x9e3779b185ebca87n, P2 = 0xc2b2ae3d27d4eb4fn;
const P3 = 0x165667b19e3779f9n, P4 = 0x85ebca77c2b2ae63n, P5 = 0x27d4eb2f165667c5n;
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const key = index => BigInt(index) * 2n + 2n;
const rotate = (word, shift) => ((word << shift) | (word >> (64n - shift))) & MASK;

// Independent XXH64 short-input formula for one canonical 8-byte LE u64 lane.
// Official C-reference vectors below check zero, nonzero seeds and all bits.
export function xxh64U64LE(lane, seed = 0n) {
  let hash = (seed + P5 + 8n) & MASK;
  const stripe = (rotate((lane * P2) & MASK, 31n) * P1) & MASK;
  hash ^= stripe;
  hash = (rotate(hash, 27n) * P1 + P4) & MASK;
  hash ^= hash >> 33n;
  hash = (hash * P2) & MASK;
  hash ^= hash >> 29n;
  hash = (hash * P3) & MASK;
  return hash ^ (hash >> 32n);
}

export function counterPositions(encodedKey) {
  return ROW_DOMAINS.map((domain, row) => row * 2048 + Number(xxh64U64LE(encodedKey, domain) & 2047n));
}

export class CountMinModel {
  constructor(matrix = new Float64Array(8192), truth = new Float64Array(N), totalWeight = 0) {
    this.matrix = matrix; this.truth = truth; this.totalWeight = totalWeight;
  }
  clone() {return new CountMinModel(this.matrix.slice(), this.truth.slice(), this.totalWeight);}
  add(index, weight) {
    assert.ok(Number.isSafeInteger(weight) && weight > 0);
    for (const at of counterPositions(key(index))) {
      this.matrix[at] += weight;
      assert.ok(Number.isSafeInteger(this.matrix[at]));
    }
    this.truth[index] += weight; this.totalWeight += weight;
    assert.ok(Number.isSafeInteger(this.totalWeight));
  }
  addPrefix(count) {for (let index = 0; index < count; index++) this.add(index, 1);}
  merge(source) {
    for (let at = 0; at < this.matrix.length; at++) {
      this.matrix[at] += source.matrix[at]; assert.ok(Number.isSafeInteger(this.matrix[at]));
    }
    for (let at = 0; at < this.truth.length; at++) this.truth[at] += source.truth[at];
    this.totalWeight += source.totalWeight; assert.ok(Number.isSafeInteger(this.totalWeight));
  }
  estimate(encodedKey) {return Math.min(...counterPositions(encodedKey).map(at => this.matrix[at]));}
  receipt() {
    const bytes = Buffer.alloc(8192 * 8);
    this.matrix.forEach((counter, index) => bytes.writeBigUInt64LE(BigInt(counter), index * 8));
    return {rows: 4, width: 2048, totalWeight: this.totalWeight, matrixSha256: sha(bytes),
      rowSums: ROW_DOMAINS.map((_, row) => this.matrix.slice(row * 2048, (row + 1) * 2048).reduce((a, b) => a + b, 0)),
      numericScope: 'All independent JS counters are exact integers below 2^53; saved matrix digest encodes u64 little endian.'};
  }
  static baseline(population = N) {
    const model = new CountMinModel();
    for (let index = 0; index < population; index++) model.add(index, index % 7 + 1);
    return model;
  }
}

function inputs(start, count, miss) {
  return Array.from({length: count}, (_, offset) => {
    const index = Number((start + BigInt(offset) * 104729n) % BigInt(N));
    const absent = (start + BigInt(offset) * 37n) % 100n < BigInt(miss);
    return {index, present: !absent, encodedKey: key(index) + BigInt(absent), ordinal: BigInt(offset + 1)};
  });
}

export function lookupOracle(row, start, model) {
  let checksum = 0n, found = 0n, absent = 0n, trueFrequency = 0n;
  for (const item of inputs(start, row.count, row.miss)) {
    if (!item.present) absent++;
    if (row.kind === 0) {
      checksum = (checksum + BigInt(model.estimate(item.encodedKey))) & MASK;
      trueFrequency += BigInt(item.present ? model.truth[item.index] : 0);
      found++;
    } else if (item.present) {checksum += item.ordinal; found++;}
  }
  return {checksum, found, absent, trueFrequency};
}

const core = result => ({checksum: BigInt(result.checksum), found: BigInt(result.found), exact_lookups: BigInt(result.exact_lookups)});
const positiveId = (row, start) => `${row.kind}/${row.count}/${row.miss}/${start}`;

function checkLookup(actual, row, start, model, positives) {
  const wanted = lookupOracle(row, start, model), result = core(actual), count = BigInt(row.count);
  assert.ok(BigInt(actual.body_instructions) > 0n);
  if (row.kind === 0) {
    assert.equal(result.checksum, wanted.checksum, `${row.label}: independent CMS matrix checksum`);
    assert.equal(result.found, count); assert.equal(result.exact_lookups, 0n);
    assert.ok(result.checksum >= wanted.trueFrequency);
  } else if (row.kind === 5 || row.filtered) {
    assert.equal(result.checksum, wanted.checksum, `${row.label}: exact hit-position checksum`);
    assert.equal(result.found, wanted.found);
    if (row.kind === 5) assert.equal(result.exact_lookups, count);
    else {
      assert.ok(result.exact_lookups >= wanted.found && result.exact_lookups <= count);
      const previous = positives?.get(positiveId(row, start));
      if (previous) assert.equal(result.exact_lookups, previous.found, 'Exact followups must equal identical filter positives');
    }
  } else {
    assert.equal(result.exact_lookups, 0n);
    assert.ok(result.found >= wanted.found && result.found <= count);
    assert.ok(result.checksum >= wanted.checksum && result.checksum <= count * (count + 1n) / 2n);
    if (wanted.absent === 0n) {
      assert.equal(result.found, count); assert.equal(result.checksum, wanted.checksum);
    }
    const id = positiveId(row, start), previous = positives?.get(id);
    if (previous) assert.deepEqual(result, previous, 'Scalar/batch/repeated filter results must agree');
    else positives?.set(id, result);
  }
  return {...wanted, falsePositives: row.kind === 0 || row.kind === 5 ? null :
    (row.filtered ? result.exact_lookups : result.found) - wanted.found};
}

export function lookupRows() {
  const rows = [];
  for (const [kind, name] of [[0, 'count-min'], ...FILTERS, [5, 'exact-set']]) {
    for (const count of [1, 100]) for (const miss of [0, 50, 99]) {
      for (const batched of BATCH_LOOKUP.has(kind) ? [false, true] : [false]) {
        for (const filtered of kind === 0 || kind === 5 ? [false] : [false, true]) {
          rows.push({method: 'sketch_lookup', kind, count, miss, batched, filtered,
            label: `${name}-${count}-${miss}miss-${batched ? 'batch' : 'scalar'}-${filtered ? 'plus-exact' : 'only'}`});
        }
      }
    }
  }
  return rows;
}

export function mutationRows() {
  const rows = [1, 1000].map(count => ({method: 'sketch_mutate', kind: 0, count, batched: false,
    remove: false, label: `count-min-add-${count}-scalar`}));
  for (const count of [32, 128, 256, 512, 1000]) for (const [kind, mode] of [[0, 'default'], [4, 'sparse'], [5, 'dense']]) {
    rows.push({method: 'sketch_mutate', kind, count, batched: true, remove: false,
      label: `count-min-add-${count}-${mode}`});
  }
  rows.push({method: 'sketch_mutate', kind: 1, count: 1, batched: false, remove: false, label: 'count-min-merge'});
  for (const [kind, name] of [[2, 'counting'], [3, 'cuckoo']]) for (const count of [1, 32]) {
    for (const batched of kind === 2 ? [false, true] : [false]) for (const remove of [false, true]) {
      rows.push({method: 'sketch_mutate', kind, count, batched, remove,
        label: `${name}-${remove ? 'remove' : 'insert'}-${count}-${batched ? 'batch' : 'scalar'}`});
    }
  }
  return rows;
}

function isFrequency(row) {return row.kind < 2 || row.kind >= 4;}
function keySum(start, count) {return BigInt(count) * (BigInt(start) * 2n + BigInt(count) + 1n);}
function checkMutation(actual, row, end) {
  assert.ok(BigInt(actual.body_instructions) > 0n); assert.equal(BigInt(actual.exact_lookups), 0n);
  const count = row.kind === 1 ? 1 : row.count;
  assert.equal(BigInt(actual.found), BigInt(count));
  const checksum = isFrequency(row) ? BigInt(count) : keySum(row.remove ? end - row.count : end, row.count);
  assert.equal(BigInt(actual.checksum), checksum, `${row.label}: admitted mutation interval`);
  return isFrequency(row) ? end : row.remove ? end - row.count : end + row.count;
}

function lookup(actor, row, start) {return actor.sketch_lookup(row.kind, start, row.count, row.miss, row.batched, row.filtered);}
function mutate(actor, row, trap = false) {return actor.sketch_mutate(row.kind, row.count, row.batched, row.remove, trap);}
function measures(row, capture, replies) {
  const executions = executionRows(capture, row.method, SAMPLES);
  return {...row, samples: SAMPLES, instructions: stats(executions.map(e => e.instructions)),
    bodyCounter0: stats(replies.map(r => r.body_instructions)),
    heapFees: stats(executions.map(e => e.pageAccessInstructions)),
    accessedHeapRegions: stats(executions.map(e => e.accessedPages)),
    dirtyHeapRegions: stats(executions.map(e => e.dirtyPages)),
    exactProbes: stats(replies.map(r => r.exact_lookups)), tracePath: capture.tracePath,
    replies: replies.map((reply, sample) => ({sample, ...core(reply), bodyCounter0: BigInt(reply.body_instructions)})),
    scope: 'Complete update endpoints; body Counter0 and observed heap tracking are separate. No baseline subtraction.'};
}

function checkStatus(values, countingEnd = N, cuckooEnd = N) {
  assert.equal(values.length, 15);
  const v = values.map(BigInt);
  assert.deepEqual(v.slice(0, 3), [BigInt(N), BigInt(countingEnd), BigInt(cuckooEnd)]);
  const names = ['frequency', 'counting', 'cuckoo', 'binaryFuse', 'sourceFrequency', 'exactSet', 'bloom128k', 'bloom512k'];
  const blocks = [v[3], v[4], v[5], v[7], v[10], v[11], v[12], v[13]];
  const reserved = Object.fromEntries(names.map((name, i) => [name, {blocks: blocks[i], bytes: blocks[i] * 65_536n}]));
  assert.ok(blocks.reduce((a, b) => a + b, 0n) <= v[14]);
  assert.equal(v[3], 1n); assert.equal(v[10], 1n);
  assert.equal(v[12], 2n); assert.equal(v[13], 8n);
  return {raw: v, seeded: v[0], countingEnd: v[1], cuckooEnd: v[2], reserved,
    fuse: {logicalFingerprintBytes: v[6], buildAttempts: v[8], buildWorkBytes: v[9]}, totalLivePayloadBlocks: v[14],
    scope: 'Reserved exclusive blocks, not live-entry bytes. Root total includes unpopulated old Hylix structures; excludes physical block zero and retained heap authority/directories. IC high-water capacity is inspected separately.'};
}

async function rsFiles(path) {
  const result = [];
  for (const entry of await readdir(path, {withFileTypes: true})) {
    const child = join(path, entry.name);
    if (entry.isDirectory()) result.push(...await rsFiles(child));
    else if (entry.isFile() && entry.name.endsWith('.rs')) result.push(child);
  }
  return result.sort();
}

async function sourceReceipt() {
  const files = [resolve(HERE, 'sketches.mjs'), resolve(HERE, 'README.md'), resolve(HERE, 'run.mjs'),
    resolve(HERE, 'measurement.mjs'), resolve(HERE, 'pic-http.mjs'),
    resolve(HERE, '../../tests/pocketic/wire-client.mjs'),
    resolve(HERE, '../../tests/pocketic/wire-runtime.mjs'),
    resolve(HERE, '../../tests/pocketic/.generated/wire-runtime.mjs'),
    resolve(HERE, '../../tests/pocketic/.generated/wire-codec.mjs'),
    resolve(HERE, '../../tests/pocketic/package-lock.json'),
    resolve(HERE, '../../cdk-rsx/crates/cdk-rsx-collections-minima/src/count_min.rs'),
    resolve(HERE, '../../cdk-rsx/crates/cdk-rsx-collections-minima/src/counting_bloom.rs'),
    resolve(HERE, '../../cdk-rsx/crates/cdk-rsx-collections-minima/src/cuckoo_filter.rs'),
    resolve(HERE, '../../cdk-rsx/crates/cdk-rsx-collections-minima/src/binary_fuse.rs'),
    resolve(HERE, '../../cdk-rsx/crates/cdk-rsx-collections-minima/src/hash.rs'),
    ...await rsFiles(join(HERE, 'src'))];
  return Object.fromEntries(await Promise.all(files.map(async path => {
    const bytes = await readFile(path); return [path, {bytes: bytes.length, sha256: sha(bytes)}];
  })));
}

function checkInterface(iface) {
  const resolveSchema = schema => {
    for (let left = Object.keys(iface.types).length + 1; schema.k === 'ref'; left--) {
      assert.ok(left && Object.hasOwn(iface.types, schema.name)); schema = iface.types[schema.name];
    }
    return schema;
  };
  const shape = (schema, wanted) => {
    schema = resolveSchema(schema); assert.equal(schema.k, wanted.k);
    if (wanted.bits) assert.equal(schema.bits, wanted.bits);
    if (wanted.items) {assert.equal(schema.items.length, wanted.items.length); schema.items.forEach((v, i) => shape(v, wanted.items[i]));}
    if (wanted.item) shape(schema.item, wanted.item);
    if (wanted.fields) {
      assert.deepEqual(schema.fields.map(f => f.name), Object.keys(wanted.fields));
      schema.fields.forEach(f => shape(f.value, wanted.fields[f.name]));
    }
  };
  const u = bits => ({k: 'u', bits}), unit = {k: 'unit'}, bool = {k: 'bool'}, tuple = (...items) => ({k: 'tuple', items});
  const record = {k: 'record', fields: {checksum: u(64), found: u(64), body_instructions: u(64), exact_lookups: u(64)}};
  const methods = {seed_sketches: ['update', tuple(u(64), u(32)), unit], freeze_sketches: ['update', unit, unit],
    sketch_lookup: ['update', tuple(u(8), u(64), u(32), u(8), bool, bool), record],
    sketch_mutate: ['update', tuple(u(8), u(32), bool, bool, bool), record],
    frequency_reset: ['update', unit, unit], sketch_status: ['query', unit, {k: 'list', item: u(64)}],
    sketch_edges: ['update', unit, {k: 'list', item: u(64)}],
    sketch_members: ['query', tuple(u(8), u(64), u(32)), {k: 'list', item: bool}]};
  for (const [name, [mode, request, response]] of Object.entries(methods)) {
    const method = iface.methods.find(m => m.name === name); assert.ok(method, `Missing sketch method ${name}`);
    assert.equal(method.mode, mode);
    const requestItems = request.items ?? [];
    const core = methodCore(method.request, requestItems.length);
    core.forEach((item, index) => shape(item, requestItems[index]));
    shape(methodCore(method.response, 1)[0], response);
  }
}

async function verifyFrequency(actor, model) {
  const samples = [];
  for (const start of [0n, 7n, 127n, 999n, 65_535n, 99_999n]) for (const miss of [0, 99]) {
    const row = {kind: 0, count: 100, miss, batched: false, filtered: false, label: 'frequency-state'};
    const actual = await lookup(actor, row, start); checkLookup(actual, row, start, model);
    samples.push({start, miss, ...core(actual)});
  }
  return {model: model.receipt(), samples};
}

async function verifyMembers(actor, mutationKind, start, count) {
  let verifiedTrue = 0;
  while (verifiedTrue < count) {
    const chunk = Math.min(count - verifiedTrue, 1024);
    const members = await actor.sketch_members(mutationKind - 1, BigInt(start + verifiedTrue), chunk);
    assert.equal(members.length, chunk);
    assert.ok(members.every(member => member === true), 'Every actually admitted new ID must remain a possible member');
    verifiedTrue += chunk;
  }
  return {start, count, verifiedTrue};
}

async function verifyOriginalMembers(actor, mutationKind) {
  const samples = [];
  for (const start of [0, 49_984, N - 32]) samples.push(await verifyMembers(actor, mutationKind, start, 32));
  return samples;
}

async function snapshot(actor, model, countingEnd = N, cuckooEnd = N) {
  const status = checkStatus(await actor.sketch_status(), countingEnd, cuckooEnd), samples = [];
  for (const [kind] of FILTERS) for (const filtered of [false, true]) {
    const row = {kind, count: 100, miss: 99, batched: BATCH_LOOKUP.has(kind), filtered, label: 'filter-state'};
    for (const start of [17n, 99_999n]) {
      const actual = await lookup(actor, row, start); checkLookup(actual, row, start, model);
      samples.push({kind, filtered, start, ...core(actual)});
    }
    const allHits = {...row, miss: 0};
    checkLookup(await lookup(actor, allHits, 7919n), allHits, 7919n, model);
  }
  const exact = {kind: 5, count: 100, miss: 50, batched: false, filtered: false, label: 'exact-state'};
  const exactResult = await lookup(actor, exact, 431n); checkLookup(exactResult, exact, 431n, model);
  return {status, frequency: await verifyFrequency(actor, model), samples, exact: core(exactResult),
    admittedNewMembers: {counting: await verifyMembers(actor, 2, N, countingEnd - N),
      cuckoo: await verifyMembers(actor, 3, N, cuckooEnd - N)}};
}

function checkEdges(values) {
  const result = values.map(BigInt); assert.equal(result.length, 4);
  assert.deepEqual(result.slice(0, 3), [1n, 1n, 1n]); assert.ok(result[3] > 0n && result[3] <= 8n);
  return result;
}

async function lifecycle(session, actor, id, normal, rejected, baseline) {
  const upgrade = artifact => session.pic.upgradeCanister({canisterId: id, wasm: gzipSync(artifact.wasm), arg: artifact.init,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const before = await snapshot(actor, baseline), edgesBefore = checkEdges(await actor.sketch_edges());
  await upgrade(normal); assert.deepEqual(await snapshot(actor, baseline), before);
  assert.deepEqual(checkEdges(await actor.sketch_edges()), edgesBefore);
  const stages = [{name: 'same-wasm-keep-and-legitimate-overflow-full-edges', status: 'PASS', before, edgesBefore}];
  if (rejected) {
    await assert.rejects(() => upgrade(rejected), /root catalog rejected[\s\S]*CanisterCalledTrap/);
    assert.deepEqual(await snapshot(actor, baseline), before);
    stages.push({name: 'bad-contract-upgrade-rollback', status: 'PASS'});
  } else stages.push({name: 'bad-contract-upgrade-rollback', status: 'NOT_RUN'});
  for (const kind of [0, 1, 2, 3]) {
    await assert.rejects(() => actor.sketch_mutate(kind, 32, true, false, true), /sketch mutation rollback/);
    assert.deepEqual(await snapshot(actor, baseline), before);
  }
  stages.push({name: 'add-merge-counting-cuckoo-trap-rollback', status: 'PASS'});
  const committed = baseline.clone(); committed.addPrefix(1000);
  checkMutation(await actor.sketch_mutate(0, 1000, true, false, false),
    {kind: 0, count: 1000, label: 'committed-frequency'}, N);
  for (const kind of [2, 3]) checkMutation(await actor.sketch_mutate(kind, 32, kind === 2, false, false),
    {kind, count: 32, remove: false, label: 'committed-filter'}, N);
  const changed = await snapshot(actor, committed, N + 32, N + 32);
  await upgrade(normal); assert.deepEqual(await snapshot(actor, committed, N + 32, N + 32), changed);
  await actor.frequency_reset();
  for (const kind of [2, 3]) checkMutation(await actor.sketch_mutate(kind, 32, kind === 2, true, false),
    {kind, count: 32, remove: true, label: 'restored-filter'}, N + 32);
  const restored = await snapshot(actor, baseline);
  await upgrade(normal); assert.deepEqual(await snapshot(actor, baseline), restored);
  stages.push({name: 'committed-sketch-updates-keep-and-admitted-baseline-restore', status: 'PASS', changed, restored});
  return stages;
}

function report(result) {
  const lines = ['# Sketch owner measurements', '',
    'Only the new sketch owner is populated. Each timing row is 32 fresh updates. No no-op or page-fee subtraction.', '',
    '| Row | Endpoint mean | Min | Max | Body Counter0 mean | Heap fees mean | Access/dirty regions mean | Exact probes | Observed false positives |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |'];
  for (const row of result.rows) lines.push(`| ${row.label} | ${row.instructions.mean} | ${row.instructions.min} | ${row.instructions.max} | ${row.bodyCounter0.mean} | ${row.heapFees.mean} | ${row.accessedHeapRegions.mean}/${row.dirtyHeapRegions.mean} | ${row.exactProbes.total} | ${row.falsePositives ?? '—'} |`);
  lines.push('', 'Count-Min estimates are approximate frequencies and may overcount collisions. The host constructs the complete expected 4×2048 matrix and checks each returned estimate/sum against it; count-1 rows check individual estimates. This checks more than non-underestimation without claiming that the IC runner exports every saved counter.', '',
    'False positives are empirical on these exact request series. Filters have different memory budgets; matching nominal or observed false-positive rates is not claimed. Each known member is asserted in the guest before aggregate results are returned. Filter-only positives are checked for repeat/scalar/batch stability; filter-plus-exact outputs match the exact key oracle.', '',
    'Mutation setup, cleanup and frequency reset are outside captures. Counting/Cuckoo deletion is authorized by the exact admitted ID interval, never by a positive filter result. Restoration returns that interval and Count-Min matrix to baseline; Cuckoo placement may change, but balanced insertion/removal restores its fingerprint-pair multiset and membership answers. The fixed-input baseline snapshot must match after all cleanup.', '',
    'Reserved-block status and IC memory inspection are separate from live-entry bytes, retained heap metadata and stable physical high-water. Profiles are separate captures of at most eight keys, with same-input companions; observer instruction deltas must be zero. Raw traces and completeness receipts remain authoritative.', '',
    `Lifecycle: ${result.lifecycle.map(stage => `${stage.name}: ${stage.status}`).join('; ')}.`, '',
    'Independent native fixtures cover full matrices, hash/reference vectors and collision/overflow/full cases. This IC runner samples exact aggregate/point estimates, complete endpoints, admitted mutation intervals, trap rollback and KEEP; it does not enumerate every stable byte or prove a statistical guarantee.', '');
  return lines.join('\n');
}

export function selfTest() {
  for (const [lane, seed, wanted] of [
    [0n, 0n, 0x34c96acdcadb1bbbn], [1n, 0n, 0x9f29cb17a2a49995n], [2n, 0n, 0xeac73e4044e82db0n],
    [7n, 0n, 0x0876cd406afde455n], [42n, 0n, 0xb556806fb6d14353n], [MASK, 0n, 0x85d136adb773c6c9n],
    [0x0706050403020100n, 0n, 0x884a173614b81b8dn], [0x0706050403020100n, 1n, 0x9d2b7c7354fe4e23n],
    [0x0706050403020100n, 0x123456789abcdef0n, 0x3628c1fc52d8cfdan],
  ]) assert.equal(xxh64U64LE(lane, seed), wanted);
  const baseline = CountMinModel.baseline(), receipt = baseline.receipt();
  assert.equal(receipt.totalWeight, 399995); assert.deepEqual(receipt.rowSums, [399995, 399995, 399995, 399995]);
  const added = baseline.clone(); added.addPrefix(1000);
  const merged = baseline.clone(); for (let at = 0; at < 32; at++) merged.merge(baseline);
  for (let at = 0; at < 8192; at++) assert.equal(merged.matrix[at], baseline.matrix[at] * 33);
  for (const start of STARTS) for (const miss of [0, 50, 99]) {
    const items = inputs(start, 100, miss); assert.equal(items.filter(item => !item.present).length, miss);
    assert.ok(items.every(item => item.present === (item.encodedKey % 2n === 0n)));
    const estimate = lookupOracle({kind: 0, count: 100, miss}, start, added);
    assert.ok(estimate.checksum >= estimate.trueFrequency);
  }
  const reads = lookupRows(), writes = mutationRows(); assert.equal(reads.length, 126); assert.equal(writes.length, 30);
  for (const row of reads) assert.ok(!row.batched || BATCH_LOOKUP.has(row.kind));
  for (const count of [1, 32]) {
    let end = N, inserted = 0n, removed = 0n;
    for (let sample = 0; sample < SAMPLES; sample++) {inserted += keySum(end, count); end += count;}
    for (let sample = 0; sample < SAMPLES; sample++) {end -= count; removed += keySum(end, count);}
    assert.equal(end, N); assert.equal(inserted, removed);
  }
  return {status: 'PASS', readRows: reads.length, mutationRows: writes.length, baseline: receipt,
    checks: ['official C XXH64 8-byte vectors including nonzero seeds', '4×2048 independent matrix and exact safe integers',
      'positive weighted population/merge linearity', 'exact requested miss rates for count100', 'admitted insertion/removal checksums',
      'supported batching only']};
}

function options(argv) {
  const out = {};
  for (let at = 0; at < argv.length; at++) {
    const match = /^--([a-z-]+)(?:=(.*))?$/.exec(argv[at]); assert.ok(match, `Unexpected ${argv[at]}`);
    const name = match[1]; assert.ok(['artifact', 'reject-artifact', 'out', 'pocket-ic', 'self-test', 'help'].includes(name));
    assert.ok(!Object.hasOwn(out, name)); out[name] = ['self-test', 'help'].includes(name) ? true : match[2] ?? argv[++at];
    assert.ok(out[name] !== undefined && out[name] !== '');
  }
  return out;
}

async function main(argv) {
  const args = options(argv);
  if (args.help) {console.log('node benches/minima/sketches.mjs --artifact DIR --reject-artifact DIR --out NEW_DIR --pocket-ic BINARY\n  --self-test runs the independent host model without a server.'); return;}
  const hostChecks = selfTest();
  if (args['self-test']) {console.log(JSON.stringify(hostChecks, json, 2)); return;}
  assert.ok(args.artifact && args.out && args['pocket-ic']);
  const output = resolve(args.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], profiles = [], setup = [], positives = new Map(); let session, normal, rejected, provenance;
  const note = async event => {setup.push(event); await appendFile(join(output, 'setup.jsonl'), JSON.stringify(event, json) + '\n');};
  try {
    provenance = await sourceReceipt();
    await save(join(output, 'host-receipt.json'), {argv, node: process.version, started: new Date().toISOString(),
      hostChecks, provenance, population: N, samples: SAMPLES, starts: STARTS});
    normal = await loadArtifact({artifact: args.artifact}, 'sketch-normal'); checkInterface(normal.iface);
    if (args['reject-artifact']) {rejected = await loadArtifact({artifact: args['reject-artifact']}, 'sketch-reject'); checkInterface(rejected.iface); assert.notEqual(normal.receipt.wasmSha256, rejected.receipt.wasmSha256);}
    await save(join(output, 'artifacts.json'), {normal: normal.receipt, reject: rejected?.receipt ?? null});
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'}); await writeFile(join(output, 'setup.jsonl'), '', {flag: 'wx'});
    session = await createSession({outputDir: output, binaryPath: resolve(args['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 1_000_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: gzipSync(normal.wasm), arg: normal.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: normal.iface});
    for (let start = 0; start < N; start += 1000) await actor.seed_sketches(BigInt(start), 1000);
    await actor.freeze_sketches();
    const baseline = CountMinModel.baseline();
    const initialState = await snapshot(actor, baseline);
    await save(join(output, 'population-status.json'), initialState);
    await inspectCanister(session, id, {label: 'sketches-populated'});
    for (const row of lookupRows()) {
      const warm = await lookup(actor, row, STARTS[0]); checkLookup(warm, row, STARTS[0], baseline, positives);
      const replies = [], models = [];
      const capture = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: SAMPLES,
        invoke: async () => {for (const start of STARTS) {
          const actual = await lookup(actor, row, start); models.push(checkLookup(actual, row, start, baseline, positives)); replies.push(actual);
        }}});
      assert.deepEqual(core(replies[0]), core(warm), 'Warm/repeated result must exclude only timing fields');
      const result = measures(row, capture, replies), sum = name => models.reduce((acc, m) => acc + m[name], 0n);
      result.starts = STARTS; result.absentRequests = sum('absent'); result.trueFrequencySum = row.kind === 0 ? sum('trueFrequency') : null;
      result.warmupBusinessResult = core(warm); result.firstSampleRepeatsWarmup = true;
      result.realizedMissRate = Number(result.absentRequests) / (row.count * SAMPLES);
      result.falsePositives = row.kind === 0 || row.kind === 5 ? null : sum('falsePositives');
      result.observedFalsePositiveRate = result.falsePositives === null || result.absentRequests === 0n ? null : Number(result.falsePositives) / Number(result.absentRequests);
      rows.push(result); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, json) + '\n');
      console.log(`${row.label}: ${result.instructions.mean} endpoint instructions`);
    }
    // Profile small pure reads, then one reset/matched single CMS update.
    const diagnostics = FILTERS.map(([kind, name]) => ({kind, count: 8, miss: 50, batched: false, filtered: false, label: `${name}-scalar-8`}));
    diagnostics.push({kind: 1, count: 8, miss: 50, batched: true, filtered: false, label: 'counting-batch-8'},
      {kind: 3, count: 8, miss: 50, batched: true, filtered: false, label: 'binary-fuse-batch-8'},
      {kind: 0, count: 1, miss: 0, batched: false, filtered: false, label: 'count-min-estimate-1'});
    for (const row of diagnostics) {
      assert.ok(row.count <= 8); checkLookup(await lookup(actor, row, STARTS[0]), row, STARTS[0], baseline);
      const capture = async profile => traceCall(session, {canisterId: id, label: `${profile ? 'profile' : 'reference'}-${row.label}`, profile, expectedCalls: 1,
        invoke: async () => {const actual = await lookup(actor, row, STARTS[1]); checkLookup(actual, row, STARTS[1], baseline); return actual;}});
      const off = await capture(false), on = await capture(true);
      const offRow = executionRows(off, 'sketch_lookup', 1)[0], onRow = executionRows(on, 'sketch_lookup', 1)[0];
      assert.deepEqual(core(off.value), core(on.value));
      const observerInstructionDelta = BigInt(onRow.instructions) - BigInt(offRow.instructions);
      assert.equal(observerInstructionDelta, 0n);
      profiles.push({label: row.label, row, start: STARTS[1], profile: profileDetails(on), observerInstructionDelta,
        tracePath: on.tracePath, measurement: core(on.value), bodyCounter0: on.value.body_instructions,
        unprofiledCompanion: {tracePath: off.tracePath, measurement: core(off.value), bodyCounter0: off.value.body_instructions}});
    }
    const addProfile = {method: 'sketch_mutate', kind: 0, count: 1, batched: false, remove: false, label: 'count-min-add-1'};
    await actor.frequency_reset(); checkMutation(await mutate(actor, addProfile), addProfile, N); await actor.frequency_reset();
    const off = await traceCall(session, {canisterId: id, label: 'reference-count-min-add-1', expectedCalls: 1,
      invoke: async () => {const actual = await mutate(actor, addProfile); checkMutation(actual, addProfile, N); return actual;}});
    await actor.frequency_reset();
    const on = await traceCall(session, {canisterId: id, label: 'profile-count-min-add-1', profile: true, expectedCalls: 1,
      invoke: async () => {const actual = await mutate(actor, addProfile); checkMutation(actual, addProfile, N); return actual;}});
    assert.deepEqual(core(off.value), core(on.value));
    const delta = BigInt(executionRows(on, 'sketch_mutate', 1)[0].instructions) - BigInt(executionRows(off, 'sketch_mutate', 1)[0].instructions);
    assert.equal(delta, 0n); profiles.push({label: addProfile.label, profile: profileDetails(on), observerInstructionDelta: delta,
      tracePath: on.tracePath, measurement: core(on.value), bodyCounter0: on.value.body_instructions,
      unprofiledCompanion: {tracePath: off.tracePath, measurement: core(off.value), bodyCounter0: off.value.body_instructions},
      setup: 'Reset identical baseline before each captured mutation.'});
    await actor.frequency_reset(); await save(join(output, 'profiles.json'), profiles);

    for (const row of mutationRows()) {
      let model = baseline.clone(), end = N;
      if (isFrequency(row)) {
        await actor.frequency_reset(); checkMutation(await mutate(actor, row), row, N); await actor.frequency_reset();
      } else {
        checkStatus(await actor.sketch_status());
        const insert = {...row, remove: false}, remove = {...row, remove: true};
        checkMutation(await mutate(actor, insert), insert, N); checkMutation(await mutate(actor, remove), remove, N + row.count);
        if (row.remove) {
          let left = SAMPLES * row.count;
          while (left) {const count = Math.min(left, 1024), prefill = {...row, count, remove: false}; checkMutation(await mutate(actor, prefill), prefill, end); end += count; left -= count;}
          await verifyMembers(actor, row.kind, N, SAMPLES * row.count);
        }
      }
      await note({row: row.label, phase: 'before', outsideCapture: true, frequencyReset: isFrequency(row), countingOrCuckooEnd: end});
      const replies = [];
      const capture = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: SAMPLES,
        invoke: async () => {for (let sample = 0; sample < SAMPLES; sample++) {
          const actual = await mutate(actor, row); end = checkMutation(actual, row, end); replies.push(actual);
          if (isFrequency(row)) {if (row.kind === 1) model.merge(baseline); else model.addPrefix(row.count);}
        }}});
      const result = measures(row, capture, replies);
      if (isFrequency(row)) {result.frequencyValidation = await verifyFrequency(actor, model); await actor.frequency_reset(); await verifyFrequency(actor, baseline);}
      else {
        checkStatus(await actor.sketch_status(), row.kind === 2 ? end : N, row.kind === 3 ? end : N);
        result.originalMembersAfterCapture = await verifyOriginalMembers(actor, row.kind);
        if (!row.remove) {
          result.newMembershipValidation = await verifyMembers(actor, row.kind, N, SAMPLES * row.count);
          let left = SAMPLES * row.count;
          while (left) {const count = Math.min(left, 1024), cleanup = {...row, count, remove: true}; end = checkMutation(await mutate(actor, cleanup), cleanup, end); left -= count;}
        }
        else result.prefillMembershipValidated = SAMPLES * row.count;
        assert.equal(end, N); checkStatus(await actor.sketch_status());
        result.originalMembersAfterCleanup = await verifyOriginalMembers(actor, row.kind);
      }
      await note({row: row.label, phase: 'after', outsideCapture: true, admittedIntervalRestored: true, frequencyBaselineRestored: true});
      rows.push(result); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, json) + '\n');
    }
    assert.deepEqual(await snapshot(actor, baseline), initialState, 'Balanced mutations must restore fixed-input membership and frequency answers');
    const stages = await lifecycle(session, actor, id, normal, rejected, baseline);
    await save(join(output, 'lifecycle.json'), stages); await inspectCanister(session, id, {label: 'sketches-after-lifecycle'});
    assert.deepEqual(await sourceReceipt(), provenance, 'Fixture/host source changed during measurement');
    const result = {status: rejected ? 'PASS' : 'PASS_WITH_NOT_RUN_CHECK', population: N, sketchOwnerOnly: true,
      rows, profiles, lifecycle: stages, baselineRestorationChecked: true, provenance, setup, artifacts: {normal: normal.receipt, reject: rejected?.receipt ?? null}};
    await save(join(output, 'results.json'), result); await writeFile(join(output, 'results.md'), report(result), {flag: 'wx'});
    console.log(`${result.status}: ${rows.length} rows, ${profiles.length} profiles, sketch owner only`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), completedRows: rows, completedProfiles: profiles,
      setup, provenance, artifacts: {normal: normal?.receipt, reject: rejected?.receipt}}); throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) await main(process.argv.slice(2));
