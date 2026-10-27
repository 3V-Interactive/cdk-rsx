#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {secp256k1} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {createSession, traceCall, inspectCanister, Principal} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {execution} from './profile.mjs';
import {queryExecution} from './radix-query-profile.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {makeRadixCorpus, prepareCorpus, POPULATIONS, parameters, workspaceShape, recordIdentity} from './radix-vectors.mjs';
import {PACKED_RECORD_BYTES, PACKED_RECORD_ENCODING, packRadixRecords, unpackRadixRecords} from './radix-packed.mjs';
import {summarizeCalls, requireSameUpdatePacket} from './radix.mjs';

export const CHECKPOINT_TRANSPORTS = Object.freeze({
  records: Object.freeze({query: 'fresh_schnorr_radix_fast_query', update: 'fresh_schnorr_radix_fast_verify'}),
  packed: Object.freeze({query: 'fresh_schnorr_radix_packed_query', update: 'fresh_schnorr_radix_packed_verify'}),
});
const Point = secp256k1.Point;
const HERE = dirname(fileURLToPath(import.meta.url));
const json = (_, value) => typeof value === 'bigint' ? value.toString() :
  value instanceof Uint8Array ? {base64: Buffer.from(value).toString('base64')} : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

export function checkpointLayout(digitBits) {
  const {columns, proofBytes} = parameters(digitBits, 128, 7), checkpointCount = columns - 2;
  const checkpointSuffixBytes = 64 * checkpointCount + Math.ceil(checkpointCount / 8);
  return {columns, checkpointCount, baseProofBytes: proofBytes, checkpointSuffixBytes,
    checkpointProofBytes: proofBytes + checkpointSuffixBytes};
}

export function checkpointParameters(digitBits = 16, challengeBits = 128, queryWindow = 6, updateWindow = 7) {
  return {queryParams: parameters(digitBits, challengeBits, queryWindow),
    updateParams: parameters(digitBits, challengeBits, updateWindow), proofLayout: checkpointLayout(digitBits)};
}

export function decodePointSlots(bytes, count) {
  assert.ok(Number.isInteger(count) && count >= 1 && count <= 32);
  assert.equal(bytes.length, 64 * count + Math.ceil(count / 8));
  if (count % 8) assert.equal(bytes.at(-1) >> (count % 8), 0, 'Unused identity bits must be zero');
  return Array.from({length: count}, (_, i) => {
    const xy = bytes.slice(64 * i, 64 * (i + 1));
    if (bytes[64 * count + (i >> 3)] >> (i & 7) & 1) {
      assert.ok(xy.every(byte => byte === 0), 'Identity slots must be zero-filled'); return Point.ZERO;
    }
    return Point.fromBytes(Uint8Array.from([4, ...xy]));
  });
}

export function encodePointSlots(points) {
  assert.ok(points.length >= 1 && points.length <= 32);
  const out = Buffer.alloc(64 * points.length + Math.ceil(points.length / 8));
  for (let i = 0; i < points.length; i++) {
    if (points[i].is0()) out[64 * points.length + (i >> 3)] |= 1 << (i & 7);
    else {
      const {x, y} = points[i].toAffine();
      Buffer.from(x.toString(16).padStart(64, '0') + y.toString(16).padStart(64, '0'), 'hex').copy(out, 64 * i);
    }
  }
  return out;
}

/** Independent Noble Horner recurrence, encoded in ascending H1..H(m-2) order. */
export function checkpointProof(base, digitBits = 16) {
  const layout = checkpointLayout(digitBits);
  assert.equal(base.length, layout.baseProofBytes);
  const columns = decodePointSlots(base, layout.columns), saved = Array(layout.checkpointCount);
  let point = columns.at(-1);
  for (let j = layout.columns - 2; j >= 1; j--) {
    for (let bit = 0; bit < digitBits; bit++) point = point.double();
    point = point.add(columns[j]); saved[j - 1] = point;
  }
  return Uint8Array.from(Buffer.concat([Buffer.from(base), encodePointSlots(saved)]));
}

