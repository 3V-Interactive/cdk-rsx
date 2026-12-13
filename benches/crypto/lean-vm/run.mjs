#!/usr/bin/env node
// Run one complete proof per update. Each request carries the caller's expected
// list and the aggregate only. The host checks the list against the raw corpus.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {localTools} from '../gc-artifacts.mjs';
import {execution, profile as checkedProfile} from '../profile.mjs';
import {createSession, inspectCanister, json, Principal, traceCall} from '../../minima-graph/measurement.mjs';

const {values: opts} = parseArgs({options: {
  artifact: {type: 'string'}, fixtures: {type: 'string'}, corpus: {type: 'string'},
  out: {type: 'string'}, 'pocket-ic': {type: 'string'}, batches: {type: 'string', default: '1,8,16,32,64,85,100'},
  scheme: {type: 'string', default: 'sphincs'}, 'profile-prepare': {type: 'boolean'},
  diagnostics: {type: 'boolean'}, profile: {type: 'boolean'}, 'cold-prover': {type: 'string'},
}});
for (const name of ['artifact', 'fixtures', 'corpus', 'out', 'pocket-ic']) assert.ok(opts[name], 'Missing --' + name);
const batches = opts.batches.split(',').map(Number);
const pages = ranges => ranges.reduce((sum, [from, to]) => sum + BigInt(to) - BigInt(from), 0n);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const corpus = await readFile(opts.corpus);
assert.ok(['xmss', 'sphincs'].includes(opts.scheme));
const xmss = opts.scheme === 'xmss';
const recordBytes = xmss ? 1966 : 5718;
assert.ok(corpus.length % recordBytes === 0 && corpus.length <= recordBytes * 500);
assert.equal(new Set(batches).size, batches.length);
function expected(n, asXmss = xmss) {
  assert.ok(Number.isInteger(n) && n > 0 && n * recordBytes <= corpus.length);
  const claims = Array.from({length: n}, (_, i) => corpus.subarray(i * recordBytes, i * recordBytes + 72)).sort(Buffer.compare);
  for (let i = 1; i < n; i++) assert.ok(Buffer.compare(claims[i-1], claims[i]) < 0);
  const count = Buffer.alloc(8);
  count.writeBigUInt64LE(BigInt(n));
  const nonempty = [count, ...claims], empty = Buffer.alloc(8);
  return Buffer.concat(asXmss ? [...nonempty, empty, Buffer.alloc(1)] : [empty, ...nonempty, Buffer.alloc(1)]);
}
const guest = await readFile(join(opts.fixtures, 'guest.deflate'));
const inputs = await Promise.all(batches.map(async n => {
  const dir = join(opts.fixtures, String(n)), claims = expected(n);
  assert.deepEqual(await readFile(join(dir, 'expected.bin')), claims);
  return {n, claims, proof: await readFile(join(dir, 'proof.bin'))};
}));

const out = resolve(opts.out);
await mkdir(out);
const {loadArtifact, artifactPath, encodeWireArgs, decodeWireResponse} = await localTools(out, opts.artifact);
const artifact = await loadArtifact(artifactPath, 'lean-vm-bench', iface => {
  for (const name of ['prepare', 'verify', 'noop']) assert.equal(iface.methods.find(m => m.name === name)?.mode, 'update');
});
const manifest = JSON.parse(await readFile(artifact.receipt.manifestPath));
assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
await writeFile(join(out, 'inputs.json'), JSON.stringify({
  options: opts, host: {node: process.versions.node, bun: process.versions.bun}, artifact: artifact.receipt, target: manifest.canonicalBuild.target,
  wasmBytes: artifact.wasm.length, guest: sha(guest), corpus: sha(corpus),
  inputs: inputs.map(({n, claims, proof}) => ({
    n, rawBytes: recordBytes * n, rawSha256: sha(corpus.subarray(0, recordBytes * n)),
    claims: sha(claims), claimBytes: claims.length, proof: sha(proof), proofBytes: proof.length,
  })),
}, null, 2), {flag: 'wx'});

