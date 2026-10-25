#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createWireActor} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {createSession, inspectCanister, json, traceCall} from './measurement.mjs';
import {executionRows, expected, loadArtifact, profileDetails, stats, value} from './run.mjs';
import {counterPositions, xxh64U64LE} from './sketches.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const POPULATION = 100_000n, MASK = (1n << 64n) - 1n;
const P1 = 0x9e3779b185ebca87n, P2 = 0xc2b2ae3d27d4eb4fn;
const P3 = 0x165667b19e3779f9n, P5 = 0x27d4eb2f165667c5n;
const ALTERNATE = 0x6375636b6f6f0001n;
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const save = (path, data) => writeFile(path, JSON.stringify(data, json, 2) + '\n', {flag: 'wx'});
const key = index => index * 2n + 2n;
const rotate = (v, bits) => ((v << bits) | (v >> (64n - bits))) & MASK;
const sum = values => values.reduce((total, value) => (total + value) & MASK, 0n);

function hashFingerprint(value, seed) {
  let hash = (seed + P5 + 2n) & MASK;
  for (const byte of [value & 255, value >> 8]) {
    hash ^= BigInt(byte) * P5 & MASK;
    hash = rotate(hash, 11n) * P1 & MASK;
  }
  hash ^= hash >> 33n; hash = hash * P2 & MASK;
  hash ^= hash >> 29n; hash = hash * P3 & MASK;
  return hash ^ hash >> 32n;
}

class CuckooModel {
  constructor(buckets = 128, seed = 0n) {
    this.buckets = Array.from({length: buckets}, () => [0, 0, 0, 0]);
    this.mask = buckets - 1; this.seed = seed; this.maxQueued = 0;
  }
  alternate(bucket, fingerprint) {
    return bucket ^ Number(hashFingerprint(fingerprint, this.seed ^ ALTERNATE) & BigInt(this.mask));
  }
  probe(key) {
    const hash = xxh64U64LE(key, this.seed), fingerprint = Number(hash & 65535n) || 1;
    const first = Number(hash >> 32n) & this.mask;
    return {fingerprint, first, second: this.alternate(first, fingerprint)};
  }
  has(key) {
    const {fingerprint, first, second} = this.probe(key);
    return this.buckets[first].includes(fingerprint) || this.buckets[second].includes(fingerprint);
  }
  insert(key) {
    const {fingerprint, first, second} = this.probe(key);
    const roots = first === second ? [first] : [first, second];
    for (const root of roots) {
      const slot = this.buckets[root].indexOf(0);
      if (slot !== -1) {this.buckets[root][slot] = fingerprint; return true;}
    }
    const visits = roots.map(bucket => ({bucket, fingerprint, parent: -1, slot: 0}));
    const enqueue = parent => {
      for (const [slot, fp] of this.buckets[visits[parent].bucket].entries()) {
        if (visits.length === 64) return;
        const bucket = this.alternate(visits[parent].bucket, fp);
        if (visits.some(visit => visit.bucket === bucket)) continue;
        visits.push({bucket, fingerprint: fp, parent, slot});
      }
    };
    for (let root = 0; root < roots.length; root++) enqueue(root);
    for (let next = roots.length; next < visits.length; next++) {
      let slot = this.buckets[visits[next].bucket].indexOf(0);
      if (slot !== -1) {
        for (let current = next; current !== -1;) {
          const visit = visits[current]; this.buckets[visit.bucket][slot] = visit.fingerprint;
          slot = visit.slot; current = visit.parent;
        }
        this.maxQueued = Math.max(this.maxQueued, visits.length); return true;
      }
      enqueue(next);
    }
    this.maxQueued = Math.max(this.maxQueued, visits.length); return false;
  }
}

