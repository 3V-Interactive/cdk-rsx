#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gunzipSync, gzipSync} from 'node:zlib';
import {directionCode, matrix, options, synthetic} from './matrix.mjs';
import {oracle, runCorrectness} from './correctness.mjs';

const HERE = dirname(fileURLToPath(import.meta.url)), ROOT = resolve(HERE, '../..');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const HELP = `Usage: node benches/compression/run.mjs --artifact DIR --oracle EXECUTABLE --out NEW_DIR --pocket-ic BINARY [options]
  --suite screen|full|correctness  Default screen:128/2048/65536B x32, repeat/random,
                                  compression/decompression plus5 real packed-frame sizes.
  --sizes 32,128,512,2048,16384,65536,262144,1900000
                                  Use none for custom corpus inputs only
  --batches 1,8,32,128,500         Actual logical operations;64MiB admission bound
  --codecs lz4,gzip-1,gzip-6        Default all three; gzip levels1 and6
  --patterns repeat,random         --directions compress,decompress
  --buffers cohort,single          Single-output diagnostic checks only final output
  --samples 1..8                   --profiles 0..8 (default0 bounded matched pairs)
  --correctness 1|0                Actual Wasm bidirectional gate (default1)
  --corpus MANIFEST                JSON array of {name,raw}, optional LZ4 encoded path
                                  Otherwise create exact packed producer corpus
  --symbolize auto|none|PATH        --dry-run --help
Full retains rejected dimensions. No extrapolation, page subtraction or loop subtraction.
Setup, reference, control, warmup and measured updates each have separate complete traces.
`;

async function sources(executable) {
  const files = ['run.mjs', 'matrix.mjs', 'correctness.mjs', '../../tests/pocketic/wire-client.mjs',
    '../../tests/pocketic/wire-runtime.mjs', '../../tests/pocketic/package-lock.json',
    '../minima-graph/measurement.mjs', '../minima-graph/artifacts.mjs',
    '../minima/measurement.mjs', '../minima/pic-http.mjs',
    '../crypto/profile.mjs', '../minima-papers/profile.mjs'];
  const runtime = process.env.CDK_RSX_WIRE_RUNTIME || resolve(ROOT, 'tests/pocketic/.generated/wire-runtime.mjs');
  files.push(runtime, join(dirname(runtime), 'wire-codec.mjs'));
  const records = Object.fromEntries(await Promise.all(files.map(async name => {
    const path = resolve(HERE, name), bytes = await readFile(path);
    return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
  })));
  const commit = directory => {
    const result = spawnSync('git', ['-C', directory, 'rev-parse', 'HEAD'], {encoding: 'utf8'});
    assert.equal(result.status, 0); return result.stdout.trim();
  };
  const bytes = await readFile(executable);
  return {factoryCommit: commit(ROOT), sdkCommit: commit(join(ROOT, 'cdk-rsx')), files: records,
    oracle: {path: executable, bytes: bytes.length, sha256: sha(bytes), reference: 'registry lz4_flex0.14.0 (bench only)'},
    gzip: {canister: 'flate2 1.1.10 rust_backend; gzip levels 1 and 6 (bench only)',
      independentHost: `Node ${process.version} zlib ${process.versions.zlib}`}};
}

function compact(measurement, method, execution) {
  const row = execution(measurement, method);
  return {instructions: row.instructions, pageAccessInstructions: row.page_access_instructions,
    executionAccounting: row.executionAccounting, attempt: row.attempt, disposition: row.disposition,
    moduleHash: row.module_hash, memoryDetailsAvailable: row.attempt.memory_details_available && !row.detail_truncated,
    accessedHeapRegions: row.accessed_pages, dirtyHeapRegions: row.dirty_pages,
    tracePath: measurement.tracePath, hostMillis: measurement.hostMillis, cycleDebit: measurement.metadata.cycleDebit};
}

function validate(reply, row, control = false) {
  assert.equal(reply.ok, true, reply.error);
  assert.equal(reply.control, control);
  assert.equal(reply.logical_operations, row.batch);
  assert.equal(reply.written.length, row.batch);
  assert.equal(BigInt(reply.logical_input_bytes), BigInt(row.length) * BigInt(row.batch));
  assert.equal(reply.verified_outputs, control ? 0 : row.buffer === 'single' ? 1 : row.batch);
  assert.equal(reply.full_cohort_checked, !control && row.buffer === 'cohort');
  if (!control) {
    assert.ok(reply.written.every(length => length === reply.written[0]));
    if (row.direction === 'decompress') assert.equal(reply.written[0], row.length);
  }
}

