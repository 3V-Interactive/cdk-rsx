#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, traceCall, inspectCanister, PINNED_POCKET_IC_SHA256} from '../minima-graph/measurement.mjs';
import {createWireActor} from '../../tests/pocketic/wire-client.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {matrix, options, PATTERNS, profileRows, validateReply} from './matrix.mjs';
import {execution, profile, symbolizerReceipt, symbolize} from './profile.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, '../..');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const HELP = `Usage: node benches/crypto/run.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY [options]
  --cases ID,ID          Exact registered case IDs (default: every case)
  --sizes 32,128,...     Message lengths; default includes 63/64/65 and 127/128/129
  --batches 100          Logical operations per endpoint (default: 100); explicit sweeps: 1,8,32,128,500
  --patterns valid,invalid,mixed   --inputs distinct,repeated
  --contexts fresh-message,same-message-warm
  --samples N           Fresh update messages per row, 1..32 (default: 1)
  --profiles N          Bounded matched profile pairs per case, 0..8 (default: 1)
  --profile-cases ID,ID  Restrict diagnostic profiles to selected cases
  --symbolize auto|none|PATH      LLVM symbolizer (default: auto); set CDK_RSX_CLI for source analysis
  --seed U64            Deterministic fixture seed (default: 1)
  --dry-run --cases ID,ID         Print matrix without a server or artifact
