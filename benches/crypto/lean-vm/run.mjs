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
import {committedDelta, execution, profile as checkedProfile} from '../profile.mjs';
import {traceDeltaCall} from '../delta-capture.mjs';
import {createSession, inspectCanister, json, Principal} from '../../minima-graph/measurement.mjs';

const {values: opts} = parseArgs({options: {
  artifact: {type: 'string'}, fixtures: {type: 'string'}, corpus: {type: 'string'},
  out: {type: 'string'}, 'pocket-ic': {type: 'string'}, batches: {type: 'string', default: '1,8,16,32,64,85,100'},
  scheme: {type: 'string', default: 'sphincs'}, 'profile-prepare': {type: 'boolean'},
  diagnostics: {type: 'boolean'}, profile: {type: 'boolean'}, 'cold-prover': {type: 'string'},
  mode: {type: 'string', default: 'baseline'}, history: {type: 'boolean', default: false},
  'permuted-500': {type: 'boolean'}, writes: {type: 'boolean'}, readback: {type: 'boolean'},
  scoped: {type: 'boolean', default: false},
  variant: {type: 'string', multiple: true, default: []}, rounds: {type: 'string', default: '1'},
  delta: {type: 'boolean', default: false}, ordinary: {type: 'boolean', default: false},
}});
for (const name of ['artifact', 'fixtures', 'corpus', 'out', 'pocket-ic']) assert.ok(opts[name], 'Missing --' + name);
const batches = opts.batches.split(',').map(Number);
const mode = ['baseline', 'allocate', 'reuse', 'clean'].indexOf(opts.mode);
assert.ok(mode >= 0, 'Unknown opening mode');
const rounds = Number(opts.rounds);
assert.ok(Number.isSafeInteger(rounds) && rounds >= 1);
if (rounds > 1) assert.ok(opts.variant.length, 'Changing inputs require --variant');
if (opts['permuted-500']) assert.ok(opts.scheme === 'xmss' && batches.includes(500) && opts.variant.length === 4);
if (opts.writes) assert.ok(opts.profile && opts.delta);
if (opts.ordinary) assert.ok(!opts.profile && !opts['profile-prepare'], 'Cannot profile an ordinary call');
const pages = ranges => ranges.reduce((sum, [from, to]) => sum + BigInt(to) - BigInt(from), 0n);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const corpus = await readFile(opts.corpus);
assert.ok(['xmss', 'sphincs'].includes(opts.scheme));
const xmss = opts.scheme === 'xmss';
const recordBytes = xmss ? 1966 : 5718;
assert.equal(new Set(batches).size, batches.length);
function expected(n, asXmss = xmss, raw = corpus) {
  assert.ok(raw.length % recordBytes === 0 && raw.length <= recordBytes * 500);
  assert.ok(Number.isInteger(n) && n > 0 && n * recordBytes <= raw.length);
  const claims = Array.from({length: n}, (_, i) => raw.subarray(i * recordBytes, i * recordBytes + 72)).sort(Buffer.compare);
  for (let i = 1; i < n; i++) assert.ok(Buffer.compare(claims[i-1], claims[i]) < 0);
  const count = Buffer.alloc(8);
  count.writeBigUInt64LE(BigInt(n));
  const nonempty = [count, ...claims], empty = Buffer.alloc(8);
  return Buffer.concat(asXmss ? [...nonempty, empty, Buffer.alloc(1)] : [empty, ...nonempty, Buffer.alloc(1)]);
}
const guest = await readFile(join(opts.fixtures, 'guest.deflate'));
const variants = [{dir: opts.fixtures, raw: corpus}];
for (const dir of opts.variant) {
  assert.deepEqual(await readFile(join(dir, 'guest.deflate')), guest);
  variants.push({dir, raw: await readFile(join(dir, 'corpus.bin'))});
}
const inputs = [];
for (const n of batches) {
  const seenClaims = new Set(), seenProofs = new Set();
  for (const [variant, {dir, raw}] of variants.entries()) {
    const path = join(dir, String(n)), claims = expected(n, xmss, raw);
    assert.deepEqual(await readFile(join(path, 'expected.bin')), claims);
    const proof = await readFile(join(path, 'proof.bin'));
    if (n === 500 && opts['permuted-500']) {
      // Rotating a complete corpus changes the raw order only. Check both
      // the exact rotation and the invariant canonical statement.
      const offset = variant * 100 * recordBytes;
      assert.deepEqual(raw, Buffer.concat([corpus.subarray(offset), corpus.subarray(0, offset)]));
      if (variant) assert.ok(seenClaims.has(sha(claims)) && seenProofs.has(sha(proof)));
    } else {
      assert.ok(!seenClaims.has(sha(claims)) && !seenProofs.has(sha(proof)), 'Repeated claims or proof');
    }
    seenClaims.add(sha(claims));
    seenProofs.add(sha(proof));
    inputs.push({n, variant, claims, proof, rawSha256: sha(raw.subarray(0, recordBytes * n))});
  }
}

