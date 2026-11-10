import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {test} from 'node:test';
import {artifactDirectory, checkWasm, flagValue, reserveResults, selectBlockVerifier} from '../support/run-io.mjs';

test('both argument forms select the same value and reject ambiguity', () => {
  assert.equal(flagValue(['--build-dir=/tmp/a=b'], 'build-dir'), '/tmp/a=b');
  assert.equal(flagValue(['--build-dir', '/tmp/a=b'], 'build-dir'), '/tmp/a=b');
  assert.equal(flagValue([], 'build-dir', 'default'), 'default');
  for (const args of [['--build-dir'], ['--build-dir='], ['--build-dir', '--results-dir=x'],
    ['--build-dir=a', '--build-dir', 'b']]) assert.throws(() => flagValue(args, 'build-dir'));
});

test('artifact intent rejects an environment/CLI mismatch and wrong Wasm', () => {
  const fallback = new URL('file:///fallback/');
  assert.equal(artifactDirectory(['--build-dir', '/tmp/a'], {TAKT_BUILD_DIR: '/tmp/a/'}, fallback).pathname, '/tmp/a/');
  assert.equal(artifactDirectory([], {}, fallback), fallback);
  assert.throws(() => artifactDirectory(['--build-dir=/tmp/a'], {TAKT_BUILD_DIR: '/tmp/b'}, fallback));
  const sha = 'a'.repeat(64);
  checkWasm(['--expected-wasm-sha256', sha], sha);
  assert.throws(() => checkWasm(['--expected-wasm-sha256=' + sha], 'b'.repeat(64)));
  assert.throws(() => checkWasm(['--expected-wasm-sha256=aaa'], sha));
});

test('block validation selects the artifact-pinned verifier and rejects changed bytes', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'fourcans-verifier-'));
  const previous = process.env.RRT_BLOCK_VERIFIER;
  try {
    const path = join(directory, 'verifier');
    const bytes = 'pinned verifier';
    await writeFile(path, bytes);
    const manifest = {blockVerifier: {path, sha256: createHash('sha256').update(bytes).digest('hex')}};
    await selectBlockVerifier(manifest);
    assert.equal(process.env.RRT_BLOCK_VERIFIER, path);
    await writeFile(path, 'different verifier');
    await assert.rejects(selectBlockVerifier(manifest), /Typed Wire block verifier changed/);
    await assert.rejects(selectBlockVerifier({}), /manifest must pin/);
  } finally {
    if (previous === undefined) delete process.env.RRT_BLOCK_VERIFIER;
    else process.env.RRT_BLOCK_VERIFIER = previous;
    await rm(directory, {recursive: true, force: true});
  }
});

test('reserved files support multi-workload updates while rejecting another writer before dispatch', async () => {
  const directory = pathToFileURL(await mkdtemp(join(tmpdir(), 'fourcans-results-')) + '/');
  let first;
  try {
    first = await reserveResults(directory, 'run');
    await first.write('{"runs":[1,2]}\n', 'long report');
    await assert.rejects(reserveResults(directory, 'run'), {code: 'EEXIST'});
    await first.write('{"runs":[]}\n', 'short');
    assert.equal(await readFile(new URL('run.json', directory), 'utf8'), '{"runs":[]}\n');
    assert.equal(await readFile(new URL('run.md', directory), 'utf8'), 'short');
  } finally {await first?.close(); await rm(directory, {recursive: true, force: true});}
});

test('concurrent reservations have one winner; existing Markdown is untouched', async () => {
  const directory = pathToFileURL(await mkdtemp(join(tmpdir(), 'fourcans-results-')) + '/');
  try {
    const results = await Promise.allSettled([reserveResults(directory, 'race'), reserveResults(directory, 'race')]);
    assert.equal(results.filter(r => r.status === 'fulfilled').length, 1);
    for (const result of results) if (result.status === 'fulfilled') await result.value.close();
    await writeFile(new URL('old.md', directory), 'saved report');
    await assert.rejects(reserveResults(directory, 'old'), {code: 'EEXIST'});
    assert.equal(await readFile(new URL('old.md', directory), 'utf8'), 'saved report');
  } finally {await rm(directory, {recursive: true, force: true});}
});
