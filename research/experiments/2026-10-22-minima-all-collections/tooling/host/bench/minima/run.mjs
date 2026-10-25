#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, readdir, stat, writeFile} from 'node:fs/promises';
import {basename, dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, inspectCanister, json, traceCall} from './measurement.mjs';
import {createWireActor, encodeWireInit} from '../../ver1/tools/wire-client.mjs';
import {verifyBuild} from '../../rrt/bench/chat-rsx/scripts/verify-build.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const POPULATION = 100_000n, MASK64 = (1n << 64n) - 1n, SAMPLES = 32;
const VALUE_XOR = 0xd6e8_feb8_6659_fd93n;
const KINDS = ['fixed-vec', 'slot-arena', 'bitmap', 'frozen-hash', 'frozen-sorted',
  'hylix-map', 'hylix-vec', 'hylix-set', 'nyxus-map', 'prefix-sums', 'frozen-hash-set'];
const PATTERNS = ['repeat', 'neighbor', 'distant', 'missing'];
const MISSING = new Set([2, 3, 4, 5, 7, 8, 10]);
const MUTABLE = new Set([0, 1, 5, 6, 8]);
const SCANNABLE = [0, 4, 5, 6, 8];
const STARTS = Array.from({length: SAMPLES}, (_, sample) => (BigInt(sample + 1) * 7919n + 17n) % POPULATION);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

export function value(index) {
  index &= MASK64;
  return (((index << 17n) | (index >> 47n)) & MASK64) ^ VALUE_XOR;
}

function prefixBefore(end) {
  const cycles = end / 17n, tail = end % 17n;
  return cycles * 153n + tail * (tail + 1n) / 2n;
}

export function prefixRange(index) {
  const end = index + 4096n < POPULATION ? index + 4096n : POPULATION;
  return prefixBefore(end) - prefixBefore(index);
}

function indices(pattern, start, count) {
  return Array.from({length: count}, (_, offset) => pattern === 0 ? start % POPULATION :
    (start + BigInt(offset) * (pattern === 1 ? 1n : 104729n)) % POPULATION);
}

export function expected(row, start, replacements = new Map()) {
  if (row.method === 'hll_observe') return {checksum: row.newItems ? null : 0n, found: BigInt(row.count), misses: 0n};
  if (row.method === 'modify') return {checksum: modifiedValue(start), found: 1n, misses: 0n};
  if (row.method === 'scan') {
    let checksum = 0n, found = 0n;
    const begin = start % POPULATION;
    for (let index = begin; index < begin + BigInt(row.count) && index < POPULATION; index++) {
      checksum = (checksum + value(index)) & MASK64; found++;
    }
    return {checksum, found, misses: 0n};
  }
  let checksum = 0n, found = 0n, misses = 0n;
  const ids = indices(row.pattern ?? 2, start, row.count);
  for (let offset = 0; offset < ids.length; offset++) {
    const index = ids[offset];
    const missing = row.method === 'bloom_lookup'
      ? (start + BigInt(offset) * 37n) % 100n < BigInt(row.missPercent)
      : row.pattern === 3;
    if (missing) {misses++; continue;}
    const item = row.method === 'bloom_lookup' ? value(index) : row.kind === 9 ? prefixRange(index) :
      row.kind === 2 || row.kind === 7 || row.kind === 10 ? 1n :
      MUTABLE.has(row.kind) && replacements.has(index) ? replacements.get(index) : value(index);
    checksum = (checksum + item) & MASK64;
    found++;
  }
  return {checksum, found, misses};
}

function checkMeasurement(actual, row, start, replacements) {
  const wanted = expected(row, start, replacements);
  if (wanted.checksum === null) assert.ok(BigInt(actual.checksum) >= 0n && BigInt(actual.checksum) <= BigInt(row.count));
  else assert.equal(BigInt(actual.checksum), wanted.checksum, `${row.label}: checksum at ${start}`);
  assert.equal(BigInt(actual.found), wanted.found, `${row.label}: found at ${start}`);
  assert.ok(BigInt(actual.body_instructions) > 0n, `${row.label}: missing body Counter0`);
  const exact = BigInt(actual.exact_lookups);
  const noExact = ['hll_observe', 'modify', 'scan'].includes(row.method);
  if (noExact) assert.equal(exact, 0n);
  else if (row.method !== 'bloom_lookup' || !row.filtered) assert.equal(exact, BigInt(row.count));
  else assert.ok(exact >= wanted.found && exact <= BigInt(row.count), `${row.label}: exact lookup count`);
  return {...wanted, exactLookups: exact, excessExactLookups: noExact ? 0n : exact - wanted.found};
}

export function matrix() {
  const rows = [];
  for (let kind = 0; kind < KINDS.length; kind++) {
    for (const count of [1, 32]) {
      for (const pattern of [0, 1, 2, ...(MISSING.has(kind) ? [3] : [])]) {
        rows.push({method: 'lookup', kind, count, pattern, grouped: false,
          label: `${KINDS[kind]}-${PATTERNS[pattern]}-${count}-scalar`});
      }
    }
  }
  for (const kind of [0, 2]) {
    for (const pattern of [0, 1, 2, ...(kind === 2 ? [3] : [])]) {
      rows.push({method: 'lookup', kind, count: 32, pattern, grouped: true,
        label: `${KINDS[kind]}-${PATTERNS[pattern]}-32-grouped`});
    }
  }
  for (const count of [1, 100]) {
    for (const missPercent of [0, 50, 90, 99]) {
      for (const mode of ['baseline', 'scalar', 'grouped']) {
        rows.push({method: 'bloom_lookup', count, missPercent, grouped: mode === 'grouped',
          filtered: mode !== 'baseline', label: `bloom-${missPercent}miss-${count}-${mode}`});
      }
    }
  }
  for (const precision of [12, 14, 16]) {
    for (const count of [1, 1000]) {
      for (const newItems of [false, true]) {
        for (const batched of [false, true]) {
          rows.push({method: 'hll_observe', precision, count, batched, newItems,
            label: `hll-p${precision}-${newItems ? 'new' : 'duplicate'}-${count}-${batched ? 'batch' : 'scalar'}`});
        }
      }
    }
  }
  for (const kind of SCANNABLE) {
    for (const count of [32, 1024, 4096]) rows.push({method: 'scan', kind, count,
      label: `${KINDS[kind]}-scan-${count}`});
  }
  return rows;
}