const out = resolve(opts.out);
await mkdir(out);
const {loadArtifact, artifactPath, encodeWireArgs, decodeWireResponse} = await localTools(out, opts.artifact);
const artifact = await loadArtifact(artifactPath, 'lean-vm-bench', iface => {
  for (const name of ['prepare', 'configure', 'verify', 'noop']) assert.equal(iface.methods.find(m => m.name === name)?.mode, 'update');
  assert.equal(iface.methods.find(m => m.name === 'history')?.mode, 'query');
});
const manifest = JSON.parse(await readFile(artifact.receipt.manifestPath));
assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
await writeFile(join(out, 'inputs.json'), JSON.stringify({
  options: opts, host: {node: process.versions.node, bun: process.versions.bun}, artifact: artifact.receipt, target: manifest.canonicalBuild.target,
  wasmBytes: artifact.wasm.length, guest: sha(guest), corpus: sha(corpus),
  corpora: variants.map(({raw}) => sha(raw)),
  inputs: inputs.map(({n, variant, claims, proof, rawSha256}) => ({
    n, variant, rawBytes: recordBytes * n, rawSha256,
    claims: sha(claims), claimBytes: claims.length, proof: sha(proof), proofBytes: proof.length,
  })),
}, null, 2), {flag: 'wx'});