const session = await createSession({outputDir: out, binaryPath: resolve(opts['pocket-ic'])});
try {
  const {pic} = session, sender = Principal.anonymous();
  const canisterId = await pic.createCanister({cycles: 10_000_000_000_000_000n});
  await pic.installCode({canisterId, wasm: artifact.wasm, arg: artifact.init});
  const installed = await inspectCanister(session, canisterId, {label: 'installed'});
  assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), artifact.receipt.wasmSha256);
  async function capture(label, method, args, status, profile = false) {
    const arg = encodeWireArgs(artifact.iface, method, args);
    const invoke = () => pic.updateCall({canisterId, sender, method, arg});
    const result = await traceCall(session, {canisterId, label, invoke, profile, expectedCalls: 1});
    const e = execution(result, method);
    const report = decodeWireResponse(artifact.iface, method, result.value);
    const complete = e.attempt.memory_details_available && !e.detail_truncated;
    const detail = profile ? checkedProfile(result) : null;
    const row = {
      label, method, report, instructions: e.instructions, pageInstructions: e.page_access_instructions,
      accounting: e.executionAccounting, complete, accessedHeap: complete ? pages(e.accessed_pages) : null,
      dirtyHeap: complete && e.dirty_pages_tracked ? pages(e.dirty_pages) : null,
      dirtyStable: complete && e.stable_pages_tracked ? pages(e.stable_dirty_pages) : null,
      requestBytes: arg.length, replyBytes: result.value.length, requestSha256: sha(arg),
      cycleDebit: result.metadata.cycleDebit, hostMillis: result.hostMillis, trace: result.tracePath,
      pageBytes: result.trace.wasm_page_size,
      profile: detail && {ledger: detail.ledger, truncated: detail.truncated,
        pageDetailsTruncated: detail.pageDetailsTruncated, stackDetailsTruncated: detail.stackDetailsTruncated,
        moduleOriginMapTruncated: detail.moduleOriginMapTruncated},
    };
    await appendFile(join(out, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
    console.log(label, report?.status, e.instructions, String(row.dirtyHeap), row.requestBytes);
    assert.equal(report?.status, status, label);
  }
  await capture('noop', 'noop', [], undefined);
  if (opts.diagnostics) {
    const wrongGuest = Buffer.from(guest);
    wrongGuest[0] ^= 1;
    await capture('wrong-guest', 'prepare', [wrongGuest], 'guest');
    await capture('unprepared', 'verify', [inputs[0].claims, inputs[0].proof], 'not prepared');
  }
  await capture('prepare', 'prepare', [guest], 'ok', opts['profile-prepare']);
  for (const {n, claims, proof} of inputs) {
    await capture('valid-' + n, 'verify', [claims, proof], 'ok');
  }
  if (opts['cold-prover']) {
    // Measure a real, independent process through successful IC verification.
    // The guest is already installed. No previously produced proof is submitted.
    assert.equal(inputs.length, 1, 'select one cohort for cold proving');
    const [{n, claims, proof}] = inputs;
    const prover = resolve(opts['cold-prover']);
    const proverSha256 = sha(await readFile(prover));
    const prefix = join(out, 'signed.bin');
    await writeFile(prefix, corpus.subarray(0, recordBytes * n), {flag: 'wx'});
    const fresh = join(out, 'fresh');
    const start = performance.now();
    const log = execFileSync(prover, ['--scheme', opts.scheme, prefix, fresh, '2', String(n)], {encoding: 'utf8'});
    const nativeMillis = performance.now() - start;
    const dir = join(fresh, String(n));
    const computed = await readFile(join(dir, 'proof.bin'));
    assert.deepEqual(await readFile(join(dir, 'expected.bin')), claims);
    assert.deepEqual(computed, proof, 'stable proof bytes differ from the qualified prefix');
    await capture('cold-' + n, 'verify', [claims, computed], 'ok');
    const totalMillis = performance.now() - start;
    await writeFile(join(out, 'cold.json'), JSON.stringify({proverSha256, workers: 2, n, log,
      rawBytes: recordBytes * n, nativeMillis, totalMillis}, null, 2), {flag: 'wx'});
  }
  if (opts.profile) {
    const {n, claims, proof} = inputs.at(-1);
    await capture('profile-' + n, 'verify', [claims, proof], 'ok', true);
  }
  if (opts.diagnostics) {
    const claims = expected(1), proof = await readFile(join(opts.fixtures, '1/proof.bin'));
    const flip = (bytes, i) => {const copy = Buffer.from(bytes); copy[i] ^= 1; return copy;};
    const start = xmss ? 8 : 16;
    await capture('wrong-key', 'verify', [flip(claims, start), proof], 'execution');
    const duplicate = expected(2);
    duplicate.copy(duplicate, start + 72, start, start + 72);
    await capture('duplicate', 'verify', [duplicate, proof], 'claims');
    await capture('other-scheme', 'verify', [expected(1, !xmss), proof], 'execution');
    await capture('wrong-message', 'verify', [flip(claims, start + 36), proof], 'execution');
    await capture('damaged-proof', 'verify', [claims, flip(proof, proof.length - 1)], 'execution');
    await capture('subset', 'verify', [expected(2), proof], 'execution');
    await capture('bad-limb', 'verify', [claims, flip(proof, 392)], 'shape');
    await capture('extra-word', 'verify', [claims, Buffer.concat([proof, Buffer.alloc(8)])], 'execution');
    await capture('wrong-evaluation', 'verify', [claims, await readFile(join(opts.fixtures, 'false-value.bin'))], 'deferred');
    await capture('recovery', 'verify', [claims, proof], 'ok');
    const recursive = await readFile(join(opts.fixtures, 'recursive.bin'));
    await capture('recursive', 'verify', [expected(2), recursive], 'ok');
  }
  await inspectCanister(session, canisterId, {label: 'final'});
} finally {
  await session.shutdown();
}