export function profileCases(rows = matrix()) {
  const labels = ['fixed-vec-distant-1-scalar', 'frozen-hash-distant-1-scalar',
    'frozen-sorted-distant-1-scalar', 'bitmap-distant-1-scalar', 'frozen-hash-set-distant-1-scalar',
    'fixed-vec-repeat-32-scalar', 'frozen-hash-repeat-32-scalar', 'frozen-sorted-repeat-32-scalar',
    'bitmap-repeat-32-scalar', 'fixed-vec-distant-32-grouped', 'bitmap-distant-32-grouped',
    'fixed-vec-scan-32', 'frozen-sorted-scan-32', 'hll-p12-duplicate-1-scalar'];
  const selected = labels.map(label => {
    const row = rows.find(row => row.label === label);
    assert.ok(row, `Missing diagnostic scenario ${label}`);
    return row;
  });
  for (const [source, label] of [
    ['bloom-99miss-100-scalar', 'bloom-99miss-32-scalar'],
    ['bloom-99miss-100-grouped', 'bloom-99miss-32-grouped'],
    ['hll-p16-duplicate-1000-batch', 'hll-p16-duplicate-32-batch'],
  ]) {
    const row = rows.find(row => row.label === source);
    assert.ok(row, `Missing diagnostic source ${source}`);
    selected.push({...row, count: 32, label});
  }
  assert.ok(selected.every(row => row.count <= 32), 'Diagnostic profiles must remain bounded');
  return selected;
}

function modifiedValue(index) {
  return value(index) ^ 0x0123_4567_89ab_cdefn;
}

function startsFor(row) {
  return row.method !== 'hll_observe' ? STARTS : row.newItems
    ? STARTS.map((_, sample) => 200_000n + BigInt(sample * row.count))
    : STARTS.map(start => start % (POPULATION - BigInt(row.count) + 1n));
}

function invoke(actor, row, start) {
  if (row.method === 'hll_observe') return actor.hll_observe(row.precision, start, row.count, row.batched);
  if (row.method === 'scan') return actor.scan(row.kind, start, row.count);
  if (row.method === 'modify') return actor.modify(row.kind, start, modifiedValue(start));
  return row.method === 'lookup'
    ? actor.lookup(row.kind, row.pattern, start, row.count, row.grouped)
    : actor.bloom_lookup(start, row.count, row.missPercent, row.grouped, row.filtered);
}

function meanDecimal(total, count) {
  const denominator = BigInt(count), whole = total / denominator;
  const fraction = ((total % denominator) * 100_000_000n / denominator).toString().padStart(8, '0').replace(/0+$/, '');
  return whole.toString() + (fraction ? '.' + fraction : '');
}

export function stats(values) {
  assert.ok(values.length);
  const exact = values.map(BigInt), total = exact.reduce((sum, item) => sum + item, 0n);
  return {samples: exact.length, total, min: exact.reduce((a, b) => a < b ? a : b),
    max: exact.reduce((a, b) => a > b ? a : b), mean: meanDecimal(total, exact.length),
    meanNumerator: total, meanDenominator: exact.length};
}

export function executionRows(measurement, method, calls) {
  assert.equal(measurement.summary.instructionTotalsComplete, true);
  assert.equal(measurement.summary.memoryDetailsComplete, true);
  const rows = measurement.summary.rows.filter(row => row.category === 'replicated');
  assert.equal(rows.length, calls, 'Expected one complete update execution per submitted call');
  assert.equal(measurement.summary.groups.query.executions, 0);
  for (const row of rows) {
    assert.equal(row.function, `canister_update ${method}`);
    assert.equal(row.attempt.status, 'completed');
    assert.equal(row.disposition.state, 'committed');
  }
  return rows;
}

function summarizeRow(row, measurement, replies, models) {
  const executions = executionRows(measurement, row.method, SAMPLES);
  const sum = key => models.reduce((total, model) => total + model[key], 0n);
  return {...row, samples: SAMPLES, starts: startsFor(row), requestedItems: row.count * SAMPLES,
    instructions: stats(executions.map(item => item.instructions)),
    bodyCounter0: stats(replies.map(item => item.body_instructions)),
    replies,
    heapPageFees: stats(executions.map(item => item.pageAccessInstructions)),
    accessedHeapRegions: stats(executions.map(item => item.accessedPages)),
    dirtyHeapRegions: stats(executions.map(item => item.dirtyPages)),
    exactLookups: stats(replies.map(item => item.exact_lookups)),
    registerIncreases: row.method === 'hll_observe' ? stats(replies.map(item => item.checksum)) : null,
    found: sum('found'), misses: sum('misses'),
    realizedMissPercent: meanDecimal(sum('misses') * 100n, row.count * SAMPLES),
    excessExactLookups: sum('excessExactLookups'),
    filterFalsePositives: row.method === 'bloom_lookup' && row.filtered ? sum('excessExactLookups') : null,
    tracePath: measurement.tracePath, cycleDebit: measurement.metadata.cycleDebit,
    hostMillis: measurement.hostMillis,
    scope: 'Complete update endpoint instructions. Body Counter0 and observed heap tracking are separate; no baseline subtraction.'};
}