const session = await createSession({outputDir: out, binaryPath: resolve(opts['pocket-ic']), deltaProfiler: opts.delta});
try {
  const {pic} = session, sender = Principal.anonymous();
  if (opts.writes) {
    const start = session.http.post.bind(session.http);
    session.http.post = (path, body) => start(path,
      path === '/update/start_instruction_profiling' ? {...body, write_mask: true} : body);
  }
  const canisterId = await pic.createCanister({cycles: 10_000_000_000_000_000n});
  await pic.installCode({canisterId, wasm: artifact.wasm, arg: artifact.init});
  const installed = await inspectCanister(session, canisterId, {label: 'installed'});
  assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), artifact.receipt.wasmSha256);
  const page = Buffer.alloc(opts.history ? 4096 : 0);
  let writes = 0;
  async function checkHistory(expected = page) {
    const arg = encodeWireArgs(artifact.iface, 'history', []);
    const result = await pic.queryCall({canisterId, sender, method: 'history', arg});
    assert.deepEqual(Buffer.from(decodeWireResponse(artifact.iface, 'history', result)), expected);
  }
  async function capture(label, codec, args, status, profile = false, sample = {}) {
    // Both endpoints use the generated verify codec, including diagnostics.
    const method = opts.scoped && codec === 'verify' ? 'scoped_verify' : codec;
    const arg = encodeWireArgs(artifact.iface, codec, args);
    const invoke = () => pic.updateCall({canisterId, sender, method, arg});
    const start = performance.now();
    const result = opts.ordinary ? {value: await invoke(), hostMillis: performance.now() - start}
      : await traceDeltaCall(session, {canisterId, label, invoke, profile, expectedCalls: 1});
    const e = opts.ordinary ? null : execution(result, method);
    if (e) {
      assert.equal(e.module_hash_kind, 'installed_uncompressed_sha256');
      assert.equal(e.module_hash, artifact.receipt.wasmSha256);
    }
    const report = decodeWireResponse(artifact.iface, codec, result.value);
    const complete = !!e && e.attempt.memory_details_available && !e.detail_truncated;
    const detail = profile ? checkedProfile(result) : null;
    if (profile && opts.writes) assert.ok(e.write_profile?.ranges.length, 'Missing write mask');
    const row = {
      label, method, ...sample, report, instructions: e?.instructions ?? null, pageInstructions: e?.page_access_instructions ?? null,
      delta: e && committedDelta(result, e), systemProfile: result.systemProfilePath ?? null,
      accounting: e?.executionAccounting ?? null, complete, accessedHeap: complete ? pages(e.accessed_pages) : null,
      dirtyHeap: complete && e.dirty_pages_tracked ? pages(e.dirty_pages) : null,
      dirtyStable: complete && e.stable_pages_tracked ? pages(e.stable_dirty_pages) : null,
      requestBytes: arg.length, replyBytes: result.value.length, requestSha256: sha(arg),
      cycleDebit: result.metadata?.cycleDebit ?? null, hostMillis: result.hostMillis, trace: result.tracePath ?? null,
      pageBytes: result.trace?.wasm_page_size ?? null,
      profile: detail && {ledger: detail.ledger, truncated: detail.truncated,
        pageDetailsTruncated: detail.pageDetailsTruncated, stackDetailsTruncated: detail.stackDetailsTruncated,
        moduleOriginMapTruncated: detail.moduleOriginMapTruncated},
    };
    await appendFile(join(out, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
    console.log(label, report?.status, row.instructions, row.delta?.bytes, row.requestBytes);
    assert.equal(report?.status, status, label);
    if (codec === 'verify') {
      const input = opts.scoped ? arg.length : 0;
      const opening = mode === 0 || ['not prepared', 'claims', 'shape'].includes(status) ? 0 : 524288;
      assert.equal(report.borrowed_bytes, input + opening, label);
      assert.equal(report.cleared_bytes, input + (opts.mode === 'clean' ? opening : 0), label);
      if (opts.history && status !== 'not prepared') {
        page.fill(++writes & 255);
        page.writeBigUInt64LE(BigInt(writes));
        args[0].copy(page, 8, 0, 32);
      }
      if (opts.readback) await checkHistory(status === 'not prepared' ? Buffer.alloc(0) : page);
    }
  }
  await capture('noop', 'noop', [], undefined);
  if (opts.diagnostics) {
    const wrongGuest = Buffer.from(guest);
    wrongGuest[0] ^= 1;
    await capture('wrong-guest', 'prepare', [wrongGuest], 'guest');
    await capture('unprepared', 'verify', [inputs[0].claims, inputs[0].proof], 'not prepared');
  }
  await capture('prepare', 'prepare', [guest], 'ok', opts['profile-prepare']);
  await capture('configure', 'configure', [mode, opts.history], 'ok');
  for (const n of batches) {
    const cohort = inputs.filter(input => input.n === n);
    for (let sample = 0; sample < rounds * cohort.length; sample++) {
      const {claims, proof, variant} = cohort[sample % cohort.length];
      const label = 'valid-' + n + (cohort.length === 1 ? '' : '-' + sample);
      await capture(label, 'verify', [claims, proof], 'ok', false, {n, sample, variant});
    }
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
    // Continue the rotation so this profile sees a changing request.
    const {n, claims, proof} = inputs.at(-variants.length);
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
    await capture('shape-recovery', 'verify', [claims, proof], 'ok');
    await capture('extra-word', 'verify', [claims, Buffer.concat([proof, Buffer.alloc(8)])], 'execution');
    await capture('wrong-evaluation', 'verify', [claims, await readFile(join(opts.fixtures, 'false-value.bin'))], 'deferred');
    await capture('recovery', 'verify', [claims, proof], 'ok');
    const recursive = await readFile(join(opts.fixtures, 'recursive.bin'));
    await capture('recursive', 'verify', [expected(2), recursive], 'ok');
  }
  await checkHistory();
  await writeFile(join(out, 'history.json'), JSON.stringify({writes, bytes: page.length, sha256: sha(page)}), {flag: 'wx'});
  await inspectCanister(session, canisterId, {label: 'final'});
} finally {
  await session.shutdown();
}
