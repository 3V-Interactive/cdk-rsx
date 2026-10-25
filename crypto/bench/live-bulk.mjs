#!/usr/bin/env node
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {parseArgs} from 'node:util';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, traceCall, inspectCanister} from '../../bench/minima-graph/measurement.mjs';
import {createWireActor, encodeWireArgs, decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {execution, profile, symbolize} from './profile.mjs';
import {populations, records, validateBulk} from './live-bulk-vectors.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const HELP = `node crypto/bench/live-bulk.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY
  --batches 100,1        Primary100 actual signatures per update plus N1 diagnostic companion
  --samples 1           Samples per population/pattern/mode (1..32)
  --patterns valid,invalid,mixed
  --profiles 1          Enable matched bounded profiles (0 or1)
  --profile-populations same-tuple    Comma-separated exact populations
  --symbolize auto|none|PATH
Populations: same-tuple, one-key-distinct, many-keys-distinct. Maximum500 records.
All verification inputs and hints arrive in one actual Wire request; key preparation is separate.\n`;

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {
    artifact: {type: 'string'}, out: {type: 'string'}, 'pocket-ic': {type: 'string'},
    batches: {type: 'string', default: '100,1'}, samples: {type: 'string', default: '1'},
    patterns: {type: 'string', default: 'valid,invalid,mixed'}, profiles: {type: 'string', default: '1'},
    'profile-populations': {type: 'string', default: 'same-tuple'}, symbolize: {type: 'string', default: 'auto'},
    seed: {type: 'string', default: 'crypto-bulk-2026-10-25'}, help: {type: 'boolean'},
  }});
  if (opt.help) {console.log(HELP); return;}
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'], HELP);
  const batches = opt.batches.split(',').map(Number), patterns = opt.patterns.split(','), selectedProfiles = opt['profile-populations'].split(',');
  assert.ok(batches.length && new Set(batches).size === batches.length && batches.every(n => Number.isInteger(n) && n >= 1 && n <= 500));
  assert.ok(patterns.length && new Set(patterns).size === patterns.length && patterns.every(p => ['valid', 'invalid', 'mixed'].includes(p)));
  assert.ok(/^\d+$/.test(opt.samples) && Number(opt.samples) >= 1 && Number(opt.samples) <= 32);
  assert.ok(['0', '1'].includes(opt.profiles));
  assert.ok(selectedProfiles.every(p => ['same-tuple', 'one-key-distinct', 'many-keys-distinct'].includes(p)));
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], diagnostics = [];
  let session;
  try {
    const started = performance.now(), corpus = populations(Math.max(...batches), opt.seed);
    const clientGenerationMillis = performance.now() - started;
    const corpusBytes = Buffer.from(JSON.stringify(corpus, json, 2) + '\n');
    await writeFile(join(output, 'generated-corpus.json'), corpusBytes, {flag: 'wx'});
    const sourceNames = ['live-bulk.mjs', 'live-bulk-vectors.mjs', 'live-hint-vectors.mjs', 'profile.mjs', 'artifacts.mjs',
      '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../bench/minima-graph/measurement.mjs',
      '../../bench/minima/measurement.mjs', '../../bench/minima/pic-http.mjs'];
    const sources = Object.fromEntries(await Promise.all(sourceNames.map(async name => {
      const path = resolve(HERE, name), bytes = await readFile(path); return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
    })));
    await save(join(output, 'host-receipt.json'), {argv, options: opt, sources, node: process.version,
      corpusSha256: sha(corpusBytes), corpusBytes: corpusBytes.length, clientGenerationMillis,
      generator: corpus.generator, openssl: corpus.openssl,
      clientWork: 'Synthetic keys/messages and independent OpenSSL signatures; low-S normalization and OpenSSL verification; each public inverse computed with BigInt. All outside IC timing.'});
    const artifact = await loadArtifact(opt.artifact); await save(join(output, 'artifact.json'), artifact.receipt);
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const transport = gzipSync(artifact.wasm);
    await save(join(output, 'installation.json'), {transport: 'gzip', transportSha256: sha(transport), canonicalWasmSha256: artifact.receipt.wasmSha256});
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    async function measured(label, method, bytes, profiling = false) {
      const capture = await traceCall(session, {canisterId: id, label, expectedCalls: 1, profile: profiling,
        invoke: async () => decodeWireResponse(artifact.iface, method,
          await session.pic.updateCall({canisterId: id, method, arg: bytes}))});
      const turn = execution(capture, method); assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      return {raw: capture, value: {reply: capture.value, requestBytes: bytes.length, requestSha256: sha(bytes),
        requestBase64: Buffer.from(bytes).toString('base64'), instructions: turn.instructions,
        heapPageInstructions: turn.page_access_instructions, hostMillis: capture.hostMillis,
        cycleDebit: capture.metadata.cycleDebit, attempt: turn.attempt, disposition: turn.disposition, executionAccounting: turn.executionAccounting, tracePath: capture.tracePath}};
    }
    for (const population of corpus.populations) for (const count of batches) {
      const label = `${population.id}-n${count}`;
      await actor.clear();
      const keys = population.keys.slice(0, population.id === 'many-keys-distinct' ? count : 1)
        .map(value => Uint8Array.from(Buffer.from(value, 'hex')));
      const prepareBytes = encodeWireArgs(artifact.iface, 'live_prepare_ecdsa_keys', [keys]);
      assert.ok(prepareBytes.length <= 131072);
      const prepared = await measured(`${label}-prepare`, 'live_prepare_ecdsa_keys', prepareBytes);
      assert.equal(prepared.value.reply.ok, true, prepared.value.reply.error);
      const generation = prepared.value.reply.key_id;
      const encode = (hinted, pattern = 'valid', control = false) => encodeWireArgs(artifact.iface,
        'live_verify_ecdsa_bulk', [generation, records(population, count, hinted, pattern), control]);
      const normalBytes = encode(false), hintedBytes = encode(true);
      assert.equal(hintedBytes.length - normalBytes.length, count * 32);
      assert.ok(hintedBytes.length <= 131072);
      const row = {population: population.id, logicalOperations: count, cachedKeys: keys.length,
        prepare: prepared.value, footprintPrepared: await actor.footprint(), controls: {}, samples: [], wrongHints: null};
      assert.equal(row.footprintPrepared.active_live_keys, keys.length);
      for (const mode of ['normal', 'hinted']) {
        const bytes = encode(mode === 'hinted', 'valid', true);
        const control = await measured(`${label}-${mode}-control`, 'live_verify_ecdsa_bulk', bytes);
        validateBulk(control.value.reply, count, 'valid', {control: true}); row.controls[mode] = control.value;
      }
      for (const pattern of patterns) for (let sample = 0; sample < Number(opt.samples); sample++) {
        const pair = {pattern, sample};
        for (const mode of (sample % 2 ? ['hinted', 'normal'] : ['normal', 'hinted'])) {
          const capture = await measured(`${label}-${pattern}-s${sample}-${mode}`, 'live_verify_ecdsa_bulk', encode(mode === 'hinted', pattern));
          validateBulk(capture.value.reply, count, pattern);
          pair[mode] = {...capture.value, perActualSignature: {numerator: capture.value.instructions, denominator: count}};
        }
        pair.wholeInstructionSaving = BigInt(pair.normal.instructions) - BigInt(pair.hinted.instructions);
        pair.bodyInstructionSaving = BigInt(pair.normal.reply.body_instructions) - BigInt(pair.hinted.reply.body_instructions);
        row.samples.push(pair);
      }
      const wrong = await measured(`${label}-wrong-hints`, 'live_verify_ecdsa_bulk', encode(true, 'wrong-hint'));
      validateBulk(wrong.value.reply, count, 'wrong-hint'); row.wrongHints = wrong.value;
      if (opt.profiles === '1' && count <= 100 && selectedProfiles.includes(population.id)) {
        for (const [mode, hinted, control] of [['normal', false, false], ['hinted', true, false], ['hinted-control', true, true]]) {
          const bytes = encode(hinted, 'valid', control);
          const reference = await measured(`${label}-${mode}-reference`, 'live_verify_ecdsa_bulk', bytes);
          const captured = await measured(`${label}-${mode}-profile`, 'live_verify_ecdsa_bulk', bytes, true);
          validateBulk(captured.value.reply, count, 'valid', {control});
          assert.deepEqual(reference.value.reply.verified, captured.value.reply.verified);
          diagnostics.push({population: population.id, logicalOperations: count, mode, reference: reference.value,
            captured: captured.value, profile: profile(captured.raw),
            source: await symbolize(artifact, captured.raw.tracePath, join(output, `source-${label}-${mode}.json`), opt.symbolize),
            observerInstructionDelta: BigInt(captured.value.instructions) - BigInt(reference.value.instructions)});
        }
      }
      await actor.clear(); row.footprintCleared = await actor.footprint(); assert.equal(row.footprintCleared.active_live_keys, 0);
      rows.push(row); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
      const valid = row.samples.find(sample => sample.pattern === 'valid');
      console.log(`${label}: ${count} actual records/update, ${keys.length} keys, payload ${normalBytes.length}/${hintedBytes.length}B` +
        (valid ? `, whole normal/hint ${valid.normal.instructions}/${valid.hinted.instructions}` : ''));
    }
    await save(join(output, 'results.json'), {status: 'PASS', primaryLogicalOperations: 100, batches, rows, diagnostics,
      scope: 'Every record participates in its one actual update. Whole-message totals include Wire payloads, decoding, per-record parsing/checks, full verification and replies. Key preparation and client generation are separate; controls and raw body intervals are diagnostic; no page/control subtraction.'});
    console.log(`PASS: ${rows.length} population/batch rows; ${output}`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, diagnostics}); throw error;
  } finally {
    if (session) {
      await session.shutdown();
      const directory = join(output, 'session'), stopped = JSON.parse(await readFile(join(directory, 'shutdown.json'))), binary = join(directory, 'pocket-ic');
      if (stopped.exitCode === 0 && sha(await readFile(binary)) === session.receipt.binarySha256) {
        await unlink(binary); await save(join(directory, 'closed-binary-removal.json'), {reason: 'Owned server stopped; redundant executable removed', sha256: session.receipt.binarySha256});
      }
    }
  }
}
if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
}