export function checkpointRejections(accepted, proof, incoming, digitBits = 16) {
  const {baseProofBytes, checkpointProofBytes, checkpointCount, columns} = checkpointLayout(digitBits);
  assert.equal(proof.length, checkpointProofBytes);
  const checkpoints = decodePointSlots(proof.slice(baseProofBytes), checkpointCount), index = Math.floor(checkpointCount / 2);
  checkpoints[index] = checkpoints[index].equals(Point.BASE) ? Point.BASE.double() : Point.BASE;
  const wrong = Uint8Array.from(Buffer.concat([Buffer.from(proof.slice(0, baseProofBytes)), encodePointSlots(checkpoints)]));
  const flag = Uint8Array.from(proof); flag[baseProofBytes + checkpointCount * 64] ^= 1;
  const unused = Uint8Array.from(proof);
  // When the suffix has no unused bit, the base bitmap does: its count differs by two.
  if (checkpointCount % 8) unused[unused.length - 1] |= 1 << (checkpointCount % 8);
  else unused[baseProofBytes - 1] |= 1 << (columns % 8);
  const order = structuredClone(accepted); [order[0], order[1]] = [order[1], order[0]];
  const message = structuredClone(accepted); message[37].message[0] ^= 1;
  const invalid = structuredClone(accepted); invalid[99] = structuredClone(incoming[100]);
  return [{id: 'valid-wrong-checkpoint', records: accepted, proof: wrong},
    {id: 'checkpoint-identity-flag', records: accepted, proof: flag},
    {id: 'unused-identity-bit', records: accepted, proof: unused},
    {id: 'changed-order', records: order, proof}, {id: 'changed-message', records: message, proof},
    {id: 'invalid-wellformed-record', records: invalid, proof},
    {id: 'truncated-checkpoint', records: accepted, proof: proof.slice(0, -1)}];
}

export function checkpointUpdateArgs(records, proof, params = parameters(16, 128, 7)) {
  assert.deepEqual(params, parameters(params.digitBits, params.challengeBits, params.windowBits));
  return [records, proof, params.digitBits, params.challengeBits, params.windowBits];
}

export function checkpointQueryView(reply, transport) {
  assert.ok(Object.hasOwn(CHECKPOINT_TRANSPORTS, transport));
  return transport === 'packed' ? {...reply, accepted: unpackRadixRecords(reply.accepted, 100)} : reply;
}