All rows are attempted at their actual size. Failed/unsupported/limited rows are retained;
no instruction extrapolation or baseline subtraction is performed.\n`;

async function sources(opt) {
  const files = ['run.mjs', 'matrix.mjs', 'artifacts.mjs', 'profile.mjs',
    '../minima-graph/measurement.mjs', '../minima/measurement.mjs',
    '../minima/pic-http.mjs', '../minima-graph/artifacts.mjs',
    '../minima-papers/profile.mjs', '../../tests/pocketic/wire-client.mjs',
    '../../tests/pocketic/wire-runtime.mjs', '../../tests/pocketic/package-lock.json'];
  const runtime = process.env.CDK_RSX_WIRE_RUNTIME || resolve(ROOT, 'tests/pocketic/.generated/wire-runtime.mjs');
  files.push(runtime, join(dirname(runtime), 'wire-codec.mjs'));
  const hashes = Object.fromEntries(await Promise.all(files.map(async name => {
    const path = resolve(HERE, name), bytes = await readFile(path);
    return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
  })));
  const commit = directory => {
    const result = spawnSync('git', ['-C', directory, 'rev-parse', 'HEAD'], {encoding: 'utf8'});
    assert.equal(result.status, 0); return result.stdout.trim();
  };
  const symbolizer = opt.profiles && opt.symbolize !== 'none' ? await symbolizerReceipt() : null;
  return {factoryCommit: commit(ROOT), sdkCommit: commit(join(ROOT, 'cdk-rsx')), files: hashes, symbolizer};
}

function compact(measurement, method) {
  const row = execution(measurement, method);
  return {instructions: row.instructions, heapPageInstructions: row.page_access_instructions,
    roundInstructions: row.executionAccounting.allAttemptRoundInstructions, attempt: row.attempt,
    executionAccounting: row.executionAccounting,
    disposition: row.disposition, moduleHash: row.module_hash,
    memoryDetailsAvailable: row.attempt.memory_details_available && !row.detail_truncated,
    accessedHeapRegions: row.accessed_pages, dirtyHeapRegions: row.dirty_pages,
    tracePath: measurement.tracePath, hostMillis: measurement.hostMillis,
    cycleDebit: measurement.metadata.cycleDebit};
}

// A trap is a measured result, not permission to manufacture a smaller success.
// Trace completeness failures stop the run, preserving the failed capture.
async function capture(session, id, label, method, invoke, profiling = false) {
  try {
    const measured = await traceCall(session, {canisterId: id, label, invoke,
      profile: profiling, expectedCalls: 1});
    return {ok: true, measured, endpoint: compact(measured, method)};
  } catch (error) {
    const measured = error.measurement;
    if (!measured?.summary.instructionTotalsComplete) throw error;
    return {ok: false, error: String(error.stack ?? error), endpoint: {
      tracePath: measured.tracePath, summary: measured.summary, hostMillis: measured.hostMillis,
      cycleDebit: measured.metadata.cycleDebit}, measured};
  }
}

function fractions(instructions, logicalOperations) {
  return {numerator: String(instructions), denominator: String(logicalOperations),
    unit: 'instructions_per_logical_operation'};
}

export async function main(argv = process.argv.slice(2)) {
  const opt = options(argv);
  if (opt.help) {console.log(HELP); return;}
  if (opt['dry-run']) {
    assert.ok(opt.cases, '--dry-run requires explicit --cases IDs');
    const rows = matrix(opt.cases.split(',').map(id => ({id})), opt);
    console.log(JSON.stringify({rows, count: rows.length, diagnosticRows: profileRows(rows, opt)}, json, 2)); return;
  }
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'], HELP);
  const output = resolve(opt.out);
  await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const results = [], diagnostics = [];
  let session, artifact, available, plan;
  try {
    await save(join(output, 'host-receipt.json'), {started: new Date().toISOString(), argv,
      options: opt, node: process.version, source: await sources(opt), pocketIcSha256: PINNED_POCKET_IC_SHA256});
    artifact = await loadArtifact(opt.artifact);
    await save(join(output, 'artifact.json'), artifact.receipt);
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const installedTransport = gzipSync(artifact.wasm);
    const installation = {transport: 'gzip', transportSha256: sha(installedTransport),
      transportBytes: installedTransport.length, canonicalWasmSha256: artifact.receipt.wasmSha256,
      scope: 'Management module_hash identifies submitted transport bytes. Instruction-profile module hashes identify the uncompressed installed module.'};
    await save(join(output, 'installation.json'), installation);
    await session.pic.installCode({canisterId: id, wasm: installedTransport, arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    available = await actor.cases();
    plan = matrix(available, opt);
    await save(join(output, 'plan.json'), {registeredCases: available, selectedRows: plan,
      selectedProfiles: profileRows(plan, opt), actualRowCount: plan.length});
    await save(join(output, 'footprint-installed.json'), await actor.footprint());
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), installation.transportSha256);
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    const noop = await capture(session, id, 'noop', 'noop', () => actor.noop());
    await save(join(output, 'noop.json'), {ok: noop.ok, endpoint: noop.endpoint, error: noop.error ?? null});
    assert.ok(noop.ok, noop.error);

    const setup = row => actor.setup(row.case_id, row.message_len, row.batch, row.seed, PATTERNS[row.pattern], row.distinct);
    async function record(row) {
      results.push(row); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
      console.log(`${row.row.label} ${row.row.case_id} ${row.row.message_len}B x${row.row.batch} ${row.row.context}: ${row.status}`);
    }
    for (const row of plan) {
      await actor.clear();
      const before = await actor.footprint();
      const staged = await capture(session, id, `${row.label}-setup`, 'setup', () => setup(row));
      const result = {row, status: 'pending', setup: {ok: staged.ok, endpoint: staged.endpoint,
        reply: staged.measured.value ?? null, error: staged.error ?? null}, footprintBefore: before,
        footprintStaged: await actor.footprint(), samples: []};
      if (!staged.ok || !staged.measured.value.ok) {
        result.status = staged.ok ? 'setup-rejected' : 'setup-error'; await actor.clear();
        result.footprintCleared = await actor.footprint(); await record(result); continue;
      }
      const fixture = staged.measured.value;
      assert.equal(fixture.batch, row.batch);
      assert.equal(row.batch % fixture.group_len, 0);
      const control = await capture(session, id, `${row.label}-control`, 'run', () => actor.run(fixture.fixture_id, 2));
      result.control = {ok: control.ok, endpoint: control.endpoint, reply: control.measured.value ?? null, error: control.error ?? null};
      if (control.ok) validateReply(control.measured.value, row, fixture, {control: true});
      result.status = control.ok ? 'measured' : 'control-error';
      for (let sample = 0; sample < opt.samples; sample++) {
        const measured = await capture(session, id, `${row.label}-s${sample}`, 'run', () => actor.run(fixture.fixture_id, row.mode));
        const reply = measured.measured.value;
        const value = {sample, ok: measured.ok, endpoint: measured.endpoint, reply: reply ?? null,
          error: measured.error ?? null};
        if (measured.ok && reply.ok) {
          validateReply(reply, row, fixture);
          value.endpointPerOperation = fractions(measured.endpoint.instructions, row.batch);
          value.bodyPerOperation = fractions(reply.body_instructions, row.batch);
        } else {
          result.status = measured.ok ? 'check-failed' : 'endpoint-error';
        }
        result.samples.push(value);
      }
      result.footprintAfter = await actor.footprint();
      await actor.clear(); result.footprintCleared = await actor.footprint();
      assert.equal(result.footprintCleared.active_fixtures, 0);
      await record(result);
    }

    for (const [index, row] of profileRows(plan, opt).entries()) {
      const pair = [];
      for (const profiling of [false, true]) {
        await actor.clear();
        const prepared = await setup(row);
        if (!prepared.ok) {pair.push({ok: false, status: 'setup-rejected', reply: prepared}); continue;}
        const measured = await capture(session, id, `p${index}-${profiling ? 'profile' : 'reference'}`, 'run',
          () => actor.run(prepared.fixture_id, row.mode), profiling);
        const item = {ok: measured.ok, endpoint: measured.endpoint, reply: measured.measured.value ?? null,
          error: measured.error ?? null};
        if (measured.ok && item.reply.ok) {
          validateReply(item.reply, row, prepared);
          if (profiling) {
            item.profile = profile(measured.measured);
            item.source = await symbolize(artifact, measured.measured.tracePath,
              join(output, `source-profile-${index}.json`), opt.symbolize);
          }
        }
        pair.push(item);
      }
      let observerInstructionDelta = null;
      if (pair.every(item => item.ok && item.reply.ok)) {
        assert.deepEqual(pair[0].reply.checksums, pair[1].reply.checksums,
          'Fresh identical fixtures must produce identical profile/reference results');
        observerInstructionDelta = BigInt(pair[1].endpoint.instructions) - BigInt(pair[0].endpoint.instructions);
      }
      diagnostics.push({row, pair, observerInstructionDelta,
        scope: 'Separate freshly staged fixtures with identical parameters and iteration ranges. No subtraction from primary rows.'});
    }
    await actor.clear();
    await save(join(output, 'profiles.json'), diagnostics);
    const finalFootprint = await actor.footprint();
    await inspectCanister(session, id, {label: 'finished'});
    const measuredRows = results.filter(row => row.status === 'measured').length;
    const status = measuredRows === plan.length && diagnostics.every(row => row.pair.every(item => item.ok && item.reply?.ok)) ? 'PASS' : 'PARTIAL';
    await save(join(output, 'results.json'), {status, registeredCases: available, plannedRows: plan.length,
      measuredRows, results, diagnostics, finalFootprint,
      scope: 'Actual whole-message traces are authoritative. Body includes driver loop, dynamic calls, checksum-slot writes, probes and faults between probes. No baseline/page subtraction or extrapolation.'});
    console.log(`${status}: ${measuredRows}/${plan.length} rows; results ${output}`);
    if (status !== 'PASS') process.exitCode = 1;
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), artifact: artifact?.receipt,
      available, plannedRows: plan?.length, results, diagnostics});
    throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
}
