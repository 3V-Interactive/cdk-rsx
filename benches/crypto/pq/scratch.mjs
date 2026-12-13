#!/usr/bin/env node
// Replay changing whole signed records. Modes never share an installation.
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {gzipSync} from 'node:zlib';
import {createSession, inspectCanister, json} from '../../minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../../tests/pocketic/wire-client.mjs';
import {loadPqArtifact, sha} from '../artifacts.mjs';
import {traceDeltaCall} from '../delta-capture.mjs';
import {execution, committedDelta, profile} from '../profile.mjs';
import {schemes, validateCorpus, width} from './corpus.mjs';
import {challenge} from './run.mjs';

const modes = ['ordinary', 'verifier', 'reuse', 'clean', 'input'];
const typed = 'fresh_verify_pq';
const regions = ranges => ranges.reduce((n, [a, b]) => n + Number(b) - Number(a), 0);
const write = (file, value) => writeFile(file, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

export function schedule(id, rounds, compact = false) {
  const cases = [];
  function add(count, repeats, phase, population = 'distinct', pattern = 'valid') {
    for (let i = 0; i < repeats; i++) cases.push({count, population, pattern, phase, sample: i});
  }
  add(100, 1, 'cold');
  add(100, rounds, 'sustained');
  if (compact) return cases;
  for (const n of [1, 32, 99, 256, ...(id === 1 ? [] : [500])]) add(n, 4, 'sweep');
  add(1, 12, 'after-peak');
  if (id !== 3) for (const pop of ['one-key', 'mixed']) add(100, 4, 'keys', pop);
  for (const pattern of id === 3 ? ['mixed', 'invalid'] : ['mixed', 'invalid', 'early']) {
    add(100, 3, 'negative', 'distinct', pattern);
  }
  add(0, 1, 'truncated');
  add(100, 1, 'recovery');
  return cases;
}

// Restart the rotation at each size without resetting the canister. The first
// call at a larger size may expose new pages even after the initial warmup.
export function windows(scheme, batches, rounds, population, pattern) {
  assert.ok(batches.length && new Set(batches).size === batches.length);
  assert.ok(['distinct', 'mixed', 'one-key'].includes(population));
  assert.ok(['valid', 'invalid', 'mixed'].includes(pattern));
  if (scheme.id === 3) assert.ok(population !== 'one-key');
  return batches.flatMap((count, i) => {
    assert.ok(Number.isInteger(count) && count >= 1 && count <= 500 && count * width(scheme) + 8 <= 2 ** 21);
    return Array.from({length: rounds + 1}, (_, sample) => ({
      count, population, pattern, sample, phase: sample ? 'sustained' : i ? 'first-size' : 'cold',
    }));
  });
}

export function prepare(scheme, corpora, spec, step, rotateBy = 17) {
  const {count, population, pattern} = spec;
  const stride = width(scheme);
  const source = corpora[population];
  // The upstream early-counter control covers precisely the first 100 lean rows.
  const n = pattern === 'early' && scheme.id === 1 ? 100 : source.length / stride;
  assert.ok(Number.isInteger(n) && n >= count);
  const records = Buffer.alloc(count * stride);
  const keys = new Set();
  for (let i = 0; i < count; i++) {
    const start = (i + step * rotateBy) % n * stride;
    source.copy(records, i * stride, start, start + stride);
    keys.add(source.toString('hex', start, start + scheme.pk));
  }
  if (count === 0) return {bytes: source.subarray(0, stride - 1), verdicts: new Uint8Array(), keys: 0};
  return {...challenge(scheme, records, pattern), keys: scheme.id === 0 ? keys.size : 0};
}

async function replay(ctx, name, history, mode, trace) {
  const {artifact, session, out, transport, bits, corpora, rounds} = ctx;
  const {pic} = session, {iface} = artifact;
  const scheme = schemes.get(name), index = modes.indexOf(mode);
  const method = index < 2 ? typed : 'scoped_verify_pq';
  const canisterId = await pic.createCanister({cycles: 10_000_000_000_000_000n});
  await pic.installCode({canisterId, wasm: transport, arg: artifact.init});
  const prefix = [scheme.id, mode, Number(history), trace].join('-');
  const status = await inspectCanister(session, canisterId, {label: prefix});
  assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'), ctx.transportHash);
  const call = (op, target, args) => pic[op]({canisterId, method: target, arg: encodeWireArgs(iface, target, args)});
  await call('updateCall', 'configure_scratch', [index, scheme.id, history]);
  const retained = Buffer.alloc(4096);
  let count = 0, prior;
  const steps = ctx.batches
    ? windows(scheme, ctx.batches, rounds, ctx.population, ctx.pattern)
    : schedule(scheme.id, trace === 'measure' ? rounds : trace === 'plain' ? Math.min(5, rounds) : 1,
      trace !== 'measure' || ctx.compact);
  const backend = scheme.id === 3 ? 'x2' : 'paired';
  for (const [step, spec] of steps.entries()) {
    const rotation = ctx.batches ? spec.sample : step;
    const {bytes, verdicts, keys} = prepare(scheme, corpora, spec, rotation, ctx.rotateBy);
    const arg = encodeWireArgs(iface, typed, [scheme.id, scheme.backends.indexOf(backend), bytes]);
    const digest = sha(arg);
    assert.notEqual(digest, prior, 'Consecutive requests must differ');
    prior = digest;
    const label = prefix + '-' + step;
    const invoke = () => pic.updateCall({canisterId, method, arg});
    const row = {label, bits, name, mode, history, trace, ...spec, method, step, requestBytes: arg.length,
      backend, rawSha256: sha(bytes), requestSha256: digest};
    let raw;
    if (trace === 'plain') {
      const start = performance.now();
      raw = await invoke();
      row.hostMillis = performance.now() - start;
    } else {
      const detailed = trace === 'profile' && step === 1;
      const measured = await traceDeltaCall(session, {canisterId, label, expectedCalls: 1, profile: detailed, invoke});
      const turn = execution(measured, method);
      const delta = committedDelta(measured, turn);
      assert.ok(delta.available && delta.crossChecked, JSON.stringify(delta));
      assert.ok(turn.executionAccounting.allAttemptMemoryDetailsAvailable && turn.dirty_pages_tracked && turn.stable_pages_tracked);
      assert.ok(['installed_uncompressed_sha256', 'installed_compressed_sha256'].includes(turn.module_hash_kind));
      assert.equal(turn.module_hash, turn.module_hash_kind === 'installed_compressed_sha256'
        ? ctx.transportHash : artifact.receipt.wasmSha256);
      const rounds = measured.systemProfile.rounds.rounds.rows.map(r => ({
        number: Number(r.round), kind: r.round_kind, limited: r.heap_delta_limit_reached,
        slices: Number(r.slice_count), stop: r.stop_reasons,
      }));
      Object.assign(row, {delta, rounds, instructions: Number(turn.instructions), pageInstructions: Number(turn.page_access_instructions),
        heapAccessed: regions(turn.accessed_pages), heapDirty: regions(turn.dirty_pages),
        stableDirty: regions(turn.stable_dirty_pages), heapSize: Number(turn.wasm_memory_size),
        stableSize: Number(turn.stable_memory_size), accounting: turn.executionAccounting,
        traceSha256: measured.metadata.rawSha256, hostMillis: measured.hostMillis});
      if (detailed) row.profile = profile(measured);
      raw = measured.value;
    }
    const result = decodeWireResponse(iface, typed, raw);
    assert.equal(result.admitted, !!spec.count);
    assert.equal(result.checked, spec.count);
    assert.equal(result.prepared_keys, keys);
    assert.deepEqual(Uint8Array.from(result.verdicts), verdicts);
    if (history && spec.count) {
      retained.fill(++count & 255);
      retained.writeBigUInt64LE(BigInt(count));
      retained.set(bytes.subarray(0, 32), 8);
    }
    const stats = decodeWireResponse(iface, 'scratch_stats', await call('queryCall', 'scratch_stats', []));
    assert.deepEqual(Buffer.from(stats.history), retained, 'Unexpected retained history');
    const size = scheme.id === 0 ? 28736 : scheme.id === 1 ? 648 : 0;
    const granted = (index >= 2 ? arg.length : 0) + (index > 0 && index < 4 ? size : 0);
    assert.equal(Number(stats.granted), granted);
    assert.equal(Number(stats.cleared), index === 2 ? 0 : granted);
    Object.assign(row, {body: Number(result.body_instructions), checked: result.checked, preparedKeys: keys,
      verdicts: Array.from(verdicts), replyBytes: raw.length, replySha256: sha(raw), historySha256: sha(retained),
      granted, cleared: Number(stats.cleared), exitInstructions: Number(stats.exit_instructions)});
    const key = [name, history, step].join('/');
    const fingerprint = [digest, row.checked, keys, row.verdicts, row.historySha256];
    if (ctx.references.has(key)) assert.deepEqual(fingerprint, ctx.references.get(key));
    else ctx.references.set(key, fingerprint);
    await appendFile(join(out, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
    ctx.completed++;
    if (step < 2 && trace !== 'plain') console.log(label, row.instructions, row.delta.bytes);
  }
}

async function main(argv) {
  const string = {type: 'string'}, flag = {type: 'boolean'};
  const {values: opt} = parseArgs({args: argv, options: {artifact: string, out: string, bits: string,
    corpora: string, 'pocket-ic': string, rounds: string, compact: flag, profiles: flag, plain: flag,
    scheme: string, modes: string, history: string, 'rotate-by': string, batches: string,
    population: string, pattern: string}});
  const out = resolve(opt.out), bits = Number(opt.bits), rounds = Number(opt.rounds ?? 32);
  assert.ok(Number.isSafeInteger(rounds) && rounds >= 1);
  const rotateBy = Number(opt['rotate-by'] ?? 17);
  assert.ok(Number.isInteger(rotateBy) && rotateBy > 0 && rotateBy <= 500);
  const batches = opt.batches?.split(',').map(Number);
  assert.ok(!opt['rotate-by'] || opt.compact || batches, 'custom rotation requires --compact or --batches');
  assert.ok(batches || !(opt.population || opt.pattern), 'population and pattern require --batches');
  if (batches) assert.ok(opt.scheme && !opt.compact && !opt.profiles, 'use --batches with one scheme and no compact/profile');
  const available = opt.scheme === 'lean-xmss' ? ['ordinary', 'reuse', 'clean'] : modes;
  const selected = opt.modes?.split(',') ?? available;
  assert.ok(selected.every(m => available.includes(m)) && new Set(selected).size === selected.length);
  const names = opt.scheme ? [opt.scheme] : ['ml-dsa-44', 'lean-sphincs'];
  assert.ok(names.every(n => [0, 1, 3].includes(schemes.get(n)?.id)));
  const population = opt.population ?? 'distinct', pattern = opt.pattern ?? 'valid';
  const disjointWindows = rotateBy === 500;
  if (disjointWindows) assert.ok(batches && (opt.scheme === 'ml-dsa-44'
    ? population === 'distinct' : population === 'mixed'),
  '500-record rotation requires distinct ML-DSA or mixed lean windows and explicit batch sizes');
  if (batches) windows(schemes.get(opt.scheme), batches, rounds, population, pattern);
  assert.ok([undefined, 'on', 'off'].includes(opt.history));
  const historyModes = opt.history ? [opt.history === 'on'] : [false, true];
  await mkdir(out);
  const artifact = await loadPqArtifact(opt.artifact, bits, true);
  const transport = gzipSync(artifact.wasm), transportHash = sha(transport);
  const sources = {};
  for (const file of ['scratch.mjs','run.mjs','corpus.mjs','../profile.mjs','../delta-capture.mjs','../artifacts.mjs',
    '../../minima-graph/measurement.mjs','../../minima/measurement.mjs','../../../tests/pocketic/wire-client.mjs']) {
    sources[file] = sha(await readFile(new URL(file, import.meta.url)));
  }
  await write(join(out, 'inputs.json'), {argv, node: process.version, sources, artifact: artifact.receipt, transportHash});
  const session = await createSession({outputDir: out, binaryPath: resolve(opt['pocket-ic']), deltaProfiler: true});
  const ctx = {session, artifact, transport, transportHash, out, rounds, bits, rotateBy, batches, population, pattern, compact: opt.compact,
    references: new Map(), completed: 0};
  try {
    for (const name of names) {
      const scheme = schemes.get(name), hashes = {};
      ctx.corpora = {};
      const populations = batches ? [population] : scheme.id === 3 || opt.compact
        ? ['distinct'] : ['distinct', 'mixed', 'one-key'];
      for (const population of populations) {
        const path = join(opt.corpora, ['ml-', 'lean-', null, 'xmss-'][scheme.id] + population);
        const records = await readFile(path);
        hashes[population] = {...validateCorpus(scheme, records, population, disjointWindows), sha256: sha(records)};
        ctx.corpora[population] = records;
      }
      await write(join(out, name + '.json'), hashes);
      for (const history of historyModes) for (const mode of selected) {
        await replay(ctx, name, history, mode, 'measure');
        if (opt.plain) await replay(ctx, name, history, mode, 'plain');
        if (opt.profiles && !history && ['ordinary', 'clean'].includes(mode)) {
          await replay(ctx, name, history, mode, 'profile');
        }
      }
    }
    await write(join(out, 'result.json'), {status: 'PASS', completed: ctx.completed});
  } finally {await session.shutdown();}
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) await main(process.argv.slice(2));
