import assert from 'node:assert/strict';
import {mkdtemp, readFile, rm, stat, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {installPinnedBinary} from './binary.mjs';

async function fixture(run) {
  const root = await mkdtemp(join(tmpdir(), 'pic-binary-'));
  try {
    const source = join(root, 'source'), target = join(root, 'target'), frozenPath = join(root, 'frozen');
    const bytes = Buffer.from('independent binary fixture');
    const expectedHash = createHash('sha256').update(bytes).digest('hex');
    await writeFile(source, bytes, {mode: 0o755});
    await run({root, source, target, frozenPath, bytes, expectedHash});
  } finally {await rm(root, {recursive: true, force: true});}
}

test('verified frozen executable shares an inode; unlinking a session leaves the cache', () => fixture(async f => {
  await writeFile(f.frozenPath, f.bytes, {mode: 0o555});
  const result = await installPinnedBinary(f);
  assert.equal(result.kind, 'immutable-hardlink');
  assert.equal((await stat(f.target)).ino, (await stat(f.frozenPath)).ino);
  assert.equal((await stat(f.frozenPath)).mode & 0o777, 0o555);
  await rm(f.target);
  assert.deepEqual(await readFile(f.frozenPath), f.bytes);
}));

test('missing optional cache copies the exact pinned executable', () => fixture(async f => {
  const result = await installPinnedBinary(f);
  assert.equal(result.kind, 'copy');
  assert.notEqual((await stat(f.target)).ino, (await stat(f.source)).ino);
  assert.deepEqual(await readFile(f.target), f.bytes);
}));

test('wrong source, corrupt cache and writable cache fail before launch', () => fixture(async f => {
  await assert.rejects(installPinnedBinary({...f, expectedHash: '00'.repeat(32)}), /Source binary/);
  await writeFile(f.frozenPath, 'corrupt', {mode: 0o555});
  await assert.rejects(installPinnedBinary(f), /Frozen binary differs/);
  await rm(f.frozenPath);
  await writeFile(f.frozenPath, f.bytes, {mode: 0o755});
  await assert.rejects(installPinnedBinary(f), /read-only executable/);
  await assert.rejects(stat(f.target), {code: 'ENOENT'});
}));

test('neither copy nor hardlink overwrites an existing destination', () => fixture(async f => {
  await writeFile(f.target, 'keep');
  await assert.rejects(installPinnedBinary(f), {code: 'EEXIST'});
  await writeFile(f.frozenPath, f.bytes, {mode: 0o555});
  await assert.rejects(installPinnedBinary(f), {code: 'EEXIST'});
  assert.equal(await readFile(f.target, 'utf8'), 'keep');
}));

test('cross-device cache uses a checked independent copy', async t => fixture(async f => {
  let other;
  try {other = await mkdtemp('/dev/shm/pic-binary-');} catch {t.skip('No second filesystem'); return;}
  try {
    if ((await stat(other)).dev === (await stat(f.root)).dev) {t.skip('Same filesystem'); return;}
    const frozenPath = join(other, 'frozen');
    await writeFile(frozenPath, f.bytes, {mode: 0o555});
    assert.equal((await installPinnedBinary({...f, frozenPath})).kind, 'copy');
    assert.deepEqual(await readFile(f.target), f.bytes);
  } finally {await rm(other, {recursive: true, force: true});}
}));
