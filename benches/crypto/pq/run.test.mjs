import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {digest, generate, schemes, validateCorpus, width} from './corpus.mjs';
import {challenge} from './run.mjs';

test('independent signatures, distribution checks and negative controls', () => {
  const scheme = schemes.get('ml-dsa-44');
  for (const [population, keys] of [['one-key', 1], ['mixed', 2], ['distinct', 4]]) {
    const {bytes} = generate('ml-dsa-44', 4, population);
    assert.deepEqual(validateCorpus(scheme, bytes, population), {keys, claims: 4});
    assert.throws(() => validateCorpus(scheme, bytes.subarray(1), population));
    assert.throws(() => validateCorpus(scheme, bytes, 'identical'));
    for (const pattern of ['mixed', 'invalid', 'early']) {
      const changed = challenge(scheme, bytes, pattern);
      assert.deepEqual([...changed.verdicts], pattern === 'mixed' ? [1, 0, 1, 0] : [0, 0, 0, 0]);
      assert.throws(() => validateCorpus(scheme, changed.bytes, population), /OpenSSL rejected/);
    }
    assert.deepEqual(challenge(scheme, bytes, 'valid').bytes, bytes);
  }
});

test('leanSPHINCS fixtures preserve distinct claims and change exactly the selected bytes', async () => {
  const bytes = await readFile(new URL('../cases/src/lean_sphincs/distinct.bin', import.meta.url));
  const scheme = schemes.get('lean-sphincs');
  assert.deepEqual(validateCorpus(scheme, bytes, 'distinct'), {keys: 100, claims: 100});
  for (const [pattern, offset] of [['early', 72 + 18 + 16 * 198 + 3], ['invalid', width(scheme) - 1]]) {
    const changed = challenge(scheme, bytes, pattern);
    for (let i = 0; i < 100; i++) changed.bytes[i * width(scheme) + offset] ^= 1;
    assert.deepEqual(changed.bytes, bytes);
  }
  assert.throws(() => challenge(schemes.get('slh-dsa-shake-128s'), Buffer.alloc(7924), 'early'));
});

test('proof join requires the raw signatures and the independent claim commitment', async () => {
  const {matchInput} = await import('./compare.mjs');
  const bytes = await readFile(new URL('../cases/src/lean_sphincs/distinct.bin', import.meta.url));
  const first = bytes.subarray(0, 5718);
  const input = {n: 1, rawBytes: 5718, claimBytes: 89,
    rawSha256: 'f338b9e7644f071b77a1814109ae223a46fc783b0770675128e24a59f923ca24',
    claims: 'fae229514be07f4fe1a4c163e0d204bf0872ba69acc573e288a7828055430ab4'};
  matchInput(first, input, 'distinct');
  assert.throws(() => matchInput(first, {...input, claims: 'wrong'}, 'distinct'), /claim set/);
  first[5717] ^= 1;
  assert.throws(() => matchInput(first, input, 'distinct'), /records differ/);
});

test('leanXMSS binds the first claim list and checks the full raw signature', async () => {
  const {matchInput} = await import('./compare.mjs');
  const bytes = await readFile(new URL('../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat', import.meta.url));
  const input = {n: 1, rawBytes: 1966, claimBytes: 89,
    rawSha256: '88921f23c0b9dded11588b718a3935c0fcdeabb5bbc791c7309c1b28423d0085',
    claims: 'da2128b5acc36c761aa13e85d61a9909a529e7c03ea19100109db41010a66fe4'};
  const wrongList = '3aa23878458b3658688bd77b20c56fd045cb8179501c0ee127dbc3359aa97fc8';
  matchInput(bytes, input, 'distinct', 'lean-xmss');
  assert.throws(() => matchInput(bytes, {...input, claims: wrongList}, 'distinct', 'lean-xmss'), /claim set/);
  assert.throws(() => matchInput(bytes, input, 'distinct', 'lean-sphincs'));
  const scheme = schemes.get('lean-xmss');
  const changed = challenge(scheme, Buffer.concat([bytes, bytes, bytes]), 'mixed');
  assert.deepEqual([...changed.verdicts], [1, 0, 1]);
  changed.bytes[2 * width(scheme) - 1] ^= 1;
  assert.deepEqual(changed.bytes, Buffer.concat([bytes, bytes, bytes]));
  assert.throws(() => challenge(scheme, bytes, 'early'), /early mutation/);
  bytes[1965] ^= 1;
  assert.throws(() => matchInput(bytes, input, 'distinct', 'lean-xmss'), /records differ/);
});

test('replay binds requests, completed work and independent verdicts across retries', async () => {
  const {matchRuns} = await import('./replay.mjs');
  const row = {name: 'lean-xmss', population: 'distinct', count: 2, backend: 'x2', pattern: 'mixed',
    bits: 64, sample: 0, claims: 2, keys: 2, corpusSha256: 'clean', recordsSha256: 'mixed',
    requestSha256: 'wire', requestBytes: 3941, replyBytes: 11, checked: 2, prepared: 0, verdicts: [1, 0],
    status: 'PASS', instructions: '40', body: '30', pageInstructions: '5', heapDirty: 1, heapAccessed: 2,
    stableDirty: 0, memoryComplete: true, hostMillis: 10,
    accounting: {physicalAttempts: 1, committedMessageInstructions: '40', committedAttemptRoundInstructions: '40',
      allAttemptRoundInstructions: '40', discardedAttemptRoundInstructions: '0',
      allAttemptMemoryDetailsAvailable: true, discardedAttempts: []}};
  const retried = {...row, replyBytes: 10, accounting: {...row.accounting, physicalAttempts: 2, allAttemptRoundInstructions: '60',
    discardedAttemptRoundInstructions: '20', discardedAttempts: [{}], allAttemptMemoryDetailsAvailable: false}};
  const [{before, after}] = matchRuns([row], [retried]);
  assert.equal(before.whole, after.whole);
  assert.equal(after.replyBytes, 10);
  assert.equal(after.discarded, 20);
  assert.equal(after.memoryComplete, false);
  for (const delta of [{checked: 1}, {keys: 1}, {verdicts: [0, 1]}, {requestSha256: 'changed'},
    {sample: 2}, {stableDirty: 1}, {memoryComplete: false}]) {
    assert.throws(() => matchRuns([row], [{...row, ...delta}]));
  }
  assert.throws(() => matchRuns([row, row], [row, row]), /duplicate/);
});

