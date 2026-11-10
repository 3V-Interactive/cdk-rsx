import assert from 'node:assert/strict';
import {constants} from 'node:fs';
import {copyFile, link, readFile, stat} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';

const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const implementation = {path: fileURLToPath(import.meta.url),
  sha256: hash(await readFile(new URL(import.meta.url)))};

/** Reuse a verified immutable cache when available; never change its mode. */
export async function installPinnedBinary({source, target, expectedHash,
  frozenPath = fileURLToPath(new URL(
    `../../playground/private-frozen-binaries/sha256/${expectedHash}/pocket-ic`, import.meta.url))}) {
  assert.match(expectedHash, /^[a-f0-9]{64}$/);
  assert.equal(hash(await readFile(source)), expectedHash, 'Source binary differs from its pin');
  if (frozenPath !== null) {
    try {
      const info = await stat(frozenPath);
      assert.ok(info.isFile() && (info.mode & 0o222) === 0 && (info.mode & 0o111) !== 0,
        'Frozen binary must be a read-only executable');
      assert.equal(hash(await readFile(frozenPath)), expectedHash, 'Frozen binary differs from its pin');
      await link(frozenPath, target);
      return {kind: 'immutable-hardlink', frozenPath, sha256: expectedHash, implementation};
    } catch (error) {
      if (!['ENOENT', 'EXDEV'].includes(error.code)) throw error;
    }
  }
  await copyFile(source, target, constants.COPYFILE_EXCL);
  assert.equal(hash(await readFile(target)), expectedHash, 'Copied binary differs from its pin');
  return {kind: 'copy', sha256: expectedHash, implementation};
}
