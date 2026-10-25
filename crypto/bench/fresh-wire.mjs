#!/usr/bin/env node
// Primary workload: every caller-supplied key/signature/hint in this one call.
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {parseArgs} from 'node:util';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, traceCall, inspectCanister} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {execution, profile, symbolize} from './profile.mjs';
import {populations} from './live-bulk-vectors.mjs';
import {BACKENDS, freshRecords, validateCorpus, validateFresh} from './fresh-wire-vectors.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const HELP = `node crypto/bench/fresh-wire.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY
  --batches 100         Actual records in one update; optional diagnostic1..500
  --populations many-keys-distinct,one-key-distinct,same-tuple
  --backends direct,native    Primary fresh direct GLV/native controls
     Optional: native-call-reuse,native-jacobian,native-window8,native-constants
     Fresh batch: batch-native,batch-jacobian,batch-window8
     Packed batch: packed-native,packed-jacobian,packed-window8
     Fixed G windows: packed-gwindow8,packed-gwindow10,packed-gwindow12
  --encodings compressed,uncompressed   --patterns valid,invalid,mixed
  --hints ordinary,hinted    Checked-hint candidates run hinted requests only
  --samples 3 --profiles 0   Profiles apply to first selected row only
  --corpus PATH         Reuse exact archived independent OpenSSL corpus
  --symbolize auto|none|PATH