export async function main(argv = process.argv.slice(2)) {
  const opt = options(argv);
  if (opt.help) {console.log(HELP); return;}
  if (opt['dry-run']) {const rows = matrix(opt); console.log(JSON.stringify({rows, count: rows.length}, json, 2)); return;}
  assert.ok(opt.artifact && opt.oracle && opt.out && opt['pocket-ic'], HELP);
  const [{createSession, traceCall, inspectCanister, PINNED_POCKET_IC_SHA256}, {loadArtifact},
    {createWireActor, encodeWireArgs}, {execution, profile, symbolize}] = await Promise.all([
    import('../minima-graph/measurement.mjs'), import('../minima-graph/artifacts.mjs'),
    import('../../tests/pocketic/wire-client.mjs'), import('../crypto/profile.mjs')]);
  const output = resolve(opt.out), executable = resolve(opt.oracle);
  await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  await mkdir(join(output, 'inputs')); await mkdir(join(output, 'outputs'));
  const results = [], diagnostics = [];
  let session, artifact, correctness, plan;
  try {
    await save(join(output, 'host-receipt.json'), {started: new Date().toISOString(), argv, options: opt,
      node: process.version, source: await sources(executable), pocketIcSha256: PINNED_POCKET_IC_SHA256});
    artifact = await loadArtifact(opt.artifact, 'compression', iface => {
      const applicationMethods = iface.methods.filter(method => method.name !== 'set_dispatch_paused');
      const names = ['setup','reference','run','sample','footprint','clear','noop','probe'];
      if (iface.methods.some(method => method.name === 'match_probe')) names.push('match_probe');
      assert.deepEqual(applicationMethods.map(method => method.name).sort(), names.sort());
      for (const method of applicationMethods) assert.equal(method.mode, ['sample','footprint'].includes(method.name) ? 'query' : 'update');
    });
    artifact.manifestPath = artifact.receipt.manifestPath;
    const canonical = JSON.parse(await readFile(artifact.manifestPath, 'utf8')).canonicalBuild;
    assert.equal(canonical.target, 'wasm64-unknown-unknown');
    assert.equal(canonical.runtime, 'typed-root');
    if (artifact.iface.methods.some(method => method.name === 'match_probe')) {
      assert.equal(opt.suite, 'correctness', 'Direct-helper images are reserved for separate correctness runs');
    }
    artifact.receipt.debugArtifacts = canonical.debug_artifacts === true;
    await save(join(output, 'artifact.json'), artifact.receipt);
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const installed = gzipSync(artifact.wasm, {mtime: 0});
    await save(join(output, 'installation.json'), {transport: 'gzip', transportSha256: sha(installed),
      transportBytes: installed.length, canonicalWasmSha256: sha(artifact.wasm),
      scope: 'Management hash identifies submitted gzip bytes; execution-profile hash identifies uncompressed canonical module.'});
    await session.pic.installCode({canisterId: id, wasm: installed, arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    const installedStatus = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installedStatus.status.module_hash[0]).toString('hex'), sha(installed));
    await save(join(output, 'footprint-installed.json'), await actor.footprint());
    async function capture(label, method, invoke, profiling = false) {
      try {
        const measured = await traceCall(session, {canisterId: id, label, invoke, profile: profiling, expectedCalls: 1});
        return {ok: true, measured, endpoint: compact(measured, method, execution)};
      } catch (error) {
        const measured = error.measurement;
        if (!measured?.summary.instructionTotalsComplete) throw error;
        return {ok: false, error: String(error.stack ?? error), measured, endpoint: {
          tracePath: measured.tracePath, summary: measured.summary, hostMillis: measured.hostMillis,
          cycleDebit: measured.metadata.cycleDebit}};
      }
    }
    const noop = await capture('noop', 'noop', () => actor.noop());
    await save(join(output, 'noop.json'), {ok: noop.ok, endpoint: noop.endpoint, error: noop.error ?? null});
    assert.ok(noop.ok, noop.error);
    if (opt.correctness || opt.suite === 'correctness') {
      correctness = await runCorrectness({actor, executable, output, capture});
      await save(join(output, 'correctness.json'), correctness);
    }
    const corpusPath = opt.corpus ? resolve(opt.corpus) : join(output, 'inputs', 'rrt', 'manifest.json');
    if (!opt.corpus) oracle(executable, ['produce', dirname(corpusPath)]);
    const corpus = JSON.parse(await readFile(corpusPath, 'utf8'));
    assert.ok(Array.isArray(corpus), 'Corpus must be an array');
    const inputs = new Map();
    for (const item of corpus) {
      assert.ok(typeof item.name === 'string' && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(item.name), 'Invalid corpus input name');
      assert.ok(!inputs.has(item.name), `Duplicate input: ${item.name}`);
      const raw = await readFile(resolve(dirname(corpusPath), item.raw));
      assert.ok(raw.length <= 2_000_000, `Input ${item.name} exceeds 2000000 bytes`);
      if (item.rawBytes !== undefined) assert.equal(item.rawBytes, raw.length, item.name);
      const references = new Map();
      if (item.encoded && opt.codecs.includes('lz4')) {
        const bytes = await readFile(resolve(dirname(corpusPath), item.encoded));
        references.set('lz4', {bytes, origin: 'supplied LZ4 corpus block'});
      }
      inputs.set(item.name, {raw, references, wasmEncoded: new Map(), metadata: {...item, rawSha256: sha(raw)}});
    }
    plan = matrix(opt, [...inputs].map(([name, item]) => ({name, length: item.raw.length, packed_frames: item.metadata.frames})));
    await save(join(output, 'plan.json'), {rows: plan, count: plan.length, sourceCorpus: corpusPath,
      packedInputs: [...inputs.values()].map(item => item.metadata)});
    // Freeze exact input bytes even when an external corpus was selected.
    for (const row of plan) if (!inputs.has(row.name)) {
      inputs.set(row.name, {raw: synthetic(row.length, row.pattern), references: new Map(), wasmEncoded: new Map()});
    }
    for (const [name, item] of inputs) {
      item.rawPath = join(output, 'inputs', `${name}.raw`);
      await writeFile(item.rawPath, item.raw, {flag: 'wx'});
      for (const codec of opt.codecs) {
        const path = join(output, 'inputs', `${name}.${codec === 'lz4' ? 'lz4' : `${codec}.gz`}`);
        let reference = item.references.get(codec);
        if (codec === 'lz4' && !reference) {
          oracle(executable, ['encode', item.rawPath, path]);
          reference = {bytes: await readFile(path), origin: 'independent registry lz4_flex 0.14.0'};
        } else {
          reference ??= {bytes: gzipSync(item.raw, {level: Number(codec.slice(5)), mtime: 0}),
            origin: `independent Node zlib ${process.versions.zlib} gzip level ${codec.slice(5)}`};
          await writeFile(path, reference.bytes, {flag: 'wx'});
        }
        item.references.set(codec, {...reference, path, sha256: sha(reference.bytes)});
      }
    }
    await save(join(output, 'input-references.json'), [...inputs].map(([name, item]) => ({name,
      raw: {path: item.rawPath, bytes: item.raw.length, sha256: sha(item.raw)},
      references: Object.fromEntries([...item.references].map(([codec, {bytes, ...record}]) =>
        [codec, {...record, bytes: bytes.length}]))})));
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    const summary = captured => ({ok: captured.ok, endpoint: captured.endpoint,
      reply: captured.measured.value ?? null, error: captured.error ?? null});
    async function stage(row, prefix) {
      await actor.clear();
      const input = inputs.get(row.name);
      const args = [input.raw, row.batch, directionCode(row.codec, row.direction), 0, 0, row.buffer === 'single'];
      await writeFile(join(output, 'inputs', `${prefix}-setup.wire`), encodeWireArgs(artifact.iface, 'setup', args), {flag: 'wx'});
      const staged = await capture(`${prefix}-setup`, 'setup', () => actor.setup(...args));
      const fixture = staged.measured.value;
      let reference = null, encodedInput = null;
      if (staged.ok && fixture.ok && row.direction === 'decompress') {
        const selected = input.wasmEncoded.get(row.codec) ?? input.references.get(row.codec);
        encodedInput = {path: selected.path, bytes: selected.bytes.length, sha256: selected.sha256, origin: selected.origin};
        const args = [fixture.fixture_id, selected.bytes];
        await writeFile(join(output, 'inputs', `${prefix}-reference.wire`), encodeWireArgs(artifact.iface, 'reference', args), {flag: 'wx'});
        reference = await capture(`${prefix}-reference`, 'reference', () => actor.reference(...args));
        assert.ok(reference.ok && reference.measured.value === true, reference.error);
      }
      return {fixture, setup: summary(staged), reference: reference ? summary(reference) : null, encodedInput};
    }
    async function checkSample(row, fixture, label) {
      const bytes = Buffer.from(await actor.sample(fixture.fixture_id));
      const extension = row.direction === 'decompress' ? 'raw' : row.codec === 'lz4' ? 'lz4' : `${row.codec}.gz`;
      const path = join(output, 'outputs', `${label}.${extension}`);
      await writeFile(path, bytes, {flag: 'wx'});
      const input = inputs.get(row.name);
      if (row.direction === 'compress') {
        const decoded = join(output, 'outputs', `${label}.upstream.raw`);
        if (row.codec === 'lz4') oracle(executable, ['decode', path, decoded, String(row.length)]);
        else await writeFile(decoded, gunzipSync(bytes), {flag: 'wx'});
        assert.deepEqual(await readFile(decoded), input.raw);
        if (!input.wasmEncoded.has(row.codec)) {
          input.wasmEncoded.set(row.codec, {bytes, path, sha256: sha(bytes), origin: `independently verified Wasm ${row.codec} encoder output`});
        }
      } else assert.deepEqual(bytes, input.raw);
      return {path, bytes: bytes.length, sha256: sha(bytes), codec: row.codec,
        ...(row.direction === 'compress' ? {compressedBytes: bytes.length, rawBytes: row.length} : {}),
        independent: row.direction === 'decompress' ? 'bytewise exact original' : row.codec === 'lz4' ? 'registry upstream decode' : `Node zlib ${process.versions.zlib} gunzipSync`,
        scope: 'Observer sample query after complete measured update; sample serialization is not part of that update.'};
    }
    for (const row of plan) {
      const staged = await stage(row, row.label);
      const result = {row, ...staged, footprintStaged: await actor.footprint(), samples: []};
      if (!staged.setup.ok || !staged.fixture.ok) result.status = staged.setup.ok ? 'admission-rejected' : 'setup-error';
      else {
        const control = await capture(`${row.label}-control`, 'run', () => actor.run(staged.fixture.fixture_id, true));
        result.control = summary(control); if (control.ok) validate(control.measured.value, row, true);
        const warmup = await capture(`${row.label}-warmup`, 'run', () => actor.run(staged.fixture.fixture_id, false));
        result.warmup = summary(warmup); if (warmup.ok) validate(warmup.measured.value, row);
        result.status = control.ok && warmup.ok ? 'measured' : 'warmup-or-control-error';
        for (let sample = 0; sample < opt.samples; sample++) {
          const measured = await capture(`${row.label}-s${sample}`, 'run', () => actor.run(staged.fixture.fixture_id, false));
          const entry = {sample, ...summary(measured)};
          if (measured.ok && entry.reply.ok) {
            validate(entry.reply, row);
            entry.output = await checkSample(row, staged.fixture, `${row.label}-s${sample}`);
            entry.instructionsPerOperation = {numerator: String(entry.endpoint.instructions), denominator: String(row.batch)};
          } else result.status = measured.ok ? 'check-failed' : 'endpoint-error';
          result.samples.push(entry);
        }
      }
      result.footprintAfter = await actor.footprint();
      await actor.clear(); result.footprintCleared = await actor.footprint();
      assert.equal(result.footprintCleared.active_fixture, false);
      results.push(result); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, json) + '\n');
      console.log(`${row.label} ${row.name} ${row.direction} N${row.batch} ${row.buffer}: ${result.status}`);
    }
    const selected = plan.filter(row => row.admitted && row.length <= 2048 && row.batch <= 128).slice(0, opt.profiles);
    for (const [index, row] of selected.entries()) {
      const pair = [];
      for (const profiling of [false, true]) {
        const prefix = `p${index}-${profiling ? 'profile' : 'reference'}`;
        const staged = await stage(row, prefix); assert.ok(staged.fixture.ok, staged.fixture.error);
        const warm = await actor.run(staged.fixture.fixture_id, false); validate(warm, row);
        const measured = await capture(prefix, 'run', () => actor.run(staged.fixture.fixture_id, false), profiling);
        const entry = summary(measured);
        if (measured.ok && entry.reply.ok) {
          validate(entry.reply, row); entry.output = await checkSample(row, staged.fixture, prefix);
          if (profiling) {entry.profile = profile(measured.measured); entry.source = await symbolize(artifact, measured.measured.tracePath,
            join(output, `${prefix}-source.json`), opt.symbolize);}
        }
        pair.push(entry);
      }
      if (pair.every(item => item.ok && item.reply.ok)) assert.equal(pair[0].output.sha256, pair[1].output.sha256);
      diagnostics.push({row, pair, scope: 'Matched newly staged fixtures and one prior warmup; observer differences are diagnostic, never subtracted.'});
    }
    await actor.clear();
    await save(join(output, 'profiles.json'), diagnostics);
    const passed = results.every(result => result.status === (result.row.admitted ? 'measured' : 'admission-rejected')) &&
      diagnostics.every(row => row.pair.every(item => item.ok && item.reply.ok));
    const status = passed ? 'PASS' : 'PARTIAL';
    await save(join(output, 'results.json'), {status, correctness, plannedRows: plan.length,
      measuredRows: results.filter(row => row.status === 'measured').length, results, diagnostics,
      finalFootprint: await actor.footprint(), scope: 'Raw Counter0 body and complete physical-update traces are separate. Body includes loop/algorithm/results/probes; setup allocation/zeroing, Wire decode/reply/checks remain outside body and in their actual whole calls. Non-page instructions include API/copies/compute. No subtraction or extrapolation.'});
    await inspectCanister(session, id, {label: 'finished'});
    console.log(`${status}: results ${output}`); if (!passed) process.exitCode = 1;
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), results, diagnostics, correctness, plannedRows: plan?.length});
    throw error;
  } finally { if (session) await session.shutdown(); }
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
}