export function operationRows() {
  const rows = [];
  for (const [kind, name] of [[1, 'slot-get-many'], [9, 'prefix-many-ranges']]) {
    for (const [pattern, direction] of [[0, 'repeat'], [1, 'neighbor'], [2, 'distant']]) {
      for (const count of [32, 128]) rows.push({method: 'lookup', kind, pattern, count, grouped: true,
        label: `${name}-${direction}-${count}`});
    }
  }
  for (const [kind, name, counts] of [
    [0, 'vec-extend-build-verify-drop', [32, 1024]],
    [1, 'vec-build-set-slice-verify-drop', [32, 1024]],
    [2, 'bloom-split256-build-verify-drop', [32, 4096, 4097]],
    [3, 'hll-p8-build-observe-merge-estimate-verify-drop', [1, 32]],
    [4, 'hll-p12-build-observe-merge-estimate-verify-drop', [1, 32]],
    [5, 'countmin-build-sparsemerge-verify-drop', [32, 512]],
    [6, 'cuckoo-buckets128-build-insert-full-verify-drop', [192, 480, 640]],
    [7, 'frozen-map-build-verify-drop', [128, 2048, 8192]],
    [8, 'frozen-set-build-verify-drop', [128, 2048, 8192]],
    [9, 'frozen-sorted-build-verify-drop', [128, 2048, 8192]],
  ]) for (const count of counts) rows.push({method: 'exercise', kind, count, label: `${name}-${count}`});
  return rows;
}

export function exerciseOracle(row, start) {
  const keys = Array.from({length: row.count}, (_, at) => key(start + BigInt(at)));
  const result = {checksum: 0n, accepted: BigInt(row.count), rejected: 0n,
    verified: BigInt(row.count), temporary_blocks: 1n};
  if (row.kind >= 7) {
    result.checksum = sum(row.kind === 8 ? keys : keys.map(value));
    // Geometry is measured output; implementations may reserve different space.
    delete result.temporary_blocks;
  } else if (row.kind <= 1) result.checksum = sum(keys.map(value));
  else if (row.kind === 2) result.checksum = sum(keys);
  else if (row.kind <= 4) {
    const precision = row.kind === 3 ? 8 : 12;
    const occupied = new Set(keys.map(key => Number(xxh64U64LE(key) >> BigInt(64 - precision))));
    result.checksum = BigInt((1 << precision) - occupied.size);
    result.verified = 2n; result.temporary_blocks = 2n;
  } else if (row.kind === 5) {
    const matrix = new Uint32Array(8192), source = key(POPULATION + start);
    const add = (key, weight) => {for (const at of counterPositions(key)) matrix[at] += weight;};
    keys.forEach((key, at) => add(key, at % 17 + 1)); add(source, 7);
    result.checksum = sum([...keys, source].map(key => BigInt(Math.min(...counterPositions(key).map(at => matrix[at])))));
    result.verified++; result.temporary_blocks = 2n;
  } else {
    const model = new CuckooModel(), admitted = [];
    for (const key of keys) if (model.insert(key)) admitted.push(key);
    for (const key of admitted) assert.ok(model.has(key));
    assert.ok(model.maxQueued <= 64);
    result.accepted = BigInt(admitted.length); result.rejected = BigInt(keys.length - admitted.length);
    result.verified = result.accepted; result.checksum = sum(admitted);
    if (row.count > 512) assert.ok(result.rejected > 0);
  }
  return result;
}

function check(actual, row, start) {
  if (row.method === 'exercise') {
    const oracle = exerciseOracle(row, start);
    for (const [name, wanted] of Object.entries(oracle)) assert.equal(BigInt(actual[name]), wanted, `${row.label}:${name}`);
    assert.ok(BigInt(actual.temporary_blocks) > 0n, `${row.label}:temporary_blocks`);
    return oracle;
  }
  const oracle = expected(row, start);
  assert.equal(BigInt(actual.checksum), oracle.checksum);
  assert.equal(BigInt(actual.found), oracle.found);
  assert.equal(BigInt(actual.exact_lookups), BigInt(row.count));
  return {checksum: oracle.checksum, found: oracle.found, exact_lookups: BigInt(row.count)};
}

function interfaceChecks(iface) {
  const deref = schema => {while (schema.k === 'ref') schema = iface.types[schema.name]; return schema;};
  for (const [name, bits] of [['seed_operations', [64, 32]], ['exercise', [8, 64, 32]]]) {
    const method = iface.methods.find(method => method.name === name); assert.ok(method, `Missing ${name}`);
    assert.equal(method.mode, 'update'); const request = deref(method.request);
    assert.equal(request.k, 'tuple'); assert.deepEqual(request.items.map(item => deref(item).bits), bits);
    assert.ok(request.items.every(item => deref(item).k === 'u'));
    const response = deref(method.response);
    if (name === 'seed_operations') assert.equal(response.k, 'unit');
    else {
      assert.equal(response.k, 'record');
      assert.deepEqual(response.fields.map(field => field.name).sort(),
        ['checksum', 'accepted', 'rejected', 'verified', 'temporary_blocks', 'body_instructions'].sort());
      for (const field of response.fields) assert.deepEqual(deref(field.value), {k: 'u', bits: 64});
    }
  }
}

