#!/usr/bin/env node
// Join only completed, unprofiled, fresh updates over the same signed records.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {digest, schemes, validateCorpus, width} from './corpus.mjs';

const load = async (dir, path) => JSON.parse(await readFile(join(dir, path), 'utf8'));
const rows = async dir => (await readFile(join(dir, 'rows.jsonl'), 'utf8')).trimEnd().split('\n').map(JSON.parse);

export function matchInput(bytes, input, population, name = 'lean-sphincs') {
  assert.ok(['lean-sphincs', 'lean-xmss'].includes(name));
  const lean = schemes.get(name);
  const {n, rawSha256, rawBytes, claimBytes, claims} = input;
  assert.equal(bytes.length, n * width(lean));
  assert.equal(bytes.length, rawBytes);
  assert.equal(digest(bytes), rawSha256, 'direct and aggregate records differ');
  assert.equal(validateCorpus(lean, bytes, population).claims, n);
  const pairs = Array.from({length: n}, (_, i) => bytes.subarray(i * width(lean), i * width(lean) + 72));
  // Protocol 7 encodes two vectors (XMSS first), followed by an absent DA flag.
  const count = Buffer.alloc(8);
  count.writeBigUInt64LE(BigInt(n));
  const keys = [count, ...pairs.sort(Buffer.compare)];
  const empty = Buffer.alloc(8);
  const lists = name === 'lean-xmss' ? [...keys, empty] : [empty, ...keys];
  const expected = Buffer.concat([...lists, Buffer.alloc(1)]);
  assert.equal(expected.length, claimBytes);
  assert.equal(digest(expected), claims, 'claim set differs');
}

export function cost(row, aggregate) {
  assert.equal(row.accounting.physicalAttempts, 1, 'account for discarded attempts separately');
  assert.equal(aggregate ? row.complete : row.memoryComplete, true);
  assert.equal(Number(aggregate ? row.dirtyStable : row.stableDirty), 0);
  const heapDirty = aggregate ? row.dirtyHeap : row.heapDirty;
  assert.ok(heapDirty != null);
  const delta = row.delta;
  const committedBytes = delta?.available && delta.crossChecked ? delta.bytes : null;
  if (committedBytes !== null) {
    assert.ok(Number.isSafeInteger(committedBytes) && committedBytes >= 0);
    assert.equal(delta.stableBytes, 0);
    assert.equal(committedBytes, delta.heapBytes);
  }
  return {committedBytes, instructions: Number(row.instructions), requestBytes: row.requestBytes, replyBytes: row.replyBytes,
    heapDirty: Number(heapDirty), pageInstructions: Number(row.pageInstructions), hostMillis: row.hostMillis};
}

