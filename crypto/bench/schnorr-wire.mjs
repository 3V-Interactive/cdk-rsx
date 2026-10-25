#!/usr/bin/env node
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
import {BACKENDS, HINTS, PATTERNS, makeCorpus, validateCorpus, records, applicable, validateReply} from './schnorr-wire-vectors.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const replacer = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, replacer, 2) + '\n', {flag: 'wx'});
const HELP = `node crypto/bench/schnorr-wire.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY
  --batches 100        Actual incoming records in each update,1..500
  --populations many-keys-distinct    Optional: one-key-distinct,same-tuple
  --backends individual,pippenger-w5,jacobian-w6,jacobian-w7,jacobian-glv-w7,jacobian-glv-w8
  --hints none,public-y,public-and-nonce-y
  --patterns valid,invalid,mixed --samples 3
  --diagnostics wrong-public-y,wrong-nonce-y,invalid-s
     Optional: odd-public-y,odd-nonce-y,noncanonical-public-y,noncanonical-nonce-y
  --profiles 0|1        First selected row only; matched verify/control pair
  --symbolize auto|none|PATH
  --corpus PATH        Reverify and reuse exact archived signatures and hints
  --corpus-only        Write/reverify inputs without an artifact or server
All raw standard32B publicX,64B signature,32B message and optional checked Y
hints arrive in the measured call. No preparation call or key/result cache.\n`;

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {
    artifact: {type: 'string'}, out: {type: 'string'}, 'pocket-ic': {type: 'string'},
    batches: {type: 'string', default: '100'}, samples: {type: 'string', default: '3'},
    populations: {type: 'string', default: 'many-keys-distinct'},
    backends: {type: 'string', default: Object.keys(BACKENDS).join(',')},
    hints: {type: 'string', default: HINTS.join(',')}, patterns: {type: 'string', default: 'valid,invalid,mixed'},
    diagnostics: {type: 'string', default: 'wrong-public-y,wrong-nonce-y,invalid-s'},
    profiles: {type: 'string', default: '0'}, symbolize: {type: 'string', default: 'auto'},
    corpus: {type: 'string'}, 'corpus-only': {type: 'boolean'}, seed: {type: 'string', default: 'schnorr-wire-2026-10-25'},
    help: {type: 'boolean'},
  }});
  if (opt.help) {console.log(HELP); return;}
  assert.ok(opt.out && (opt['corpus-only'] || opt.artifact && opt['pocket-ic']), HELP);
  const list = (raw, allowed, empty = false) => {const values = raw === '' && empty ? [] : raw.split(',');
    assert.equal(new Set(values).size, values.length); assert.ok((empty || values.length) && values.every(v => allowed.includes(v))); return values;};
  const batches = opt.batches.split(',').map(Number);
  assert.ok(batches.length && new Set(batches).size === batches.length && batches.every(n => Number.isInteger(n) && n >= 1 && n <= 500));
  const selectedPopulations = list(opt.populations, ['many-keys-distinct', 'one-key-distinct', 'same-tuple']);
  const backends = list(opt.backends, Object.keys(BACKENDS)), hints = list(opt.hints, HINTS);
  const patterns = list(opt.patterns, ['valid', 'invalid', 'mixed']);
  const diagnostics = list(opt.diagnostics, PATTERNS.filter(p => !['valid','invalid','mixed'].includes(p)), true);
  assert.ok(/^\d+$/.test(opt.samples) && Number(opt.samples) >= 1 && Number(opt.samples) <= 32);
  assert.ok(['0', '1'].includes(opt.profiles));
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], profileDiagnostics = [];
  let session;
  try {
    const begin = performance.now();
    const corpus = opt.corpus ? JSON.parse(await readFile(resolve(opt.corpus), 'utf8')) : makeCorpus(Math.max(...batches), opt.seed);
    const clientGenerationMillis = performance.now() - begin;
    const verifyBegin = performance.now(); validateCorpus(corpus, Math.max(...batches), selectedPopulations);
    const clientVerificationMillis = performance.now() - verifyBegin;
    const corpusBytes = Buffer.from(JSON.stringify(corpus, replacer, 2) + '\n');
    await writeFile(join(output, 'generated-corpus.json'), corpusBytes, {flag: 'wx'});
    const sourceNames = ['schnorr-wire.mjs', 'schnorr-wire-vectors.mjs', 'profile.mjs', 'artifacts.mjs',
      '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../bench/minima-graph/measurement.mjs',
      '../../bench/minima/measurement.mjs', '../../bench/minima/pic-http.mjs',
      '../../tests/pocketic/node_modules/@noble/curves/package.json',
      '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/weierstrass.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/modular.js'];
    const sources = Object.fromEntries(await Promise.all(sourceNames.map(async name => {
      const path = resolve(HERE, name), bytes = await readFile(path); return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
    })));
    const noblePackage = JSON.parse(await readFile(resolve(HERE, '../../tests/pocketic/node_modules/@noble/curves/package.json'), 'utf8'));
    assert.equal(noblePackage.version, '1.9.7', 'Requalify independent signer/API if installed version changes');
    await save(join(output, 'host-receipt.json'), {argv, options: opt, sources, node: process.version,
      corpusSha256: sha(corpusBytes), corpusBytes: corpusBytes.length, clientGenerationMillis, clientVerificationMillis,
      clientWork: 'Independent @noble/curves1.9.7 BIP340 signing/reverification; deterministic synthetic secret/message/aux bytes; even-Y hints independently checked on-curve and canonical. Exact archived records reused for every mode.'});
    if (opt['corpus-only']) {console.log(`PASS corpus only: ${output}`); return;}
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
        invoke: async () => decodeWireResponse(artifact.iface, 'fresh_verify_schnorr',
          await session.pic.updateCall({canisterId: id, method: 'fresh_verify_schnorr', arg: bytes}))});
      const turn = execution(capture, 'fresh_verify_schnorr'); assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      return {raw: capture, value: {reply: capture.value, requestBytes: bytes.length, requestSha256: sha(bytes),
        requestBase64: Buffer.from(bytes).toString('base64'), instructions: turn.instructions,
        heapPageInstructions: turn.page_access_instructions, executionAccounting: turn.executionAccounting,
        hostMillis: capture.hostMillis, cycleDebit: capture.metadata.cycleDebit,
        attempt: turn.attempt, disposition: turn.disposition, tracePath: capture.tracePath}};
    }
    for (const populationId of selectedPopulations) for (const count of batches)
      for (const backendName of backends) for (const hintMode of hints) {
      const backend = BACKENDS[backendName], population = corpus.populations.find(p => p.id === populationId);
      const label = `r${String(rows.length).padStart(4, '0')}`;
      const encode = (pattern, control = false) => encodeWireArgs(artifact.iface, 'fresh_verify_schnorr',
        [records(population, count, hintMode, pattern), backend, control]);
      const packet = encode('valid'); assert.ok(packet.length <= 131072);
      const row = {population: populationId, logicalOperations: count, backend: backendName, backendId: backend,
        hintMode, messageBytes: 32, requestBytes: packet.length, samples: [], control: null, diagnostics: []};
      const control = await measured(`${label}-control`, encode('valid', true));
      validateReply(control.value.reply, count, 'valid', backend, hintMode, {control: true}); row.control = control.value;
      for (const pattern of patterns) for (let sample = 0; sample < Number(opt.samples); sample++) {
        const capture = await measured(`${label}-${pattern}-s${sample}`, encode(pattern));
        validateReply(capture.value.reply, count, pattern, backend, hintMode);
        row.samples.push({pattern, sample, ...capture.value,
          perActualSignature: {numerator: capture.value.instructions, denominator: count}});
      }
      for (const pattern of diagnostics.filter(p => applicable(p, hintMode))) {
        const capture = await measured(`${label}-${pattern}`, encode(pattern));
        validateReply(capture.value.reply, count, pattern, backend, hintMode);
        row.diagnostics.push({pattern, ...capture.value});
      }
      if (opt.profiles === '1' && rows.length === 0) {
        for (const control of [false, true]) {
          const bytes = encode('valid', control), kind = control ? 'control' : 'verify';
          const reference = await measured(`${label}-${kind}-reference`, bytes);
          const captured = await measured(`${label}-${kind}-profile`, bytes, true);
          validateReply(captured.value.reply, count, 'valid', backend, hintMode, {control});
          assert.deepEqual(reference.value.reply.verified, captured.value.reply.verified);
          profileDiagnostics.push({population: populationId, logicalOperations: count, backend: backendName, hintMode,
            kind, reference: reference.value, captured: captured.value, profile: profile(captured.raw),
            source: await symbolize(artifact, captured.raw.tracePath, join(output, `source-${kind}.json`), opt.symbolize),
            observerInstructionDelta: BigInt(captured.value.instructions) - BigInt(reference.value.instructions)});
        }
      }
      rows.push(row); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, replacer) + '\n');
      const valid = row.samples.find(s => s.pattern === 'valid');
      console.log(`${populationId} N${count} ${backendName}/${hintMode}: ${packet.length}B` +
        (valid ? ` whole${valid.instructions} body${valid.reply.body_instructions} singles${valid.reply.individual_checks}` : ''));
    }
    await inspectCanister(session, id, {label: 'finished'});
    await save(join(output, 'results.json'), {status: 'PASS', primaryLogicalOperations: 100, rows, profileDiagnostics,
      scope: 'Fresh standard BIP34032B publicX/64B signature/32B message plus optional checked even-Y coordinates all arrive in one call. No prior preparation or point/result cache. Body includes all input validation, fresh descriptors/workspace, transcript/MSM and complete individual fallback if aggregate fails, plus temporary destruction. Endpoint includes actual Wire/lifecycle/reply/page charges. Accepted aggregate rows use the prototype transcript-weighted policy, not N independent single equations. Whole-message and physical-attempt/DTS totals remain separate; no controls/page subtraction.'});
    const summaryRows = rows.flatMap(row => patterns.map(pattern => {
      const samples = row.samples.filter(s => s.pattern === pattern);
      const stats = getter => {
        const values = samples.map(s => BigInt(getter(s))), total = values.reduce((a, b) => a + b, 0n);
        assert.ok(Number.isSafeInteger(Number(total)));
        return {sum: total.toString(), samples: values.length, mean: Number(total) / values.length,
          min: values.reduce((a, b) => a < b ? a : b).toString(), max: values.reduce((a, b) => a > b ? a : b).toString(),
          perActualRecordMean: Number(total) / values.length / row.logicalOperations};
      };
      return {population: row.population, records: row.logicalOperations, backend: row.backend, hints: row.hintMode,
        pattern, requestBytes: row.requestBytes, whole: stats(s => s.instructions), body: stats(s => s.reply.body_instructions),
        pages: stats(s => s.heapPageInstructions), cycleDebit: stats(s => s.cycleDebit),
        physicalRound: stats(s => s.executionAccounting.allAttemptRoundInstructions),
        aggregateAttempts: samples[0].reply.aggregate_attempts, individualChecks: samples[0].reply.individual_checks,
        fallbackUsed: samples[0].reply.fallback_used, workspaceBytes: samples[0].reply.workspace_bytes};
    }));
    await save(join(output, 'summary.json'), {status: 'PASS', corpusSha256: sha(corpusBytes), rows: summaryRows,
      note: 'Only actual requested cohorts; accepted aggregate rows and complete single-verifier fallback remain distinguished. Instruction and page totals are never subtracted.'});
    const columns = ['population','records','backend','hints','pattern','requestBytes','wholeMean','bodyMean','pagesMean',
      'wholePerRecordMean','bodyPerRecordMean','physicalRoundMean','cycleDebitMean','aggregateAttempts','individualChecks','fallbackUsed','workspaceBytes'];
    const csvRows = summaryRows.map(row => [row.population, row.records, row.backend, row.hints, row.pattern, row.requestBytes,
      row.whole.mean, row.body.mean, row.pages.mean, row.whole.perActualRecordMean, row.body.perActualRecordMean,
      row.physicalRound.mean, row.cycleDebit.mean, row.aggregateAttempts, row.individualChecks, row.fallbackUsed, row.workspaceBytes]);
    await writeFile(join(output, 'summary.csv'), [columns, ...csvRows].map(row => row.join(',')).join('\n') + '\n', {flag: 'wx'});
    console.log(`PASS: ${rows.length} fresh Schnorr rows; ${output}`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, profileDiagnostics}); throw error;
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