No public-key preparation call or persistent key cache is used.\n`;

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {
    artifact: {type: 'string'}, out: {type: 'string'}, 'pocket-ic': {type: 'string'},
    batches: {type: 'string', default: '100'}, samples: {type: 'string', default: '3'},
    populations: {type: 'string', default: 'many-keys-distinct,one-key-distinct,same-tuple'},
    backends: {type: 'string', default: 'direct,native'}, encodings: {type: 'string', default: 'compressed,uncompressed'},
    hints: {type: 'string', default: 'ordinary,hinted'}, patterns: {type: 'string', default: 'valid,invalid,mixed'},
    profiles: {type: 'string', default: '0'}, symbolize: {type: 'string', default: 'auto'}, corpus: {type: 'string'},
    seed: {type: 'string', default: 'fresh-wire-2026-10-25'}, help: {type: 'boolean'},
  }});
  if (opt.help) {console.log(HELP); return;}
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'], HELP);
  const list = (raw, allowed) => {const values = raw.split(','); assert.equal(new Set(values).size, values.length);
    assert.ok(values.length && values.every(value => allowed.includes(value))); return values;};
  const batches = opt.batches.split(',').map(Number);
  assert.ok(batches.length && new Set(batches).size === batches.length && batches.every(n => Number.isInteger(n) && n >= 1 && n <= 500));
  const selectedPopulations = list(opt.populations, ['many-keys-distinct', 'one-key-distinct', 'same-tuple']);
  const backends = list(opt.backends, Object.keys(BACKENDS)), encodings = list(opt.encodings, ['compressed', 'uncompressed']);
  const hints = list(opt.hints, ['ordinary', 'hinted']), patterns = list(opt.patterns, ['valid', 'invalid', 'mixed']);
  assert.ok(/^\d+$/.test(opt.samples) && Number(opt.samples) >= 1 && Number(opt.samples) <= 32);
  assert.ok(['0', '1'].includes(opt.profiles));
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], diagnostics = [];
  let session;
  try {
    const begin = performance.now();
    const corpus = opt.corpus ? JSON.parse(await readFile(resolve(opt.corpus), 'utf8')) : populations(Math.max(...batches), opt.seed);
    const clientGenerationMillis = performance.now() - begin;
    const verifyBegin = performance.now(); validateCorpus(corpus, Math.max(...batches), selectedPopulations);
    const clientVerificationMillis = performance.now() - verifyBegin;
    const corpusBytes = Buffer.from(JSON.stringify(corpus, json, 2) + '\n');
    await writeFile(join(output, 'generated-corpus.json'), corpusBytes, {flag: 'wx'});
    const sourceNames = ['fresh-wire.mjs', 'fresh-wire-vectors.mjs', 'live-bulk-vectors.mjs', 'live-hint-vectors.mjs',
      'profile.mjs', 'artifacts.mjs', '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../bench/minima-graph/measurement.mjs',
      '../../bench/minima/measurement.mjs', '../../bench/minima/pic-http.mjs'];
    const sources = Object.fromEntries(await Promise.all(sourceNames.map(async name => {
      const path = resolve(HERE, name), bytes = await readFile(path); return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
    })));
    await save(join(output, 'host-receipt.json'), {argv, options: opt, sources, node: process.version,
      corpusSha256: sha(corpusBytes), corpusBytes: corpusBytes.length, clientGenerationMillis, clientVerificationMillis,
      clientWork: 'Independent OpenSSL signatures with low-S normalization/reverification and BigInt public inverses; archived exact bytes reused for every backend.'});
    const artifact = await loadArtifact(opt.artifact); await save(join(output, 'artifact.json'), artifact.receipt);
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const transport = gzipSync(artifact.wasm);
    await save(join(output, 'installation.json'), {transport: 'gzip', transportSha256: sha(transport), canonicalWasmSha256: artifact.receipt.wasmSha256});
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    async function measured(label, bytes, profiling = false) {
      const capture = await traceCall(session, {canisterId: id, label, expectedCalls: 1, profile: profiling,
        invoke: async () => decodeWireResponse(artifact.iface, 'fresh_verify_ecdsa',
          await session.pic.updateCall({canisterId: id, method: 'fresh_verify_ecdsa', arg: bytes}))});
      const turn = execution(capture, 'fresh_verify_ecdsa'); assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      return {raw: capture, value: {reply: capture.value, requestBytes: bytes.length, requestSha256: sha(bytes),
        requestBase64: Buffer.from(bytes).toString('base64'), instructions: turn.instructions,
        heapPageInstructions: turn.page_access_instructions, hostMillis: capture.hostMillis,
        cycleDebit: capture.metadata.cycleDebit, attempt: turn.attempt, disposition: turn.disposition, executionAccounting: turn.executionAccounting, tracePath: capture.tracePath}};
    }
    for (const populationId of selectedPopulations) for (const count of batches)
      for (const encoding of encodings) for (const backendName of backends) for (const hintMode of hints) {
      const backend = BACKENDS[backendName], hinted = hintMode === 'hinted';
      if (backend >= 3 && !hinted) continue;
      const population = corpus.populations.find(row => row.id === populationId); assert.ok(population);
      const label = `r${String(rows.length).padStart(4, '0')}`;
      const encode = (pattern, control = false) => encodeWireArgs(artifact.iface, 'fresh_verify_ecdsa',
        [freshRecords(population, count, hinted, pattern, encoding), backend, control]);
      const packet = encode('valid'); assert.ok(packet.length <= 131072);
      const row = {population: populationId, logicalOperations: count, encoding, backend: backendName, backendId: backend,
        hintMode, requestBytes: packet.length, samples: [], control: null, wrongHints: null};
      const control = await measured(`${label}-control`, encode('valid', true));
      validateFresh(control.value.reply, populationId, count, 'valid', backend, {control: true}); row.control = control.value;
      for (const pattern of patterns) for (let sample = 0; sample < Number(opt.samples); sample++) {
        const capture = await measured(`${label}-${pattern}-s${sample}`, encode(pattern));
        validateFresh(capture.value.reply, populationId, count, pattern, backend);
        row.samples.push({pattern, sample, ...capture.value,
          perActualSignature: {numerator: capture.value.instructions, denominator: count}});
      }
      if (hinted) {
        const capture = await measured(`${label}-wrong-hints`, encode('wrong-hint'));
        validateFresh(capture.value.reply, populationId, count, 'wrong-hint', backend); row.wrongHints = capture.value;
      }
      if (opt.profiles === '1' && rows.length === 0) {
        for (const control of [false, true]) {
          const bytes = encode('valid', control), kind = control ? 'control' : 'verify';
          const reference = await measured(`${label}-${kind}-reference`, bytes);
          const captured = await measured(`${label}-${kind}-profile`, bytes, true);
          validateFresh(captured.value.reply, populationId, count, 'valid', backend, {control});
          assert.deepEqual(reference.value.reply.verified, captured.value.reply.verified);
          diagnostics.push({population: populationId, logicalOperations: count, encoding, backend: backendName, hintMode,
            kind, reference: reference.value, captured: captured.value, profile: profile(captured.raw),
            source: await symbolize(artifact, captured.raw.tracePath, join(output, `source-${kind}.json`), opt.symbolize),
            observerInstructionDelta: BigInt(captured.value.instructions) - BigInt(reference.value.instructions)});
        }
      }
      rows.push(row); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
      const valid = row.samples.find(sample => sample.pattern === 'valid');
      console.log(`${populationId} N${count} ${encoding} ${backendName}/${hintMode}: ${packet.length}B` +
        (valid ? ` whole${valid.instructions} body${valid.reply.body_instructions} tables${valid.reply.native_tables_built}` : ''));
    }
    await inspectCanister(session, id, {label: 'finished'});
    await save(join(output, 'results.json'), {status: 'PASS', primaryLogicalOperations: 100, rows, diagnostics,
      scope: 'All SEC1 public keys, digests, signatures and hints arrive in the measured update. No key preparation or prior-call cache. Body includes fresh key parsing/validation, all temporary tables/constants/local lookup structures and cleanup. Whole endpoint additionally includes actual Wire decode/reply. No control/page subtraction.'});
    console.log(`PASS: ${rows.length} fresh incoming-key rows; ${output}`);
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