export async function compare(direct, population, backend, dirs, name = 'lean-sphincs') {
  assert.ok(['lean-sphincs', 'lean-xmss'].includes(name));
  const lean = schemes.get(name);
  assert.ok(['distinct', 'one-key', 'mixed'].includes(population) && lean.backends.includes(backend));
  const artifact = await load(direct, 'artifact.json');
  const results = await load(direct, 'results.json');
  assert.equal(results.status, 'PASS');
  const directRows = await rows(direct);
  assert.equal(results.count, directRows.length);
  const cohort = directRows.filter(r => r.name === name && r.pattern === 'valid' &&
    r.population === population && r.backend === backend && !r.diagnostic);
  const changing = cohort.some(r => r.variant !== undefined);
  const selected = changing ? cohort : cohort.filter(r => r.sample === 0);
  assert.ok(selected.length > 0 && dirs.length > 0);
  if (changing) {
    assert.equal(dirs.length, 1, 'changing inputs need a single ordered proof run');
    assert.equal(new Set(selected.map(r => r.count)).size, 1);
    selected.forEach((row, i) => assert.equal(row.sample, i));
  }
  const proofs = new Map();
  let program, setup, guest, route;
  for (const dir of dirs) {
    const {inputs, artifact: proofArtifact, target, guest: guestHash, options} = await load(dir, 'inputs.json');
    assert.equal(options?.scheme ?? 'sphincs', name === 'lean-xmss' ? 'xmss' : 'sphincs');
    const config = {method: options?.scoped ? 'scoped_verify' : 'verify',
      mode: options?.mode ?? 'baseline', history: options?.history ?? false};
    route ??= config;
    assert.deepEqual(config, route, 'aggregate verification settings differ');
    assert.equal(target, artifact.canonicalBuild.target);
    program ??= proofArtifact.wasmSha256;
    guest ??= guestHash;
    assert.equal(proofArtifact.wasmSha256, program);
    assert.equal(guestHash, guest);
    const captures = await rows(dir);
    const prep = captures.find(row => row.label === 'prepare');
    assert.equal(prep.report.status, 'ok');
    setup ??= cost(prep, true);
    const valid = captures.filter(r => r.label.startsWith('valid-'));
    if (changing) {
      assert.equal(valid.length, selected.length, 'different sample counts');
      assert.ok(inputs.length > 1 && valid.length % inputs.length === 0);
      assert.equal(new Set(inputs.map(x => x.claims)).size, inputs.length, 'repeated claim set');
      inputs.forEach((input, i) => assert.equal(input.variant, i));
    }
    for (const [i, row] of valid.entries()) {
      const input = changing ? inputs[i % inputs.length] : inputs.find(x => row.label === 'valid-' + x.n);
      assert.ok(input, 'no input for ' + row.label);
      if (changing) {
        assert.equal(row.sample, i);
        assert.equal(row.n, selected[i].count);
        assert.equal(row.n, input.n);
        assert.equal(row.variant, input.variant);
        assert.equal(row.variant, selected[i].variant, 'variant order differs');
      }
      assert.equal(row.method, route.method);
      assert.equal(row.report.status, 'ok');
      assert.equal(row.profile, null);
      assert.equal(row.pageBytes, '65536');
      const key = changing ? i : input.n;
      assert.ok(!proofs.has(key), 'duplicate proof prefix');
      proofs.set(key, {row, input});
    }
    if (!changing) assert.equal(valid.length, inputs.length, 'missing proof prefix');
  }
  const pairs = [];
  for (const row of selected.sort((a, b) => a.count - b.count)) {
    const n = row.count;
    assert.equal(row.status, 'PASS');
    assert.equal(row.checked, n);
    assert.equal(row.claims, n);
    assert.deepEqual(row.verdicts, Array(n).fill(1));
    const key = changing ? row.sample : n;
    assert.ok(proofs.has(key), 'missing proof for N=' + n);
    const {row: other, input} = proofs.get(key);
    assert.equal(row.recordsSha256, input.rawSha256);
    matchInput(await readFile(join(direct, row.file)), input, population, name);
    pairs.push({n, sample: changing ? row.sample : undefined, variant: row.variant, keys: row.keys,
      records: input.rawSha256, proofBytes: input.proofBytes,
      claimBytes: input.claimBytes, direct: cost(row, false), aggregate: cost(other, true)});
    proofs.delete(key);
  }
  const result = {name, population, backend, route, directModule: artifact.wasmSha256,
    proofModule: program, guest, setup, pairs};
  if (changing) return result;
  const firstSaving = {};
  for (const field of ['instructions', 'requestBytes', 'heapDirty']) {
    firstSaving[field] = pairs.find(p => p.aggregate[field] < p.direct[field])?.n ?? null;
  }
  if (pairs.every(p => p.aggregate.committedBytes !== null && p.direct.committedBytes !== null)) {
    firstSaving.committedBytes = pairs.find(p => p.aggregate.committedBytes < p.direct.committedBytes)?.n ?? null;
  }
  return {...result, firstSaving, unmatchedProofCounts: [...proofs.keys()]};
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const xmss = process.argv[2] === '--xmss';
  const [direct, population, backend, ...dirs] = process.argv.slice(xmss ? 3 : 2);
  console.log(JSON.stringify(await compare(direct, population, backend, dirs,
    xmss ? 'lean-xmss' : 'lean-sphincs'), null, 2));
}