export function profileDetails(measurement) {
  const profiles = measurement.trace.executions.filter(row => row.instruction_profile).map(row => {
    const profile = row.instruction_profile;
    assert.equal(profile.truncated, false, 'Truncated profile preserved; qualification fails');
    assert.equal(profile.page_details_truncated, false);
    assert.equal(profile.stack_details_truncated, false);
    assert.equal(profile.ledger.reconciled, true);
    assert.equal(BigInt(profile.ledger.reported_instructions), BigInt(row.instructions));
    assert.equal(BigInt(profile.ledger.unexplained_instructions), 0n);
    return {sequence: row.sequence_number, instructions: row.instructions, ledger: profile.ledger,
      rules: profile.rules, apiCalls: profile.api_calls, pageCharges: profile.page_charges,
      limitations: profile.limitations, truncated: profile.truncated,
      pageDetailsTruncated: profile.page_details_truncated, stackDetailsTruncated: profile.stack_details_truncated};
  });
  assert.equal(profiles.length, 1, 'Exactly one execution must have a bounded profile');
  return profiles[0];
}

function deref(schema, iface) {
  for (let left = Object.keys(iface.types).length + 1; schema.k === 'ref'; left--) {
    assert.ok(left && Object.hasOwn(iface.types, schema.name), 'Invalid Wire reference');
    schema = iface.types[schema.name];
  }
  return schema;
}

function checkShape(schema, wanted, iface) {
  const actual = deref(schema, iface);
  assert.equal(actual.k, wanted.k);
  if (wanted.bits) assert.equal(actual.bits, wanted.bits);
  if (wanted.items) {
    assert.equal(actual.items.length, wanted.items.length);
    actual.items.forEach((item, index) => checkShape(item, wanted.items[index], iface));
  }
  if (wanted.item) checkShape(actual.item, wanted.item, iface);
  if (wanted.fields) {
    assert.deepEqual(actual.fields.map(field => field.name), Object.keys(wanted.fields));
    for (const field of actual.fields) checkShape(field.value, wanted.fields[field.name], iface);
  }
}

function checkInterface(iface) {
  assert.equal(iface.format, 'cdk-rsx-wire-v1');
  const u = bits => ({k: 'u', bits}), unit = {k: 'unit'}, bool = {k: 'bool'};
  const tuple = (...items) => ({k: 'tuple', items});
  const measurement = {k: 'record', fields: {checksum: u(64), found: u(64), body_instructions: u(64), exact_lookups: u(64)}};
  const hll = {k: 'record', fields: {estimate: {k: 'float', bits: 64}, nominal_relative_error: {k: 'float', bits: 64},
    zero_registers: u(32), saturated: bool, body_instructions: u(64)}};
  const expectedMethods = {
    noop: ['update', unit, unit], seed: ['update', tuple(u(64), u(32)), unit],
    freeze: ['update', unit, unit], lookup: ['update', tuple(u(8), u(8), u(64), u(32), bool), measurement],
    replace: ['update', tuple(u(64), u(64), bool), unit],
    snapshot: ['query', tuple(u(64)), {k: 'list', item: u(64)}],
    reuse_slot: ['update', unit, {k: 'list', item: u(64)}],
    bloom_lookup: ['update', tuple(u(64), u(32), u(8), bool, bool), measurement],
    hll_estimate: ['update', tuple(u(8)), hll],
    hll_observe: ['update', tuple(u(8), u(64), u(32), bool), measurement],
    hll_reset: ['update', tuple(u(8)), unit],
    scan: ['update', tuple(u(8), u(64), u(32)), measurement],
    modify: ['update', tuple(u(8), u(64), u(64)), measurement],
    layout: ['query', unit, {k: 'list', item: u(64)}],
  };
  for (const [name, [mode, request, response]] of Object.entries(expectedMethods)) {
    const method = iface.methods.find(method => method.name === name);
    assert.ok(method, `Missing expected Wire method ${name}`);
    assert.equal(method.mode, mode);
    checkShape(method.request, request, iface);
    checkShape(method.response, response, iface);
  }
}