test('aggregate comparison binds the scoped method and reports only confirmed delta', async t => {
  const {mkdtemp, mkdir, writeFile, rm} = await import('node:fs/promises');
  const {join} = await import('node:path');
  const {tmpdir} = await import('node:os');
  const {compare} = await import('./compare.mjs');
  const direct = await mkdtemp(join(tmpdir(), 'pq-compare-'));
  t.after(() => rm(direct, {recursive: true, force: true}));
  const aggregate = join(direct, 'aggregate');
  await mkdir(aggregate);
  const bytes = await readFile(new URL('../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat', import.meta.url));
  const input = {n: 1, rawBytes: 1966, claimBytes: 89,
    rawSha256: '88921f23c0b9dded11588b718a3935c0fcdeabb5bbc791c7309c1b28423d0085',
    claims: 'da2128b5acc36c761aa13e85d61a9909a529e7c03ea19100109db41010a66fe4'};
  const delta = {available: true, crossChecked: true, heapBytes: 4096, stableBytes: 0, bytes: 4096};
  const base = {instructions: '20', pageInstructions: '10', requestBytes: 10, replyBytes: 2,
    accounting: {physicalAttempts: 1}, delta};
  const verify = {...base, label: 'valid-1', method: 'scoped_verify', report: {status: 'ok'},
    complete: true, dirtyStable: '0', dirtyHeap: '1', profile: null, pageBytes: '65536'};
  const save = (dir, file, value) => writeFile(join(dir, file), JSON.stringify(value));
  await writeFile(join(direct, 'records'), bytes);
  await save(direct, 'artifact.json', {wasmSha256: 'direct', canonicalBuild: {target: 'wasm64-unknown-unknown'}});
  await save(direct, 'results.json', {status: 'PASS', count: 1});
  await save(direct, 'rows.jsonl', {...base, backend: 'x2', name: 'lean-xmss', population: 'distinct',
    sample: 0, count: 1, pattern: 'valid', checked: 1, claims: 1, verdicts: [1], status: 'PASS',
    recordsSha256: input.rawSha256, file: 'records', memoryComplete: true, stableDirty: 0, heapDirty: 1});
  await save(aggregate, 'inputs.json', {target: 'wasm64-unknown-unknown', artifact: {wasmSha256: 'proof'},
    guest: 'guest', inputs: [input], options: {scheme: 'xmss', scoped: true, mode: 'clean'}});
  const run = async row => {
    await writeFile(join(aggregate, 'rows.jsonl'),
      [{...verify, label: 'prepare', method: 'prepare'}, row].map(r => JSON.stringify(r)).join('\n'));
    return compare(direct, 'distinct', 'x2', [aggregate], 'lean-xmss');
  };
  assert.equal((await run(verify)).pairs[0].aggregate.committedBytes, 4096);
  assert.equal((await run({...verify, delta: {available: false}})).pairs[0].aggregate.committedBytes, null);
  await assert.rejects(run({...verify, method: 'verify'}));
  await assert.rejects(run({...verify, delta: {...delta, bytes: 0}}));

  // Two changing windows followed by the same windows in the same order.
  const second = Buffer.from(bytes);
  second[36] ^= 1;
  await writeFile(join(direct, 'second'), second);
  const prefix = Buffer.alloc(8);
  prefix.writeBigUInt64LE(1n);
  const inputs = [{...input, variant: 0}, {...input, variant: 1, rawSha256: digest(second),
    claims: digest(Buffer.concat([prefix, second.subarray(0, 72), Buffer.alloc(9)]))}];
  await save(aggregate, 'inputs.json', {target: 'wasm64-unknown-unknown', artifact: {wasmSha256: 'proof'},
    guest: 'guest', inputs, options: {scheme: 'xmss', scoped: true, mode: 'clean'}});
  const first = JSON.parse(await readFile(join(direct, 'rows.jsonl'), 'utf8'));
  const variants = [0, 1, 0, 1];
  await save(direct, 'results.json', {status: 'PASS', count: variants.length});
  await writeFile(join(direct, 'rows.jsonl'), variants.map((variant, sample) =>
    JSON.stringify({...first, sample, variant, file: variant ? 'second' : 'records',
      recordsSha256: inputs[variant].rawSha256})).join('\n'));
  const replay = async order => {
    const calls = order.map((variant, sample) => ({...verify, n: 1, label: 'valid-1-' + sample, sample, variant}));
    await writeFile(join(aggregate, 'rows.jsonl'),
      [{...verify, label: 'prepare', method: 'prepare'}, ...calls].map(r => JSON.stringify(r)).join('\n'));
    return compare(direct, 'distinct', 'x2', [aggregate], 'lean-xmss');
  };
  assert.deepEqual((await replay(variants)).pairs.map(p => p.variant), variants);
  await assert.rejects(replay([0, 1, 1, 0]));
  await assert.rejects(replay([0, 1]), /different sample counts/);
});