async function sourceReceipt() {
  const files = ['operations.mjs', 'run.mjs', 'sketches.mjs', 'measurement.mjs', 'pic-http.mjs',
    'src/lib.rs', 'src/api.rs', 'src/tables/mod.rs', 'src/tables/operations.rs',
    '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../tests/pocketic/verify-build.mjs'];
  return Promise.all(files.map(async name => ({path: resolve(HERE, name), sha256: sha(await readFile(resolve(HERE, name)))})));
}

export function selfTest() {
  for (const [seed, key, fp, first, second] of [[0n, 0n, 7099, 717, 48],
    [0n, 42n, 17235, 111, 767], [1n, 0n, 4367, 765, 785], [0n, 90864n, 1, 226, 613]]) {
    const probe = new CuckooModel(1024, seed).probe(key);
    assert.deepEqual(probe, {fingerprint: fp, first, second});
  }
  const rows = operationRows(); assert.equal(rows.length, 37);
  assert.equal(new Set(rows.map(row => row.label)).size, rows.length);
  for (const row of rows) {
    assert.ok(row.count > 0 && row.count <= (row.kind >= 7 && row.method === 'exercise' ? 8192 : 4097));
    if (row.method === 'exercise') for (const start of [0n, 7936n, 96784n]) {
      const result = exerciseOracle(row, start);
      assert.equal(result.accepted + result.rejected, BigInt(row.count));
      assert.ok(result.verified > 0n);
      if (result.temporary_blocks !== undefined) assert.ok(result.temporary_blocks > 0n);
    }
  }
  return {status: 'PASS', rows: rows.length, checks: ['official cuckoo probes', 'exact bounded BFS and Full',
    'u64 values and frozen build checksums', 'prefix range oracle', 'independent CMS matrix', 'HLL occupied registers', 'nonzero bounded work']};
}

function options(argv) {
  const args = {};
  for (let at = 0; at < argv.length; at++) {
    const match = /^--([a-z-]+)(?:=(.*))?$/.exec(argv[at]); assert.ok(match);
    const name = match[1]; assert.ok(['artifact', 'out', 'pocket-ic', 'samples', 'rows', 'self-test', 'help'].includes(name));
    assert.ok(!Object.hasOwn(args, name));
    args[name] = ['self-test', 'help'].includes(name) ? true : match[2] ?? argv[++at];
    assert.ok(args[name] !== undefined && args[name] !== '');
  }
  return args;
}

