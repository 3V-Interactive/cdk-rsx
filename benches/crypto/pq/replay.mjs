#!/usr/bin/env node
// Compare two complete runs. Preserve each attempt ledger, even for aborted slices.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';

const key = r => JSON.stringify([r.name, r.population, r.count, r.pattern, r.backend, r.sample]);

function charge(row) {
  const a = row.accounting;
  assert.equal(row.status, 'PASS');
  assert.equal(row.checked, row.count);
  assert.equal(row.verdicts.length, row.count);
  assert.equal(row.memoryComplete, true);
  assert.equal(row.stableDirty, 0);
  assert.equal(a.committedMessageInstructions, row.instructions);
  assert.equal(a.physicalAttempts, a.discardedAttempts.length + 1);
  assert.equal(BigInt(a.allAttemptRoundInstructions),
    BigInt(a.committedAttemptRoundInstructions) + BigInt(a.discardedAttemptRoundInstructions));
  // The body counter is encoded in the reply and may cross a varint boundary.
  assert.ok(Number.isInteger(row.replyBytes) && row.replyBytes > 0);
  return {whole: Number(row.instructions), body: Number(row.body), pages: Number(row.pageInstructions),
    replyBytes: row.replyBytes,
    dirty: row.heapDirty, accessed: row.heapAccessed, hostMillis: row.hostMillis,
    attempts: a.physicalAttempts, allRounds: Number(a.allAttemptRoundInstructions),
    discarded: Number(a.discardedAttemptRoundInstructions), memoryComplete: a.allAttemptMemoryDetailsAvailable};
}

export function matchRuns(before, after) {
  const right = new Map(after.map(row => [key(row), row]));
  assert.equal(right.size, after.length, 'duplicate sample');
  assert.equal(before.length, after.length, 'different sample counts');
  return before.map(a => {
    const b = right.get(key(a));
    assert.ok(b, 'missing or repeated sample ' + key(a));
    right.delete(key(a));
    for (const field of ['bits', 'keys', 'claims', 'corpusSha256', 'recordsSha256', 'requestSha256',
      'requestBytes', 'checked', 'prepared', 'verdicts']) {
      assert.ok(a[field] != null, 'missing ' + field);
      assert.deepEqual(a[field], b[field], field + ' differs for ' + key(a));
    }
    const {name, population, count, backend, pattern, sample, keys, claims, requestBytes, requestSha256} = a;
    return {name, population, count, backend, pattern, sample, keys, claims, requestBytes, requestSha256,
      before: charge(a), after: charge(b)};
  });
}

async function run(dir) {
  const read = file => readFile(join(dir, file), 'utf8');
  const artifact = JSON.parse(await read('artifact.json'));
  const {count, status, excluded} = JSON.parse(await read('results.json'));
  const rows = (await read('rows.jsonl')).trimEnd().split('\n').map(JSON.parse);
  assert.equal(status, 'PASS');
  assert.equal(count, rows.length);
  const primary = rows.filter(r => r.method === 'fresh_verify_pq' && r.pattern !== 'truncated' && !r.diagnostic);
  assert.ok(primary.length > 0);
  return {artifact, excluded, primary};
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [a, b] = await Promise.all(process.argv.slice(2, 4).map(run));
  assert.deepEqual(a.excluded, b.excluded);
  const target = a.artifact.canonicalBuild.target;
  assert.equal(target, b.artifact.canonicalBuild.target);
  const pairs = matchRuns(a.primary, b.primary);
  console.log(JSON.stringify({target, before: a.artifact.wasmSha256, after: b.artifact.wasmSha256,
    excluded: a.excluded, matched: pairs.length, pairs}, null, 2));
}