export async function loadArtifact({artifact, wasm, iface, manifest}, label) {
  if (artifact) {
    assert.ok(!wasm && !iface && !manifest, 'Use an artifact directory or an explicit Wasm/interface pair');
    const selected = resolve(artifact);
    if ((await stat(selected)).isDirectory()) {
      const candidates = (await readdir(selected)).filter(name => name.endsWith('.manifest.json'));
      assert.equal(candidates.length, 1, `${label}: directory must contain exactly one prepared manifest`);
      manifest = join(selected, candidates[0]);
      const stem = manifest.slice(0, -'.manifest.json'.length);
      wasm = stem + '.wasm'; iface = stem + '.wire.json';
    } else {
      assert.ok(selected.endsWith('.wasm'), `${label}: artifact must be a prepared directory or .wasm`);
      wasm = selected; iface = selected.slice(0, -5) + '.wire.json';
      manifest = selected.slice(0, -5) + '.manifest.json';
    }
  }
  assert.ok(wasm && iface, `${label}: supply --artifact or both --wasm and --iface`);
  wasm = resolve(wasm); iface = resolve(iface);
  manifest = resolve(manifest ?? wasm.slice(0, -'.wasm'.length) + '.manifest.json');
  const parsed = JSON.parse(await readFile(manifest, 'utf8'));
  assert.equal(parsed.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(parsed.sourceUnchangedDuringBuild, true);
  // Inspect records before the generic verifier opens any referenced input.
  // This user-owned document is expressly outside the experiment's authority.
  function guard(value) {
    if (!value || typeof value !== 'object') return;
    if (typeof value.path === 'string') assert.notEqual(basename(value.path), 'game_of_compute_and_memory.md');
    for (const item of Object.values(value)) if (item && typeof item === 'object') guard(item);
  }
  guard(parsed);
  const checked = await verifyBuild(manifest);
  const wasmBytes = await readFile(wasm), interfaceBytes = await readFile(iface);
  assert.equal(sha(wasmBytes), parsed.wasmSha256);
  assert.ok(parsed.outputs.some(output => resolve(output.path) === iface && output.sha256 === sha(interfaceBytes)),
    `${label}: interface is not a verified output of this artifact`);
  const wire = JSON.parse(interfaceBytes);
  checkInterface(wire);
  return {wasm: wasmBytes, iface: wire, init: encodeWireInit(wire, []), receipt: {
    label, wasmPath: wasm, interfacePath: iface, manifestPath: manifest, manifestSha256: sha(await readFile(manifest)),
    wasmSha256: sha(wasmBytes), interfaceSha256: sha(interfaceBytes), filesChecked: checked.filesChecked,
    commit: parsed.commit, features: parsed.features, sourceUnchangedDuringBuild: true}};
}

async function sourceReceipt() {
  const files = ['run.mjs', 'README.md', 'measurement.mjs', 'pic-http.mjs',
    '../../ver1/tools/wire-client.mjs', '../../ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs',
    '../../rrt/bench/chat-rsx/scripts/verify-build.mjs', '../../rrt/bench/chat-rsx/package-lock.json',
    'src/lib.rs', 'src/api.rs', 'src/tables/mod.rs'];
  return Object.fromEntries(await Promise.all(files.map(async name => {
    const path = resolve(HERE, name), bytes = await readFile(path);
    return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
  })));
}

function checkHll(actual, precision, cardinality = POPULATION) {
  const trueCardinality = Number(cardinality), estimate = Number(actual.estimate);
  assert.ok(Number.isFinite(estimate) && estimate > 0, 'HLL estimate must be finite and positive');
  const trueRelativeError = (estimate - trueCardinality) / trueCardinality;
  assert.ok(Math.abs(trueRelativeError) <= 0.1, 'HLL exceeds the conservative 10% observed-accuracy bound');
  assert.equal(actual.saturated, false);
  assert.ok(Number.isInteger(actual.zero_registers) && actual.zero_registers >= 0 && actual.zero_registers <= 2 ** precision);
  assert.ok(Math.abs(actual.nominal_relative_error - 1.04 / Math.sqrt(2 ** precision)) <= 1e-12);
  assert.ok(BigInt(actual.body_instructions) > 0n);
  return {precision, trueCardinality, estimate, nominalRelativeError: actual.nominal_relative_error,
    trueRelativeError, zeroRegisters: actual.zero_registers, saturated: actual.saturated,
    qualification: 'Observed accuracy on this input, with a conservative 10% bound; nominal error is not a deterministic guarantee.'};
}

function checkLayout(values) {
  const names = ['population', 'fixedVec', 'slotArena', 'bitmap', 'frozenHash', 'frozenSorted',
    'prefix', 'bloom', 'hll12', 'hll14', 'hll16', 'totalArenaAllocated', 'frozenHashSet'];
  assert.equal(values.length, names.length);
  assert.equal(BigInt(values[0]), POPULATION);
  const counts = Object.fromEntries(names.map((name, index) => [name, BigInt(values[index])]));
  const collections = Object.fromEntries(names.filter(name => name !== 'population' && name !== 'totalArenaAllocated').map(name => [name,
    {blocks: counts[name], reservedBytes: counts[name] * 65_536n}]));
  const known = Object.values(collections).reduce((sum, item) => sum + item.blocks, 0n);
  assert.ok(known <= counts.totalArenaAllocated);
  return {population: counts.population, collections, totalArenaAllocatedBlocksIncludingHylix: counts.totalArenaAllocated,
    totalLivePayloadBytes: counts.totalArenaAllocated * 65_536n,
    scope: 'Whole reserved payload blocks; excludes retained Root/authority/directories. Total includes Hylix virtual blocks. Physical block zero is additional; free physical blocks/high-water are separate.'};
}

async function sampleAll(actor, replacements = new Map(), hllCardinality = POPULATION) {
  const result = [];
  for (const index of [0n, 255n, 256n, 4095n, 4096n, 50_000n, POPULATION - 1n]) {
    const current = replacements.get(index) ?? value(index);
    const snapshot = await actor.snapshot(index);
    assert.deepEqual(snapshot.map(BigInt), [POPULATION, current, current, current]);
    const kinds = [];
    for (let kind = 0; kind < KINDS.length; kind++) {
      const row = {label: `lifecycle-${KINDS[kind]}`, method: 'lookup', kind, pattern: 0, count: 1, grouped: false};
      const actual = await invoke(actor, row, index);
      checkMeasurement(actual, row, index, replacements);
      kinds.push({kind, checksum: actual.checksum, found: actual.found});
    }
    const bloom = {label: 'lifecycle-bloom', method: 'bloom_lookup', count: 100,
      missPercent: 50, grouped: true, filtered: true};
    const actualBloom = await invoke(actor, bloom, index);
    checkMeasurement(actualBloom, bloom, index);
    result.push({index, snapshot, kinds, bloom: {checksum: actualBloom.checksum, found: actualBloom.found}});
  }
  const hll = [];
  for (const precision of [12, 14, 16]) hll.push(checkHll(await actor.hll_estimate(precision), precision, hllCardinality));
  return {entries: result, hll};
}

async function lifecycle(session, id, actor, artifact, rejectedArtifact) {
  const stages = [], upgrade = selected => session.pic.upgradeCanister({canisterId: id,
    wasm: gzipSync(selected.wasm), arg: selected.init,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const reused = await actor.reuse_slot();
  assert.deepEqual(reused.map(BigInt), [POPULATION, 1n, POPULATION, 2n, 0n, 456n]);
  const before = await sampleAll(actor);
  await upgrade(artifact);
  assert.deepEqual(await sampleAll(actor), before);
  const layoutAfterKeep = checkLayout(await actor.layout());
  const reusedAfterKeep = await actor.reuse_slot();
  assert.deepEqual(reusedAfterKeep.map(BigInt), [POPULATION, 3n, POPULATION, 4n, 0n, 456n]);
  stages.push({name: 'same-wasm-keep', status: 'PASS', samples: before, reused, reusedAfterKeep, layoutAfterKeep});
  if (rejectedArtifact) {
    await assert.rejects(() => upgrade(rejectedArtifact), /root catalog rejected[\s\S]*CanisterCalledTrap/);
    assert.deepEqual(await sampleAll(actor), before);
    stages.push({name: 'incompatible-contract-upgrade-rollback', status: 'PASS'});
  } else stages.push({name: 'incompatible-contract-upgrade-rollback', status: 'NOT_RUN', reason: 'No --reject-artifact supplied'});

  const changedIndex = 4096n, changedValue = 0x1357_9bdf_2468_ace0n;
  await assert.rejects(() => actor.replace(changedIndex, changedValue, true), /Minima rollback probe/);
  assert.deepEqual(await sampleAll(actor), before);
  stages.push({name: 'trapped-replacement-rollback', status: 'PASS'});
  await actor.replace(changedIndex, changedValue, false);
  const changed = await sampleAll(actor, new Map([[changedIndex, changedValue]]));
  await upgrade(artifact);
  assert.deepEqual(await sampleAll(actor, new Map([[changedIndex, changedValue]])), changed);
  await actor.replace(changedIndex, value(changedIndex), false);
  assert.deepEqual(await sampleAll(actor), before);
  await upgrade(artifact);
  assert.deepEqual(await sampleAll(actor), before);
  stages.push({name: 'committed-replacement-keep-and-original-value-restore', status: 'PASS', changedIndex, changedValue});
  const hllUpdates = [];
  for (const precision of [12, 14, 16]) {
    const added = await actor.hll_observe(precision, 200_000n, 1000, true);
    assert.equal(BigInt(added.found), 1000n);
    assert.equal(BigInt(added.exact_lookups), 0n);
    assert.ok(BigInt(added.checksum) >= 0n && BigInt(added.checksum) <= 1000n);
    const duplicate = await actor.hll_observe(precision, 200_000n, 1000, false);
    assert.equal(BigInt(duplicate.checksum), 0n);
    assert.equal(BigInt(duplicate.found), 1000n);
    assert.equal(BigInt(duplicate.exact_lookups), 0n);
    hllUpdates.push({precision, addedRegisterIncreases: added.checksum});
  }
  const afterNew = await sampleAll(actor, new Map(), POPULATION + 1000n);
  await upgrade(artifact);
  assert.deepEqual(await sampleAll(actor, new Map(), POPULATION + 1000n), afterNew);
  for (const precision of [12, 14, 16]) {
    const duplicate = await actor.hll_observe(precision, 200_000n, 1000, true);
    assert.equal(BigInt(duplicate.checksum), 0n);
    assert.equal(BigInt(duplicate.found), 1000n);
    assert.equal(BigInt(duplicate.exact_lookups), 0n);
  }
  assert.deepEqual(await sampleAll(actor, new Map(), POPULATION + 1000n), afterNew);
  stages.push({name: 'new-hll-batch-idempotency-and-keep', status: 'PASS', hllUpdates, hll: afterNew.hll});
  return stages;
}

function reportMarkdown(result) {
  const lines = ['# Minima complete endpoint measurements', '',
    'Each row is 32 fresh update calls after one warmup. Count is work inside each call. No no-op subtraction.', '',
    '| Row | Count | Endpoint instructions mean | Min | Max | Body Counter0 mean | Heap fees mean | Heap access/dirty regions mean |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |'];
  for (const row of result.rows) lines.push(`| ${row.label} | ${row.count ?? 0} | ${row.instructions.mean} | ${row.instructions.min} | ${row.instructions.max} | ${row.bodyCounter0?.mean ?? '—'} | ${row.heapPageFees.mean} | ${row.accessedHeapRegions.mean}/${row.dirtyHeapRegions.mean} |`);
  lines.push('', 'Bloom rows include host-selected requests but all hashing, preparation and grouping execute inside the guest endpoint.', '',
    '| Bloom row | Realized misses % | Exact lookups | Found | Excess exact lookups | Filter false positives |',
    '| --- | ---: | ---: | ---: | ---: | ---: |');
  for (const row of result.rows.filter(row => row.method === 'bloom_lookup')) lines.push(`| ${row.label} | ${row.realizedMissPercent} | ${row.exactLookups.total} | ${row.found} | ${row.excessExactLookups} | ${row.filterFalsePositives ?? '—'} |`);
  lines.push('', '| HLL row | Actual register increases | Final true cardinality | Final estimate | True relative error |',
    '| --- | ---: | ---: | ---: | ---: |');
  for (const row of result.rows.filter(row => row.method.startsWith('hll_'))) {
    const accuracy = row.accuracy;
    lines.push(`| ${row.label} | ${row.registerIncreases?.total ?? '—'} | ${accuracy.trueCardinality} | ${accuracy.estimate} | ${accuracy.trueRelativeError} |`);
  }
  lines.push('', 'New HLL rows reset to the same 100k baseline, warm one duplicate, and observe the same 32 disjoint key batches per precision/count/mode. Reset and final estimation are outside traces. Scalar counts increase events; batch counts distinct registers changed per call. Final estimate summaries must match between modes.');
  lines.push('', 'Heap regions are the trace’s observed aligned 64 KiB tracking regions. They are not a stable-page trace.', '',
    'Prefix sums are standalone range-aggregation rows, not point-map comparisons. Body Counter0 excludes generated wrapper/cleanup work and is never substituted for endpoint totals.', '',
    `Lifecycle: ${result.lifecycle.map(stage => `${stage.name}: ${stage.status}`).join('; ')}.`, '',
    'Raw compressed traces and their completeness/profile receipts are retained under `traces/`. Profiles report full ledgers, API calls, rules and page charges separately from the 32-call rows.', '');
  return lines.join('\n');
}

export function selfTest() {
  assert.ok(!STARTS.includes(431n), 'Mutation warmup must be outside the measured index series');
  assert.equal(value(0n), VALUE_XOR);
  assert.equal(value(1n), VALUE_XOR ^ (1n << 17n));
  assert.equal(value(MASK64), MASK64 ^ VALUE_XOR);
  for (const index of [0n, 1n, 16n, 17n, 4095n, 95_904n, 99_999n]) {
    let slow = 0n;
    for (let at = index; at < index + 4096n && at < POPULATION; at++) slow += at % 17n + 1n;
    assert.equal(prefixRange(index), slow);
  }
  const rows = matrix();
  assert.equal(rows.length, 150);
  for (const row of rows) {
    assert.ok(!row.grouped || row.method === 'bloom_lookup' || row.kind === 0 || row.kind === 2);
    assert.ok(row.pattern !== 3 || MISSING.has(row.kind));
    for (const start of startsFor(row)) {
      const model = expected(row, start);
      if (row.method === 'scan') assert.ok(model.found > 0n && model.found <= BigInt(row.count));
      else assert.equal(model.found + model.misses, BigInt(row.count));
      assert.ok(model.checksum === null || model.checksum >= 0n && model.checksum <= MASK64);
      if (row.method === 'bloom_lookup' && row.count === 100) assert.equal(model.misses, BigInt(row.missPercent));
      if (row.method === 'hll_observe') assert.ok(row.newItems ? start >= 200_000n : start + BigInt(row.count) <= POPULATION);
    }
  }
  const repeat = {method: 'lookup', kind: 0, count: 32, pattern: 0};
  assert.equal(expected(repeat, 7n).checksum, (32n * value(7n)) & MASK64);
  assert.equal(expected(repeat, 7n, new Map([[7n, 9n]])).checksum, 288n);
  assert.equal(expected({...repeat, kind: 3}, 7n, new Map([[7n, 9n]])).checksum, (32n * value(7n)) & MASK64);
  assert.equal(expected({...repeat, kind: 2}, 7n).checksum, 32n);
  assert.equal(expected({...repeat, kind: 10}, 7n).checksum, 32n);
  assert.deepEqual(expected({...repeat, kind: 3, pattern: 3}, 7n), {checksum: 0n, found: 0n, misses: 32n});
  assert.deepEqual(expected({...repeat, kind: 10, pattern: 3}, 7n), {checksum: 0n, found: 0n, misses: 32n});
  assert.equal(meanDecimal(33n, 32), '1.03125');
  assert.equal(expected({method: 'hll_observe', count: 1000, newItems: false}, 431n).checksum, 0n);
  assert.equal(expected({method: 'hll_observe', count: 1000, newItems: true}, 200_000n).checksum, null);
  assert.deepEqual(expected({method: 'scan', kind: 0, count: 4096}, POPULATION - 1n),
    {checksum: value(POPULATION - 1n), found: 1n, misses: 0n});
  assert.equal(expected({method: 'modify', kind: 0, count: 1}, 431n).checksum, modifiedValue(431n));
  const diagnostics = profileCases(rows);
  assert.equal(diagnostics.length, 17);
  assert.equal(new Set(diagnostics.map(row => row.label)).size, diagnostics.length);
  for (const row of diagnostics) {
    for (const start of startsFor(row)) {
      const model = expected(row, start);
      assert.equal(model.found + model.misses, BigInt(row.count));
    }
  }
  return {status: 'PASS', rows: rows.length, starts: STARTS.length, diagnosticProfiles: diagnostics.length,
    checks: ['u64 rotate/xor/wrapping sums', 'prefix closed form vs loop', 'all matrix oracle bounds',
      'exact within-call Bloom miss counts', 'missing/grouped eligibility', 'mutable vs frozen replacement model',
      'HLL duplicate/new key separation', 'bounded end-of-range scan', 'replacement mutation value',
      'FrozenHashSet exact membership/misses', 'diagnostic profiles bounded to 32 items']};
}

function options(argv) {
  const result = {};
  for (let index = 0; index < argv.length; index++) {
    const match = /^--([a-z-]+)(?:=(.*))?$/.exec(argv[index]);
    assert.ok(match, `Unexpected argument ${argv[index]}`);
    const name = match[1];
    assert.ok(['artifact', 'wasm', 'iface', 'manifest', 'reject-artifact', 'out', 'pocket-ic', 'self-test', 'help'].includes(name), `Unknown option --${name}`);
    assert.ok(!Object.hasOwn(result, name), `Repeated option --${name}`);
    result[name] = ['self-test', 'help'].includes(name) ? true : match[2] ?? argv[++index];
    assert.ok(result[name] !== undefined && result[name] !== '', `Missing --${name} value`);
  }
  return result;
}

async function main(argv) {
  const args = options(argv);
  if (args.help) {
    console.log('node bench/minima/run.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY [--reject-artifact DIR]\n' +
      '  or --wasm PREPARED.wasm --iface PREPARED.wire.json [--manifest PREPARED.manifest.json]\n' +
      '  --self-test checks the host model without a server or artifacts.');
    return;
  }
  const hostChecks = selfTest();
  if (args['self-test']) {console.log(JSON.stringify(hostChecks, json, 2)); return;}
  assert.ok(args.out && args['pocket-ic'], 'Required: --out NEW_DIR and --pocket-ic BINARY');
  const output = resolve(args.out);
  await mkdir(dirname(output), {recursive: true});
  await mkdir(output);
  const rows = [], profiles = [], checks = [];
  let session, artifact, rejectedArtifact, provenance;
  try {
    provenance = await sourceReceipt();
    await save(join(output, 'host-receipt.json'), {started: new Date().toISOString(), argv, node: process.version,
      provenance, hostChecks, population: POPULATION, seedBatch: 1000, samples: SAMPLES, starts: STARTS});
    artifact = await loadArtifact({artifact: args.artifact, wasm: args.wasm, iface: args.iface, manifest: args.manifest}, 'normal');
    if (args['reject-artifact']) rejectedArtifact = await loadArtifact({artifact: args['reject-artifact']}, 'reject-contract');
    if (rejectedArtifact) assert.notEqual(rejectedArtifact.receipt.wasmSha256, artifact.receipt.wasmSha256);
    await save(join(output, 'artifacts.json'), {normal: artifact.receipt, reject: rejectedArtifact?.receipt ?? null});
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    session = await createSession({outputDir: output, binaryPath: resolve(args['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 1_000_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: gzipSync(artifact.wasm), arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    // Tracing remains off for all 100 committed population calls and freeze.
    for (let start = 0n; start < POPULATION; start += 1000n) await actor.seed(start, 1000);
    await actor.freeze();
    checks.push('100 committed seed calls plus freeze');
    await save(join(output, 'layout-after-freeze.json'), checkLayout(await actor.layout()));
    await save(join(output, 'population-samples.json'), await sampleAll(actor));
    await inspectCanister(session, id, {label: 'populated'});

    await actor.noop();
    const noop = await traceCall(session, {canisterId: id, label: 'noop-32-fresh', expectedCalls: SAMPLES,
      invoke: async () => {for (let sample = 0; sample < SAMPLES; sample++) await actor.noop();}});
    const noopExecutions = executionRows(noop, 'noop', SAMPLES);
    rows.push({label: 'noop-32-fresh', method: 'noop', count: 0, samples: SAMPLES,
      instructions: stats(noopExecutions.map(item => item.instructions)),
      heapPageFees: stats(noopExecutions.map(item => item.pageAccessInstructions)),
      accessedHeapRegions: stats(noopExecutions.map(item => item.accessedPages)),
      dirtyHeapRegions: stats(noopExecutions.map(item => item.dirtyPages)), tracePath: noop.tracePath});
    await appendFile(join(output, 'rows.jsonl'), JSON.stringify(rows.at(-1), json) + '\n');

    const scenarios = matrix(), hllFinalStates = new Map();
    await writeFile(join(output, 'setup.jsonl'), '', {flag: 'wx'});
    for (const row of scenarios) {
      const starts = startsFor(row);
      if (row.method === 'hll_observe' && row.newItems) {
        await actor.hll_reset(row.precision);
        await appendFile(join(output, 'setup.jsonl'), JSON.stringify({row: row.label,
          operation: 'hll_reset', precision: row.precision, phase: 'before', population: POPULATION}, json) + '\n');
        const warm = {...row, newItems: false, count: 1};
        checkMeasurement(await invoke(actor, warm, 431n), warm, 431n);
      } else checkMeasurement(await invoke(actor, row, starts[0]), row, starts[0]);
      const replies = [], models = [];
      const measurement = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: SAMPLES,
        invoke: async () => {
          for (const start of starts) {
            const actual = await invoke(actor, row, start);
            models.push(checkMeasurement(actual, row, start)); replies.push(actual);
          }
        }});
      const summary = summarizeRow(row, measurement, replies, models);
      if (row.method === 'hll_observe') {
        summary.accuracy = checkHll(await actor.hll_estimate(row.precision), row.precision,
          POPULATION + (row.newItems ? BigInt(SAMPLES * row.count) : 0n));
        if (row.newItems) {
          const key = `${row.precision}/${row.count}`;
          if (hllFinalStates.has(key)) assert.deepEqual(summary.accuracy, hllFinalStates.get(key),
            'Matched scalar/batch HLL runs must produce identical final estimate/register summaries');
          else hllFinalStates.set(key, summary.accuracy);
          await actor.hll_reset(row.precision);
          await appendFile(join(output, 'setup.jsonl'), JSON.stringify({row: row.label,
            operation: 'hll_reset', precision: row.precision, phase: 'after', population: POPULATION,
            measuredFinalAccuracy: summary.accuracy}, json) + '\n');
        }
      }
      rows.push(summary);
      await appendFile(join(output, 'rows.jsonl'), JSON.stringify(rows.at(-1), json) + '\n');
      console.log(`${row.label}: ${rows.at(-1).instructions.mean} endpoint instructions`);
    }
    checks.push('lookup/Bloom/scan oracles; HLL duplicate idempotency and matched reset/new rows');

    for (const precision of [12, 14, 16]) {
      checkHll(await actor.hll_estimate(precision), precision);
      const replies = [], accuracies = [], label = `hll-p${precision}-estimate`;
      const measurement = await traceCall(session, {canisterId: id, label, expectedCalls: SAMPLES,
        invoke: async () => {
          for (let sample = 0; sample < SAMPLES; sample++) {
            const actual = await actor.hll_estimate(precision);
            accuracies.push(checkHll(actual, precision)); replies.push(actual);
          }
        }});
      const executions = executionRows(measurement, 'hll_estimate', SAMPLES);
      for (const accuracy of accuracies) assert.deepEqual(accuracy, accuracies[0]);
      rows.push({label, method: 'hll_estimate', precision, count: 1, samples: SAMPLES,
        instructions: stats(executions.map(item => item.instructions)),
        bodyCounter0: stats(replies.map(item => item.body_instructions)),
        replies,
        heapPageFees: stats(executions.map(item => item.pageAccessInstructions)),
        accessedHeapRegions: stats(executions.map(item => item.accessedPages)),
        dirtyHeapRegions: stats(executions.map(item => item.dirtyPages)),
        accuracy: accuracies[0], tracePath: measurement.tracePath});
      await appendFile(join(output, 'rows.jsonl'), JSON.stringify(rows.at(-1), json) + '\n');
    }

    for (const row of profileCases(scenarios)) {
      const label = row.label;
      const starts = startsFor(row);
      checkMeasurement(await invoke(actor, row, starts[0]), row, starts[0]);
      const reference = await traceCall(session, {canisterId: id, label: `reference-${label}`, expectedCalls: 1,
        invoke: async () => {
          const actual = await invoke(actor, row, starts[1]);
          checkMeasurement(actual, row, starts[1]); return actual;
        }});
      const referenceExecution = executionRows(reference, row.method, 1)[0];
      const measurement = await traceCall(session, {canisterId: id, label: `profile-${label}`, profile: true, expectedCalls: 1,
        invoke: async () => {
          const actual = await invoke(actor, row, starts[1]);
          checkMeasurement(actual, row, starts[1]); return actual;
        }});
      const profiledExecution = executionRows(measurement, row.method, 1)[0];
      profiles.push({label, start: starts[1], tracePath: measurement.tracePath,
        measurement: measurement.value, profile: profileDetails(measurement),
        unprofiledCompanion: {tracePath: reference.tracePath, execution: referenceExecution, measurement: reference.value},
        observerInstructionDelta: BigInt(profiledExecution.instructions) - BigInt(referenceExecution.instructions),
        scope: 'Adjacent same-input unprofiled/profiled calls, with no intervening warmup; read/duplicate operations leave domain contents unchanged. Cache history may evolve.'});
    }
    await save(join(output, 'profiles.json'), profiles);
    for (const kind of MUTABLE) {
      const row = {method: 'modify', kind, count: 1, label: `${KINDS[kind]}-modify-1`};
      checkMeasurement(await invoke(actor, row, 431n), row, 431n);
      const replies = [], models = [];
      const measurement = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: SAMPLES,
        invoke: async () => {
          for (const start of STARTS) {
            const actual = await invoke(actor, row, start);
            models.push(checkMeasurement(actual, row, start)); replies.push(actual);
          }
        }});
      const changedIndices = [...new Set([431n, ...STARTS])];
      const read = {method: 'lookup', kind, pattern: 0, count: 1, grouped: false, label: `${row.label}-verify`};
      const replacements = new Map(changedIndices.map(index => [index, modifiedValue(index)]));
      for (const index of changedIndices) checkMeasurement(await invoke(actor, read, index), read, index, replacements);
      for (const index of changedIndices) await actor.replace(index, value(index), false);
      for (const index of changedIndices) checkMeasurement(await invoke(actor, read, index), read, index);
      const summary = summarizeRow(row, measurement, replies, models);
      summary.validation = {verifiedStoredValues: changedIndices.length, originalsRestored: true,
        warmupIndex: 431n, warmupOutsideMeasuredSeries: !STARTS.includes(431n)};
      rows.push(summary);
      await appendFile(join(output, 'rows.jsonl'), JSON.stringify(summary, json) + '\n');
      await appendFile(join(output, 'setup.jsonl'), JSON.stringify({row: row.label,
        operation: 'replace-original-values', outsideCapture: true, indices: changedIndices}, json) + '\n');
    }
    const stages = await lifecycle(session, id, actor, artifact, rejectedArtifact);
    checks.push('stored mutation values verified and originals restored; actual KEEP and rollback lifecycle');
    await inspectCanister(session, id, {label: 'after-lifecycle'});
    assert.deepEqual(await sourceReceipt(), provenance, 'Harness/API sources changed during measurement');
    const result = {status: rejectedArtifact ? 'PASS' : 'PASS_WITH_NOT_RUN_CHECK', checks,
      artifacts: {normal: artifact.receipt, reject: rejectedArtifact?.receipt ?? null},
      canisterId: id.toText(), rows, profiles, lifecycle: stages, provenance,
      scope: '32 fresh physical update executions per row, one preceding warmup. Profiles are separate one-execution captures. No instruction subtraction.'};
    await save(join(output, 'results.json'), result);
    await writeFile(join(output, 'results.md'), reportMarkdown(result), {flag: 'wx'});
    console.log(`${result.status}: ${rows.length} rows; ${profiles.length} profiles; lifecycle checks saved in ${output}`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), checks, completedRows: rows,
      completedProfiles: profiles, artifacts: {normal: artifact?.receipt, reject: rejectedArtifact?.receipt}, provenance});
    throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  await main(process.argv.slice(2));
}