async function main(argv) {
  const args = options(argv);
  if (args.help) {console.log('node bench/minima/operations.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY [--samples 32] [--rows comma-separated-labels]\n  --self-test checks all host models without artifacts or a server.'); return;}
  const hostChecks = selfTest();
  if (args['self-test']) {console.log(JSON.stringify(hostChecks, json, 2)); return;}
  assert.ok(args.artifact && args.out && args['pocket-ic']);
  const samples = Number(args.samples ?? 32); assert.ok(Number.isInteger(samples) && samples > 0 && samples <= 32);
  const starts = Array.from({length: samples}, (_, sample) => (BigInt(sample + 1) * 7919n + 17n) % POPULATION);
  let selected = operationRows();
  if (args.rows) {
    const labels = args.rows.split(','); assert.equal(new Set(labels).size, labels.length);
    for (const label of labels) assert.ok(selected.some(row => row.label === label), `Unknown ${label}`);
    selected = selected.filter(row => labels.includes(row.label));
  }
  const output = resolve(args.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], profiles = []; let session, artifact, provenance;
  const invoke = (actor, row, start) => row.method === 'lookup'
    ? actor.lookup(row.kind, row.pattern, start, row.count, true) : actor.exercise(row.kind, start, row.count);
  try {
    provenance = await sourceReceipt();
    artifact = await loadArtifact({artifact: args.artifact}, 'supplementary-operations'); interfaceChecks(artifact.iface);
    await save(join(output, 'host-receipt.json'), {argv, samples, starts, selected, provenance, hostChecks, artifact: artifact.receipt});
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    session = await createSession({outputDir: output, binaryPath: resolve(args['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 1_000_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: gzipSync(artifact.wasm), arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    for (let start = 0n; start < POPULATION; start += 1000n) await actor.seed_operations(start, 1000);
    const layout = await actor.layout(); await save(join(output, 'layout.json'), layout);
    await inspectCanister(session, id, {label: 'operations-populated'});
    for (const row of selected) {
      check(await invoke(actor, row, starts[0]), row, starts[0]);
      const replies = [], oracles = starts.map(start => row.method === 'exercise' ? exerciseOracle(row, start) : expected(row, start));
      const capture = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: samples,
        invoke: async () => {for (const start of starts) {
          const reply = await invoke(actor, row, start); check(reply, row, start); replies.push(reply);
        }}});
      const executions = executionRows(capture, row.method, samples);
      const result = {...row, samples, starts, replies, oracles,
        instructions: stats(executions.map(row => row.instructions)),
        bodyCounter0: stats(replies.map(reply => reply.body_instructions)),
        heapPageFees: stats(executions.map(row => row.pageAccessInstructions)),
        accessedHeapRegions: stats(executions.map(row => row.accessedPages)),
        dirtyHeapRegions: stats(executions.map(row => row.dirtyPages)),
        tracePath: capture.tracePath, cycleDebit: capture.metadata.cycleDebit, hostMillis: capture.hostMillis,
        scope: 'Complete update endpoint, including input/preparation, temporary construction, verification and Drop. No subtraction.'};
      assert.deepEqual(await actor.layout(), layout, 'Temporary work must restore live collection ownership');
      rows.push(result); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, json) + '\n');
      console.log(`${row.label}: ${result.instructions.mean} endpoint instructions`);
    }
    // Full P12 estimates and larger builders can exceed the pinned observer's
    // stack/trace limits. Keep complete primary rows and bounded attribution
    // as separate qualifications; never relax profile completeness checks.
    const diagnostics = selected.filter(row => row.count === 32 &&
      (row.method === 'lookup' ? row.pattern === 1 : row.kind <= 3));
    for (const row of diagnostics) {
      const capture = profile => traceCall(session, {canisterId: id,
        label: `${profile ? 'profile' : 'reference'}-${row.label}`, profile, expectedCalls: 1,
        invoke: async () => {const reply = await invoke(actor, row, starts[0]); check(reply, row, starts[0]); return reply;}});
      const off = await capture(false), on = await capture(true);
      const a = executionRows(off, row.method, 1)[0], b = executionRows(on, row.method, 1)[0];
      assert.deepEqual(check(off.value, row, starts[0]), check(on.value, row, starts[0]));
      const observerInstructionDelta = BigInt(b.instructions) - BigInt(a.instructions);
      assert.equal(observerInstructionDelta, 0n);
      profiles.push({row, profile: profileDetails(on), observerInstructionDelta,
        value: on.value, tracePath: on.tracePath,
        unprofiledCompanion: {value: off.value, tracePath: off.tracePath, execution: a}});
    }
    await save(join(output, 'profiles.json'), profiles);
    await inspectCanister(session, id, {label: 'operations-finished'});
    assert.deepEqual(await sourceReceipt(), provenance, 'Supplementary host sources changed during capture');
    await save(join(output, 'results.json'), {status: 'PASS', rows, profiles, samples, starts,
      artifact: artifact.receipt, provenance,
      profileCoverage: {qualifiedDiagnosticRows: profiles.map(item => item.row.label),
        primaryOperationsWithoutDefaultAttribution: selected.filter(row => row.method === 'exercise' && row.kind >= 4).map(row => row.label),
        note: 'All selected primary timing rows are complete. Profile qualification covers only qualifiedDiagnosticRows; other operations have no default stack/API attribution.'},
      scope: 'Supplementary operation coverage; no KEEP or rollback qualification.'});
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, profiles, provenance,
      artifact: artifact?.receipt}); throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) await main(process.argv.slice(2));
