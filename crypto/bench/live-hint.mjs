#!/usr/bin/env node
// Actual compact signature/hint requests; fixture inputs are never staged here.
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
import {inverse, ORDER, scalarBytes, vectors} from './live-hint-vectors.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const HELP = `node crypto/bench/live-hint.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY
  --count 32       Distinct independent low-S signatures (default32, minimum32)
  --samples 1      Normal/hint pairs per signature (1..32)
  --profiles 1     First vectors with matched profile companions (0..8)
  --symbolize auto|none|PATH   LLVM symbolizer (defaultauto)
All normal/hinted verification arguments arrive in the measured Wire request.
Public-key parsing/table preparation occurs in its own measured update.\n`;

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {
    artifact: {type: 'string'}, out: {type: 'string'}, 'pocket-ic': {type: 'string'},
    count: {type: 'string', default: '32'}, samples: {type: 'string', default: '1'},
    profiles: {type: 'string', default: '1'}, symbolize: {type: 'string', default: 'auto'}, help: {type: 'boolean'},
  }});
  if (opt.help) {console.log(HELP); return;}
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'], HELP);
  const integer = (text, min, max) => /^\d+$/.test(text) && Number(text) >= min && Number(text) <= max;
  assert.ok(integer(opt.count, 32, 64)); assert.ok(integer(opt.samples, 1, 32)); assert.ok(integer(opt.profiles, 0, 8));
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], diagnostics = [];
  let session;
  try {
    const corpusPath = resolve(HERE, '../algo/secp256k1/tests/vectors/independent-ecdsa.csv');
    const corpus = await readFile(corpusPath), selected = vectors(corpus.toString(), Number(opt.count));
    const sourceNames = ['live-hint.mjs', 'live-hint-vectors.mjs', 'profile.mjs', 'artifacts.mjs',
      '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../bench/minima-graph/measurement.mjs',
      '../../bench/minima/measurement.mjs', '../../bench/minima/pic-http.mjs'];
    const sources = Object.fromEntries(await Promise.all(sourceNames.map(async name => {
      const path = resolve(HERE, name), bytes = await readFile(path); return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
    })));
    await save(join(output, 'host-receipt.json'), {argv, options: opt, node: process.version, sources,
      corpus: {path: corpusPath, sha256: sha(corpus), bytes: corpus.length},
      clientHint: 'JavaScript BigInt extended Euclidean inverse of public signature scalar s modulo secp256k1 order; outside IC timing.'});
    const artifact = await loadArtifact(opt.artifact); await save(join(output, 'artifact.json'), artifact.receipt);
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    const transport = gzipSync(artifact.wasm);
    await save(join(output, 'installation.json'), {transport: 'gzip', transportSha256: sha(transport),
      transportBytes: transport.length, canonicalWasmSha256: artifact.receipt.wasmSha256});
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    const status = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'), sha(transport));
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    async function measured(label, method, bytes, profiling = false) {
      const result = await traceCall(session, {canisterId: id, label, expectedCalls: 1, profile: profiling,
        invoke: async () => decodeWireResponse(artifact.iface, method,
          await session.pic.updateCall({canisterId: id, method, arg: bytes}))});
      const turn = execution(result, method);
      assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      return {raw: result, value: {reply: result.value, requestBytes: bytes.length,
        requestSha256: sha(bytes), requestBase64: Buffer.from(bytes).toString('base64'),
        instructions: turn.instructions, heapPageInstructions: turn.page_access_instructions,
        hostMillis: result.hostMillis, cycleDebit: result.metadata.cycleDebit,
        attempt: turn.attempt, disposition: turn.disposition, executionAccounting: turn.executionAccounting, tracePath: result.tracePath}};
    }
    for (const [index, vector] of selected.entries()) {
      await actor.clear();
      const started = performance.now(), hint = scalarBytes(inverse(vector.s));
      const clientInverseMillis = performance.now() - started;
      let badInverse = (inverse(vector.s) + 1n) % ORDER; if (!badInverse) badInverse = 1n;
      assert.notEqual(vector.s * badInverse % ORDER, 1n);
      const prepareBytes = encodeWireArgs(artifact.iface, 'live_prepare_ecdsa', [vector.key]);
      const prepared = await measured(`v${index}-prepare`, 'live_prepare_ecdsa', prepareBytes);
      assert.equal(prepared.value.reply.ok, true, prepared.value.reply.error);
      const keyId = prepared.value.reply.key_id;
      const args = provided => [keyId, vector.digest, vector.signature, provided];
      const normalBytes = encodeWireArgs(artifact.iface, 'live_verify_ecdsa', args(null));
      const hintedBytes = encodeWireArgs(artifact.iface, 'live_verify_ecdsa', args({some: hint}));
      assert.equal(hintedBytes.length, normalBytes.length + 32);
      assert.ok(hintedBytes.length <= 512);
      const row = {vectorId: vector.id, keyHex: Buffer.from(vector.key).toString('hex'),
        digestHex: Buffer.from(vector.digest).toString('hex'), signatureHex: Buffer.from(vector.signature).toString('hex'),
        hintHex: Buffer.from(hint).toString('hex'), clientInverseMillis, prepare: prepared.value, pairs: []};
      for (let sample = 0; sample < Number(opt.samples); sample++) {
        const pair = {sample};
        for (const mode of ((index + sample) % 2 ? ['hinted', 'normal'] : ['normal', 'hinted'])) {
          const bytes = mode === 'normal' ? normalBytes : hintedBytes;
          const measurement = await measured(`v${index}-s${sample}-${mode}`, 'live_verify_ecdsa', bytes);
          assert.equal(measurement.value.reply.ok, true, measurement.value.reply.error);
          assert.equal(measurement.value.reply.verified, true, vector.id);
          pair[mode] = measurement.value;
        }
        pair.wholeInstructionSaving = BigInt(pair.normal.instructions) - BigInt(pair.hinted.instructions);
        pair.bodyInstructionSaving = BigInt(pair.normal.reply.body_instructions) - BigInt(pair.hinted.reply.body_instructions);
        row.pairs.push(pair);
      }
      const badHintBytes = encodeWireArgs(artifact.iface, 'live_verify_ecdsa', args({some: scalarBytes(badInverse)}));
      const bad = await measured(`v${index}-wrong-hint`, 'live_verify_ecdsa', badHintBytes);
      assert.equal(bad.value.reply.ok, false); assert.equal(bad.value.reply.verified, false);
      assert.equal(bad.value.reply.error, 'invalid inverse hint'); row.wrongHint = bad.value;
      const changed = Uint8Array.from(vector.digest); changed[0] ^= 1;
      const changedBytes = encodeWireArgs(artifact.iface, 'live_verify_ecdsa', [keyId, changed, vector.signature, {some: hint}]);
      const falseEquation = await measured(`v${index}-changed-digest`, 'live_verify_ecdsa', changedBytes);
      assert.equal(falseEquation.value.reply.ok, true, falseEquation.value.reply.error);
      assert.equal(falseEquation.value.reply.verified, false); row.changedDigest = falseEquation.value;
      if (index < Number(opt.profiles)) {
        for (const [mode, bytes] of [['normal', normalBytes], ['hinted', hintedBytes]]) {
          const reference = await measured(`v${index}-${mode}-reference`, 'live_verify_ecdsa', bytes);
          const capture = await measured(`v${index}-${mode}-profile`, 'live_verify_ecdsa', bytes, true);
          assert.equal(capture.value.reply.ok, true); assert.equal(capture.value.reply.verified, true);
          diagnostics.push({vectorId: vector.id, mode, reference: reference.value, captured: capture.value,
            profile: profile(capture.raw), source: await symbolize(artifact, capture.raw.tracePath,
              join(output, `source-${index}-${mode}.json`), opt.symbolize),
            observerInstructionDelta: BigInt(capture.value.instructions) - BigInt(reference.value.instructions)});
        }
      }
      rows.push(row); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
      console.log(`${index + 1}/${selected.length} ${vector.id}: ordinary ${row.pairs[0].normal.instructions}, hinted ${row.pairs[0].hinted.instructions}, payload ${normalBytes.length}/${hintedBytes.length}B`);
    }
    await actor.clear(); const finalFootprint = await actor.footprint(); assert.equal(finalFootprint.active_live_keys, 0);
    await save(join(output, 'results.json'), {status: 'PASS', vectors: rows.length, samples: Number(opt.samples),
      rows, diagnostics, finalFootprint,
      scope: 'Actual whole-message IC instructions include the32 additional hint bytes and bounded Wire decoding. Preparation and client inverse are separate. Body Counter0 remains diagnostic; no baseline/page subtraction.'});
    console.log(`PASS: ${rows.length} independent live-ingress vectors; ${output}`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, diagnostics}); throw error;
  } finally {
    if (session) {
      await session.shutdown();
      const directory = join(output, 'session'), stopped = JSON.parse(await readFile(join(directory, 'shutdown.json')));
      const binary = join(directory, 'pocket-ic');
      if (stopped.exitCode === 0 && sha(await readFile(binary)) === session.receipt.binarySha256) {
        await unlink(binary); await save(join(directory, 'closed-binary-removal.json'), {
          reason: 'Owned server stopped; redundant executable removed to preserve disk for further captures', sha256: session.receipt.binarySha256});
      }
    }
  }
}
if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
}
