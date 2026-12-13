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

function cost(row, aggregate) {
  assert.equal(row.accounting.physicalAttempts, 1, 'account for discarded attempts separately');
  assert.equal(aggregate ? row.complete : row.memoryComplete, true);
  assert.equal(Number(aggregate ? row.dirtyStable : row.stableDirty), 0);
  const heapDirty = aggregate ? row.dirtyHeap : row.heapDirty;
  assert.ok(heapDirty != null);
  return {instructions: Number(row.instructions), requestBytes: row.requestBytes, replyBytes: row.replyBytes,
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
  const selected = directRows.filter(r => r.name === name && r.pattern === 'valid' &&
    r.population === population && r.backend === backend && r.sample === 0 && !r.diagnostic);
  assert.ok(selected.length > 0 && dirs.length > 0);
  const proofs = new Map();
  let program, setup, guest;
  for (const dir of dirs) {
    const {inputs, artifact: proofArtifact, target, guest: guestHash, options} = await load(dir, 'inputs.json');
    assert.equal(options?.scheme ?? 'sphincs', name === 'lean-xmss' ? 'xmss' : 'sphincs');
    assert.equal(target, artifact.canonicalBuild.target);
    program ??= proofArtifact.wasmSha256;
    guest ??= guestHash;
    assert.equal(proofArtifact.wasmSha256, program);
    assert.equal(guestHash, guest);
    const captures = await rows(dir);
    const prep = captures.find(row => row.label === 'prepare');
    assert.equal(prep.report.status, 'ok');
    setup ??= cost(prep, true);
    for (const input of inputs) {
      const row = captures.find(r => r.label === 'valid-' + input.n);
      assert.equal(row.method, 'verify');
      assert.equal(row.report.status, 'ok');
      assert.equal(row.profile, null);
      assert.equal(row.pageBytes, '65536');
      assert.ok(!proofs.has(input.n), 'duplicate proof prefix');
      proofs.set(input.n, {row, input});
    }
  }
  const pairs = [];
  for (const row of selected.sort((a, b) => a.count - b.count)) {
    const n = row.count;
    assert.equal(row.status, 'PASS');
    assert.equal(row.checked, n);
    assert.equal(row.claims, n);
    assert.deepEqual(row.verdicts, Array(n).fill(1));
    assert.ok(proofs.has(n), 'missing proof for N=' + n);
    const {row: other, input} = proofs.get(n);
    assert.equal(row.recordsSha256, input.rawSha256);
    matchInput(await readFile(join(direct, row.file)), input, population, name);
    pairs.push({n, keys: row.keys, records: input.rawSha256, proofBytes: input.proofBytes,
      claimBytes: input.claimBytes, direct: cost(row, false), aggregate: cost(other, true)});
    proofs.delete(n);
  }
  const firstSaving = {};
  for (const field of ['instructions', 'requestBytes', 'heapDirty']) {
    firstSaving[field] = pairs.find(p => p.aggregate[field] < p.direct[field])?.n ?? null;
  }
  return {name, population, backend, directModule: artifact.wasmSha256, proofModule: program, guest,
    setup, firstSaving, pairs, unmatchedProofCounts: [...proofs.keys()]};
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const xmss = process.argv[2] === '--xmss';
  const [direct, population, backend, ...dirs] = process.argv.slice(xmss ? 3 : 2);
  console.log(JSON.stringify(await compare(direct, population, backend, dirs,
    xmss ? 'lean-xmss' : 'lean-sphincs'), null, 2));
}
