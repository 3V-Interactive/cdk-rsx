import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, open, readFile} from 'node:fs/promises';
import {isAbsolute, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

// Canonical Cargo feature sets. Nested owners also enable recorded-owner.
export function assertHeavyImage(features) {
  const images = [[], ['recorded-owner'], ['nested-owners', 'recorded-owner'],
    ['tripwire'], ['tripwire', 'tripwire-workload']];
  assert.ok(images.some(image => JSON.stringify(image) === JSON.stringify(features)), 'Unknown RRT codec image');
}

// Accept both forms, but never silently choose between duplicate arguments.
export function flagValue(args, key, fallback) {
  const flag = `--${key}`;
  let value = fallback, found = false;
  for (let i = 0; i < args.length; i++) {
    if (args[i] !== flag && !args[i].startsWith(`${flag}=`)) continue;
    assert.ok(!found, `Duplicate ${flag}`);
    found = true;
    value = args[i] === flag ? args[++i] : args[i].slice(flag.length + 1);
    assert.ok(value !== undefined && value !== '' && !value.startsWith('--'), `Missing value for ${flag}`);
  }
  return value;
}

// Leave the IC's ordinary DTS and message limit in control.
export const unlimitedBudget = (1n << 64n) - 1n;
export const defaultInstructionBudget = 500_000_000n;
export const instructionBudget = (value = defaultInstructionBudget) => value === 'unlimited' ? unlimitedBudget : BigInt(value);

export function artifactDirectory(args, environment, fallback) {
  const selected = flagValue(args, 'build-dir');
  if (selected && environment.TAKT_BUILD_DIR) {
    assert.equal(resolve(selected), resolve(environment.TAKT_BUILD_DIR),
      '--build-dir and TAKT_BUILD_DIR select different artifacts');
  }
  const path = selected ?? environment.TAKT_BUILD_DIR;
  return path ? pathToFileURL(resolve(path) + '/') : fallback;
}

export function checkWasm(args, actualSha256) {
  const expected = flagValue(args, 'expected-wasm-sha256');
  if (expected !== undefined) {
    assert.match(expected, /^[0-9a-f]{64}$/, 'Expected Wasm SHA must be a full lowercase SHA-256');
    assert.equal(actualSha256, expected, 'Selected Wasm does not match the intended artifact');
  }
}

export async function selectBlockVerifier(manifest) {
  const verifier = manifest.blockVerifier;
  assert.ok(verifier && isAbsolute(verifier.path ?? '') && verifier.sha256,
    'The artifact manifest must pin its typed Wire block verifier');
  const bytes = await readFile(verifier.path);
  assert.equal(createHash('sha256').update(bytes).digest('hex'), verifier.sha256,
    'Typed Wire block verifier changed');
  process.env.RRT_BLOCK_VERIFIER = verifier.path;
}

async function replaceOwned(handle, text) {
  const bytes = Buffer.from(text);
  for (let position = 0; position < bytes.length;) {
    const {bytesWritten} = await handle.write(bytes, position, bytes.length - position, position);
    assert.ok(bytesWritten > 0, 'Could not write reserved result');
    position += bytesWritten;
  }
  await handle.truncate(bytes.length);
}

// Reserve both names before dispatch. Only these owned handles may update an
// in-progress multi-workload run; a later process cannot overwrite its evidence.
export async function reserveResults(directory, stem) {
  await mkdir(directory, {recursive: true});
  const raw = await open(new URL(`${stem}.json`, directory), 'wx');
  let markdown;
  try { markdown = await open(new URL(`${stem}.md`, directory), 'wx'); }
  catch (error) { await raw.close(); throw error; }
  return {
    async write(rawText, markdownText) {
      await replaceOwned(raw, rawText);
      await replaceOwned(markdown, markdownText);
    },
    async close() { await Promise.all([raw.close(), markdown.close()]); },
  };
}
