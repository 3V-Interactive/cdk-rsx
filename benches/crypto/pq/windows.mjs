#!/usr/bin/env node
// Compare ordered, rotating signed inputs across typed, clean and proof calls.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {cost, matchInput} from './compare.mjs';
import {digest, schemes, validateCorpus, width} from './corpus.mjs';
import {paired, summarize} from './scratch-summary.mjs';

const load = async (dir, path) => JSON.parse(await readFile(join(dir, path), 'utf8'));
const rows = async dir => (await readFile(join(dir, 'rows.jsonl'), 'utf8')).trimEnd().split('\n').map(JSON.parse);

function checked(row, proof) {
  const values = cost(proof ? row : {...row, memoryComplete: row.accounting.allAttemptMemoryDetailsAvailable}, proof);
  assert.notEqual(values.committedBytes, null);
  assert.equal(values.instructions, Number(row.accounting.committedMessageInstructions));
  return values;
}

export function matchWindows(corpus, direct, proofs, inputs, name, history, target) {
  assert.ok(['lean-xmss', 'lean-sphincs'].includes(name));
  const scheme = schemes.get(name), stride = width(scheme);
  assert.equal(validateCorpus(scheme, corpus, 'distinct').claims, 500);
  const versions = new Map();
  const doubled = Buffer.concat([corpus, corpus]);
  for (const input of inputs) {
    const {n, variant} = input;
    assert.ok(Number.isInteger(variant) && variant >= 0 && variant < 5);
    const key = n + '/' + variant;
    assert.ok(!versions.has(key), 'duplicate proof input');
    const start = variant * 100 * stride;
    matchInput(doubled.subarray(start, start + n * stride), input, 'distinct', name);
    versions.set(key, input);
  }
  const arms = mode => direct.filter(r => r.trace === 'measure' && r.mode === mode);
  const ordinary = arms('ordinary'), clean = arms('clean');
  assert.equal(ordinary.length, proofs.length);
  assert.equal(clean.length, proofs.length);
  assert.ok(proofs.length > 0);
  const counts = new Map(), wireHashes = new Map();
  const pairs = proofs.map((proof, i) => {
    const {n, sample, variant} = proof;
    assert.equal(sample, counts.get(n) ?? 0, 'sample order');
    assert.equal(variant, sample % 5, 'rotation order');
    counts.set(n, sample + 1);
    const input = versions.get(n + '/' + variant);
    assert.ok(input, 'missing expected claims');
    assert.equal(proof.method, 'scoped_verify');
    assert.equal(proof.report.status, 'ok');
    assert.equal(proof.profile, null);
    assert.equal(proof.pageBytes, '65536');
    assert.match(proof.requestSha256, /^[0-9a-f]{64}$/);
    const identity = input.claims + '/' + input.proof;
    if (wireHashes.has(identity)) {
      assert.equal(proof.requestSha256, wireHashes.get(identity), 'changed proof request');
    } else {
      wireHashes.set(identity, proof.requestSha256);
    }
    assert.equal(proof.report.borrowed_bytes, proof.requestBytes + 524288);
    assert.equal(proof.report.cleared_bytes, proof.report.borrowed_bytes);
    const a = ordinary[i], b = clean[i];
    assert.equal(a.method, 'fresh_verify_pq');
    assert.equal(b.method, 'scoped_verify_pq');
    paired(b, a);
    for (const row of [a, b]) {
      assert.equal(row.name, name);
      assert.equal(row.backend, scheme.id === 3 ? 'x2' : 'paired');
      assert.equal('wasm' + row.bits + '-unknown-unknown', target);
      assert.equal(row.history, history);
      assert.equal(row.count, n);
      assert.equal(row.checked, n);
      assert.equal(row.population, 'distinct');
      assert.equal(row.pattern, 'valid');
      assert.equal(row.sample, sample);
      assert.equal(row.step, i);
      assert.equal(row.rawSha256, input.rawSha256);
      assert.deepEqual(row.verdicts, Array(n).fill(1));
    }
    return {n, sample, variant, records: input.rawSha256, claims: input.claims, proofBytes: input.proofBytes,
      directRequest: b.requestSha256, proofRequest: proof.requestSha256,
      phase: b.phase, ordinary: checked(a, false), clean: checked(b, false), proof: checked(proof, true)};
  });
  assert.equal(versions.size, 5 * counts.size);
  assert.equal(new Set(wireHashes.values()).size, wireHashes.size, 'reused request for different proofs');
  for (const [n, samples] of counts) {
    assert.equal(samples % 5, 0, 'incomplete rotation');
    const group = inputs.filter(v => v.n === n);
    assert.equal(new Set(group.map(v => v.claims)).size, n === 500 ? 1 : 5);
    assert.equal(new Set(group.map(v => v.proof)).size, n === 500 ? 1 : 5);
  }
  return pairs;
}

export async function compareWindows(directDir, proofDir, file) {
  const direct = await load(directDir, 'inputs.json');
  const {options, target, artifact, guest, inputs, corpus} = await load(proofDir, 'inputs.json');
  const name = options.scheme === 'xmss' ? 'lean-xmss' : 'lean-sphincs';
  assert.ok(['sphincs', 'xmss'].includes(options.scheme));
  assert.equal(options.scoped, true);
  assert.equal(options.delta, true);
  assert.equal(options.mode, 'clean');
  assert.equal(target, direct.artifact.canonicalBuild.target);
  const binary = async dir => (await load(dir, 'session/receipt.json')).binarySha256;
  assert.equal(await binary(directDir), await binary(proofDir));
  const raw = await readFile(file);
  assert.equal(corpus, digest(raw));
  assert.equal((await load(directDir, name + '.json')).distinct.sha256, corpus);
  await summarize(directDir);
  const captures = await rows(proofDir);
  // The runner writes this receipt only after an exact query of the retained page.
  const retained = await load(proofDir, 'history.json');
  const writes = captures.filter(r => r.method === 'scoped_verify' && r.report.status !== 'not prepared');
  assert.equal(retained.writes, options.history ? writes.length : 0);
  assert.equal(retained.bytes, options.history ? 4096 : 0);
  assert.match(retained.sha256, /^[0-9a-f]{64}$/);
  const setup = captures.find(r => r.label === 'prepare');
  assert.equal(setup.report.status, 'ok');
  const successes = captures.filter(r => r.label.startsWith('valid-'));
  const pairs = matchWindows(raw, await rows(directDir), successes, inputs, name, options.history, target);
  return {name, history: options.history, target, guest, directModule: direct.artifact.wasmSha256,
    proofModule: artifact.wasmSha256, setup: checked(setup, true), pairs};
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  console.log(JSON.stringify(await compareWindows(...process.argv.slice(2)), null, 2));
}
