#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';

const BASE = '/srv/shared/code/newstack/playground/lz4-generic-20261030';
const CODE = join(BASE, 'code');
const OUTPUT = join(BASE, 'results-gzip-correctness-001');
const ARTIFACT = join(BASE, 'artifact-001');
const EXPECTED_COMMIT = 'bc686ed40c83fbdbe7037f6d85cb88c78d68a57f';
const EXPECTED_WASM = '84a6c4d5d8b655f67798b807749bb57e3261b19eee67267609bad6dfcbfb9e4a';
const BINARY_SHA = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6';
const BINARY = `/srv/shared/code/newstack/playground/private-frozen-binaries/sha256/${BINARY_SHA}/pocket-ic`;
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (name, value) => writeFile(join(OUTPUT, name), JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const moduleAt = path => import(`${CODE}/${path}`);

function fixtures() {
  const text = Buffer.from('Actual Wasm gzip: exact input, checked CRC and ISIZE, bounded destination.\n');
  const raw = Buffer.alloc(2048);
  for (let i = 0; i < raw.length; i++) raw[i] = i % 17 < 13 ? text[i % text.length] : i % 251;
  const rows = [];
  for (const level of [1, 6]) {
    const encoded = gzipSync(raw, {level, mtime: 0});
    const add = (name, stagedRaw, bytes, expectedOk) => rows.push({
      name: `gzip-${level}-${name}`, level, direction: level === 1 ? 3 : 5,
      raw: Buffer.from(stagedRaw), encoded: Buffer.from(bytes), expectedOk,
    });
    add('valid', raw, encoded, true);
    add('empty-valid', Buffer.alloc(0), gzipSync(Buffer.alloc(0), {level, mtime: 0}), true);
    for (let missing = 1; missing <= 8; missing++) add(`truncated-${missing}`, raw, encoded.subarray(0, -missing), false);
    const crc = Buffer.from(encoded); crc[crc.length - 8] ^= 1;
    add('bad-crc', raw, crc, false);
    const size = Buffer.from(encoded); size[size.length - 4] ^= 1;
    add('bad-isize', raw, size, false);
    add('trailing-suffix', raw, Buffer.concat([encoded, Buffer.from([0])]), false);
    add('short-output', raw.subarray(0, -1), encoded, false);
    add('long-output', Buffer.concat([raw, Buffer.from([0])]), encoded, false);
  }
  assert.equal(rows.length, 30);
  return rows.map((row, index) => ({...row, index, inputOffset: index % 16, outputOffset: (index * 7 + 3) % 16}));
}

async function main() {
  await mkdir(OUTPUT);
  await mkdir(join(OUTPUT, 'outputs'));
  const sourceFiles = [fileURLToPath(import.meta.url), ...[
    'bench/minima-graph/measurement.mjs', 'bench/minima-graph/artifacts.mjs',
    'bench/minima/measurement.mjs', 'bench/minima/pic-http.mjs', 'crypto/bench/profile.mjs',
    'tests/pocketic/wire-client.mjs', 'tests/pocketic/wire-runtime.mjs',
    'tests/pocketic/.generated/wire-runtime.mjs', 'tests/pocketic/.generated/wire-codec.mjs',
    'tests/pocketic/package-lock.json', 'compression/bench/canister/src/driver/mod.rs',
  ].map(path => join(CODE, path))];
  const sources = await Promise.all(sourceFiles.map(async path => {
    const bytes = await readFile(path); return {path, bytes: bytes.length, sha256: sha(bytes)};
  }));
  const head = spawnSync('git', ['-C', CODE, 'rev-parse', 'HEAD'], {encoding: 'utf8'});
  assert.equal(head.status, 0); assert.equal(head.stdout.trim(), EXPECTED_COMMIT);
  await save('host-receipt.json', {started: new Date().toISOString(), argv: process.argv,
    cwd: process.cwd(), node: process.version, zlib: process.versions.zlib,
    command: 'CDK_RSX_BENCH_TMPDIR=/dev/shm/lz4gcheck node /srv/shared/code/newstack/playground/lz4-generic-20261030/gzip-correctness.mjs',
    temporaryRoot: process.env.CDK_RSX_BENCH_TMPDIR, sourceCommit: head.stdout.trim(), sources,
    artifact: ARTIFACT, expectedWasmSha256: EXPECTED_WASM, binary: BINARY, binarySha256: BINARY_SHA,
    scope: 'Standalone actual-Wasm gzip decoder correctness. No performance selection or native fallback claim.'});
  const [{createSession, traceCall, inspectCanister, PINNED_POCKET_IC_SHA256}, {loadArtifact},
    {createWireActor}, {execution}] = await Promise.all([
    moduleAt('bench/minima-graph/measurement.mjs'), moduleAt('bench/minima-graph/artifacts.mjs'),
    moduleAt('tests/pocketic/wire-client.mjs'), moduleAt('crypto/bench/profile.mjs'),
  ]);
  assert.equal(PINNED_POCKET_IC_SHA256, BINARY_SHA);
  const rows = fixtures();
  await save('cases.json', rows.map(({raw, encoded, ...row}) => ({...row,
    rawHex: raw.toString('hex'), rawBytes: raw.length, rawSha256: sha(raw),
    encodedHex: encoded.toString('hex'), encodedBytes: encoded.length, encodedSha256: sha(encoded),
    encodedOrigin: `Node ${process.version} zlib ${process.versions.zlib} gzip level ${row.level}; explicitly labelled mutations`}))) ;
  const results = [];
  let session;
  try {
    const artifact = await loadArtifact(ARTIFACT, 'gzip-correctness', iface => {
      assert.deepEqual(iface.methods.map(method => method.name).sort(),
        ['setup', 'reference', 'run', 'sample', 'footprint', 'clear', 'noop', 'probe'].sort());
    });
    assert.equal(artifact.receipt.wasmSha256, EXPECTED_WASM);
    assert.equal(artifact.receipt.commit, EXPECTED_COMMIT);
    assert.deepEqual(artifact.receipt.features, []);
    await save('artifact.json', artifact.receipt);
    session = await createSession({outputDir: OUTPUT, binaryPath: BINARY});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const installed = gzipSync(artifact.wasm, {mtime: 0});
    await save('installation.json', {canonicalWasmSha256: sha(artifact.wasm), transport: 'gzip',
      transportBytes: installed.length, transportSha256: sha(installed)});
    await session.pic.installCode({canisterId: id, wasm: installed, arg: artifact.init});
    const status = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'), sha(installed));
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    async function capture(label, method, invoke) {
      const measured = await traceCall(session, {canisterId: id, label, invoke, expectedCalls: 1});
      const row = execution(measured, method);
      assert.equal(row.module_hash, EXPECTED_WASM);
      return {reply: measured.value, endpoint: {instructions: row.instructions,
        pageAccessInstructions: row.page_access_instructions, executionAccounting: row.executionAccounting,
        attempt: row.attempt, disposition: row.disposition, moduleHash: row.module_hash,
        accessedHeapRegions: row.accessed_pages, dirtyHeapRegions: row.dirty_pages,
        memoryDetailsAvailable: row.attempt.memory_details_available && !row.detail_truncated,
        tracePath: measured.tracePath, cycleDebit: measured.metadata.cycleDebit}};
    }
    for (const row of rows) {
      await actor.clear();
      const setup = await capture(`${row.name}-setup`, 'setup', () => actor.setup(
        row.raw, 1, row.direction, row.inputOffset, row.outputOffset, false));
      assert.equal(setup.reply.ok, true, row.name);
      const fixture = setup.reply.fixture_id;
      const reference = await capture(`${row.name}-reference`, 'reference', () => actor.reference(fixture, row.encoded));
      assert.equal(reference.reply, true, row.name);
      const run = await capture(`${row.name}-run`, 'run', () => actor.run(fixture, false));
      assert.equal(run.reply.ok, row.expectedOk, row.name);
      assert.equal(run.reply.control, false, row.name);
      assert.equal(run.reply.logical_operations, 1, row.name);
      assert.equal(BigInt(run.reply.logical_input_bytes), BigInt(row.raw.length), row.name);
      assert.equal(run.reply.full_cohort_checked, true, row.name);
      let output = null;
      if (row.expectedOk) {
        assert.equal(run.reply.verified_outputs, 1, row.name);
        assert.deepEqual(run.reply.written, [row.raw.length], row.name);
        const bytes = Buffer.from(await actor.sample(fixture));
        assert.deepEqual(bytes, row.raw, row.name);
        const path = join(OUTPUT, 'outputs', `${row.name}.raw`);
        await writeFile(path, bytes, {flag: 'wx'});
        output = {path, bytes: bytes.length, sha256: sha(bytes)};
      } else {
        assert.equal(run.reply.verified_outputs, 0, row.name);
        assert.deepEqual(run.reply.written, [0xffff_ffff], row.name);
        assert.equal(run.reply.error, 'output/guard verification failed', row.name);
      }
      const {raw, encoded, ...definition} = row;
      results.push({case: definition, setup, reference, run, output});
      await save(`${String(row.index).padStart(2, '0')}-${row.name}.json`, results.at(-1));
      console.log(`${row.name}: ${row.expectedOk ? 'accepted exact bytes' : 'rejected without trap'}`);
    }
    await actor.clear();
    const footprint = await actor.footprint(); assert.equal(footprint.active_fixture, false);
    await inspectCanister(session, id, {label: 'finished'});
    await save('results.json', {status: 'PASS', cases: results.length,
      accepted: results.filter(row => row.case.expectedOk).length,
      rejected: results.filter(row => !row.case.expectedOk).length, results, finalFootprint: footprint,
      scope: 'Actual installed Wasm gzip decoding at both encoded levels: exact valid/empty output, trailer truncation, CRC/ISIZE, suffix and output-size rejection. Every setup/reference/run has a complete trace. Valid reports check destination guards; failed operations establish rejection without trap and do not expose invalid-case canary status. No speed claim.'});
    console.log(`PASS ${results.length} actual-Wasm gzip cases: ${OUTPUT}`);
  } catch (error) {
    await save('failure.json', {error: String(error.stack ?? error), results});
    throw error;
  } finally {
    if (session) await session.shutdown();
  }
}

main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