function validate(reply, params, {query = false, mode = 0, bytes, accepted} = {}) {
  assert.equal(reply.ok, true, reply.error);
  for (const [field, value] of Object.entries({digit_bits: params.digitBits, challenge_bits: params.challengeBits, window_bits: params.windowBits,
    columns: params.columns, coefficient_bits: params.coefficientBits, logical_operations: query ? 105 : 100, prior_call_preparation: false,
    individual_checks: query ? 105 : 0, proof_bytes: bytes})) assert.equal(reply[field], value);
  for (const [key, value] of Object.entries(workspaceShape(params, query ? 1 : 0))) assert.equal(reply[`workspace_${key}`], value);
  assert.ok(BigInt(reply.workspace_bytes) > 0n);
  if (query) {
    assert.equal(reply.prover_mode, mode); assert.equal(reply.filter_only, false); assert.equal(reply.proof_generated, true);
    assert.equal(reply.aggregate_attempts, 0); assert.equal(reply.proof.length, bytes);
    assert.deepEqual(reply.accepted.map(recordIdentity), accepted.map(recordIdentity));
    assert.deepEqual(reply.rejected_indices, [100, 101, 102, 103, 104]);
    assert.deepEqual(Array.from(reply.item_errors), Array(105).fill(0));
    assert.ok(BigInt(reply.filter_workspace_bytes) > 0n);
    assert.ok(BigInt(reply.body_instructions) >= BigInt(reply.filter_instructions) + BigInt(reply.proof_instructions));
  } else {assert.equal(reply.verified, true); assert.equal(reply.certificate_attempts, 1);}
}

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {artifact: {type: 'string'}, out: {type: 'string'},
    'pocket-ic': {type: 'string'}, population: {type: 'string', default: 'distinct'}, corpus: {type: 'string'},
    transport: {type: 'string', default: 'records'},
    samples: {type: 'string', default: '3'}, 'digit-bits': {type: 'string', default: '16'},
    'challenge-bits': {type: 'string', default: '128'}, 'query-window': {type: 'string', default: '6'},
    'update-window': {type: 'string', default: '7'}, help: {type: 'boolean'}}});
  if (opt.help) {console.log('node crypto/bench/radix-checkpoints.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY --population distinct|ten-shared|ten-groups [--corpus FILE] [--transport records|packed] [--samples 3] [--digit-bits 16] [--challenge-bits 128] [--query-window 6] [--update-window 7]\nDigit width8..32, challenge width128/160, query/update windows2..8. Defaults records/b16/t128/QW6/UW7: base1026B, checkpoints1924B.'); return;}
  assert.ok(opt.artifact && opt.out && opt['pocket-ic'] && POPULATIONS.includes(opt.population));
  assert.ok(Object.hasOwn(CHECKPOINT_TRANSPORTS, opt.transport), 'Transport must be records|packed');
  const {query: queryMethod, update: updateMethod} = CHECKPOINT_TRANSPORTS[opt.transport];
  const recordEncoding = opt.transport === 'packed' ? {bytesPerRecord: PACKED_RECORD_BYTES, fields: PACKED_RECORD_ENCODING} : null;
  const carrier = (records, count) => opt.transport === 'packed' ? packRadixRecords(records, count) : records;
  const count = Number(opt.samples); assert.ok(Number.isInteger(count) && count >= 1 && count <= 16);
  const {queryParams: Q, updateParams: U, proofLayout} = checkpointParameters(Number(opt['digit-bits']),
    Number(opt['challenge-bits']), Number(opt['query-window']), Number(opt['update-window']));
  const {baseProofBytes, checkpointProofBytes} = proofLayout;
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], diagnostics = [], callHistory = []; let session;
  try {
    const source = opt.corpus ? JSON.parse(await readFile(resolve(opt.corpus))) : makeRadixCorpus(opt.population);
    const population = prepareCorpus(source, undefined, opt.population), oracle = createProofOracle(population.accepted);
    const base = oracle.expectedProof(Q.digitBits), expected = checkpointProof(base, Q.digitBits);
    await save(join(output, 'generated-corpus.json'), population.corpus);
    const hostSources = Object.fromEntries(await Promise.all(['radix-checkpoints.mjs', 'radix.mjs', 'radix-vectors.mjs',
      'schnorr-wire-vectors.mjs', 'radix-proof-oracle.mjs', 'radix-packed.mjs', 'radix-query-profile.mjs', 'profile.mjs', 'artifacts.mjs',
      '../../bench/minima-graph/measurement.mjs', '../../bench/minima/measurement.mjs', '../../cdk-rsx/ver1/tools/wire-client.mjs',
      '../../tests/pocketic/node_modules/@noble/curves/package.json', '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/weierstrass.js']
      .map(async name => {const bytes = await readFile(resolve(HERE, name)); return [name, {bytes: bytes.length, sha256: sha(bytes)}];})));
    assert.equal(JSON.parse(await readFile(resolve(HERE, '../../tests/pocketic/node_modules/@noble/curves/package.json'))).version, '1.9.7');
    await save(join(output, 'host-receipt.json'), {argv, node: process.version, openssl: process.versions.openssl,
      population: population.contract, transport: opt.transport, recordEncoding, queryParams: Q, updateParams: U, proofLayout,
      sources: hostSources, oracle: oracle.receipt(), expectedBaseSha256: sha(base),
      expectedCheckpointSha256: sha(expected), scope: 'All oracle work happens before IC timing; every query receives105 full records and every update100 full records. No canister preparation or proof/verdict cache.'});
    const artifact = await loadArtifact(opt.artifact); await save(join(output, 'artifact.json'), artifact.receipt);
    for (const method of [queryMethod, updateMethod]) assert.ok(artifact.iface.methods.some(m => m.name === method));
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n}), transport = gzipSync(artifact.wasm);
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
    await save(join(output, 'installation.json'), {canonicalWasmSha256: artifact.receipt.wasmSha256, transportSha256: sha(transport)});
    await mkdir(join(output, 'wire'));
    async function call(label, method, args, target = id) {
      const query = method === queryMethod, request = encodeWireArgs(artifact.iface, method, args);
      const sender = query ? Principal.selfAuthenticating(createHash('sha256').update(`checkpoint-query/${label}`).digest()) : Principal.anonymous();
      if (query) assert.equal(sender.toUint8Array().length, 29);
      await writeFile(join(output, 'wire', `${label}.request.wire`), request, {flag: 'wx'}); let response;
      const capture = await traceCall(session, {canisterId: target, label, expectedCalls: 1, invoke: async () => {
        response = await session.pic[query ? 'queryCall' : 'updateCall']({canisterId: target, method, sender, arg: request});
        return decodeWireResponse(artifact.iface, method, response);
      }});
      const turn = query ? queryExecution(capture, method, artifact.receipt.wasmSha256) : execution(capture, method);
      assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      await writeFile(join(output, 'wire', `${label}.response.wire`), response, {flag: 'wx'});
      callHistory.push({label, method, canisterId: target.toText(), mode: query ? 'query' : 'update'});
      return {label, method, canisterId: target.toText(), sender: sender.toText(), reply: capture.value, instructions: turn.instructions,
        heapPageInstructions: turn.page_access_instructions, hostMillis: capture.hostMillis, cycleDebit: capture.metadata.cycleDebit,
        executionAccounting: turn.executionAccounting, attempt: turn.attempt, disposition: turn.disposition, tracePath: capture.tracePath,
        requestBytes: request.length, requestSha256: sha(request), responseBytes: response.length, responseSha256: sha(response)};
    }
    const primer = await call('unmeasured-primer-noop', 'noop', []); assert.equal(primer.reply, null);
    await save(join(output, 'primer.json'), {...primer, measured: false, excludedFromSampleStatistics: true});
    for (let sample = 0; sample < count; sample++) for (const mode of sample % 2 ? [2, 1] : [1, 2]) {
      const kind = mode === 1 ? 'base' : 'checkpoints', bytes = mode === 1 ? baseProofBytes : checkpointProofBytes;
      const query = await call(`${kind}-s${sample}-query`, queryMethod,
        [carrier(population.incoming, 105), Q.digitBits, Q.challengeBits, Q.windowBits, false, mode]);
      validate(checkpointQueryView(query.reply, opt.transport), Q, {query: true, mode, bytes, accepted: population.accepted});
      oracle.assertProof(query.reply.proof.slice(0, baseProofBytes), Q.digitBits);
      assert.deepEqual(Buffer.from(query.reply.proof), Buffer.from(mode === 1 ? base : expected), 'Independent complete proof bytes');
      const update = await call(`${kind}-s${sample}-update`, updateMethod, checkpointUpdateArgs(query.reply.accepted, query.reply.proof, U));
      validate(update.reply, U, {bytes}); rows.push({kind, sample, query, update});
    }
    const directId = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    assert.notEqual(directId.toText(), id.toText());
    await session.pic.installCode({canisterId: directId, wasm: transport, arg: artifact.init});
    const directInstalled = await inspectCanister(session, directId, {label: 'offchain-installed'});
    assert.equal(Buffer.from(directInstalled.status.module_hash[0]).toString('hex'), sha(transport));
    const directPrimer = await call('offchain-unmeasured-primer-noop', 'noop', [], directId); assert.equal(directPrimer.reply, null);
    const directArgs = checkpointUpdateArgs(carrier(population.accepted, 100), expected, U);
    const reference = rows.filter(row => row.kind === 'checkpoints').at(-1).update;
    const packet = encodeWireArgs(artifact.iface, updateMethod, directArgs);
    const packetEquivalence = requireSameUpdatePacket(packet,
      await readFile(join(output, 'wire', `${reference.label}.request.wire`)), reference);
    const direct = await call('offchain-checkpoint-update', updateMethod, directArgs, directId);
    validate(direct.reply, U, {bytes: checkpointProofBytes});
    const history = callHistory.filter(row => row.canisterId === directId.toText());
    assert.deepEqual(history.map(row => row.method), ['noop', updateMethod]); assert.ok(history.every(row => row.mode === 'update'));
    const directFinished = await inspectCanister(session, directId, {label: 'offchain-finished'});
    const directUpdate = {...summarizeCalls([direct]), noPriorQuery: true, queryCalls: 0, queryExecutions: 0,
      proofSource: `Independent host population and expected Noble${checkpointProofBytes}-byte proof`, packetEquivalence,
      referenceUpdateInstructions: reference.instructions, wholeInstructionDelta: BigInt(direct.instructions) - BigInt(reference.instructions),
      wholeInstructionRatio: Number(BigInt(direct.instructions)) / Number(BigInt(reference.instructions))};
    await save(join(output, 'offchain-direct-update.json'), {status: 'PASS', population: population.contract,
      canonicalWasmSha256: artifact.receipt.wasmSha256, canisterId: directId.toText(), transport: opt.transport,
      recordEncoding, updateParams: U, proofLayout,
      noPriorQuery: true, queryCalls: 0, queryExecutions: 0, callHistory: history, proofSha256: sha(expected),
      primer: {...directPrimer, measured: false, excludedFromSampleStatistics: true}, packetEquivalence,
      update: direct, summary: directUpdate, installedInspection: directInstalled, finishedInspection: directFinished});
    for (const bad of checkpointRejections(population.accepted, expected, population.incoming, U.digitBits)) {
      const result = await call(`reject-${bad.id}`, updateMethod, checkpointUpdateArgs(carrier(bad.records, 100), bad.proof, U));
      assert.equal(result.reply.verified, false, bad.id); assert.equal(result.reply.logical_operations, 100);
      diagnostics.push({scenario: bad.id, ...result});
    }
    await inspectCanister(session, id, {label: 'finished'});
    await save(join(output, 'oracle.json'), {oracle: oracle.receipt(), checkedCompleteProofs: rows.length,
      transport: opt.transport, recordEncoding, proofLayout,
      expectedBaseSha256: sha(base), expectedCheckpointSha256: sha(expected),
      canonicalWasmSha256: artifact.receipt.wasmSha256, serverBinarySha256: session.receipt.binarySha256});
    const summary = Object.fromEntries(['base', 'checkpoints'].map(kind => [kind, {
      query: summarizeCalls(rows.filter(r => r.kind === kind).map(r => r.query)),
      update: summarizeCalls(rows.filter(r => r.kind === kind).map(r => r.update))}]));
    await save(join(output, 'results.json'), {status: 'PASS', population: population.contract, transport: opt.transport,
      recordEncoding, queryParams: Q, updateParams: U,
      baseProofBytes, checkpointProofBytes, proofLayout, summary, directUpdate, rows, diagnostics,
      scope: 'Raw complete calls include decoding/preparation/page fees/reply/cleanup; no body/page/phase subtraction. Host elapsed time is a PocketIC diagnostic. Both proofs are independently reconstructed before timing.'});
    await save(join(output, 'summary.json'), {status: 'PASS', population: population.contract, transport: opt.transport,
      recordEncoding, queryParams: Q, updateParams: U,
      baseProofBytes, checkpointProofBytes, proofLayout, summary, directUpdate,
      rejectionChecks: diagnostics.map(row => ({scenario: row.scenario, ok: row.reply.ok, verified: row.reply.verified, error: row.reply.error}))});
    console.log(`PASS ${population.id}: base update${summary.base.update.whole.median}, checkpoints update${summary.checkpoints.update.whole.median}; ${output}`);
  } catch (error) {await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, diagnostics}); throw error;}
  finally {if (session) {
    await session.shutdown(); const stopped = JSON.parse(await readFile(join(output, 'session/shutdown.json'))), binary = join(output, 'session/pocket-ic');
    if (stopped.exitCode === 0 && sha(await readFile(binary)) === session.receipt.binarySha256) {
      await unlink(binary); await save(join(output, 'session/closed-binary-removal.json'), {sha256: session.receipt.binarySha256, reason: 'Owned server stopped'});
    }
  }}
}
if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
