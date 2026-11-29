import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

/** Refuse stale Wasm, generated bindings, libraries or compiler/plugin inputs. */
export async function verifyBuild(manifestPath, retainOutputs = []) {
  if (!manifestPath) throw new Error('A build manifest path is required');
  const manifestBytes = await readFile(manifestPath);
  const manifest = JSON.parse(manifestBytes);
  const outputs = new Map();
  for (const path of retainOutputs) {
    if (!manifest.outputs?.some(row => row.path === path && typeof row.sha256 === 'string')) {
      throw new Error(`No verified output for ${path}`);
    }
    outputs.set(path, null);
  }
  const records = new Map();
  function collect(value) {
    if (!value || typeof value !== 'object') return;
    if (typeof value.path === 'string' && typeof value.sha256 === 'string') {
      const previous = records.get(value.path);
      if (previous && (previous.sha256 !== value.sha256 || previous.bytes !== value.bytes)) {
        throw new Error(`Conflicting provenance for ${value.path}`);
      }
      records.set(value.path, value);
    }
    for (const item of Object.values(value)) if (item && typeof item === 'object') collect(item);
  }
  collect(manifest);
  const mismatches = [];
  const checked = await Promise.allSettled([...records.values()].map(async expected => {
    const bytes = await readFile(expected.path);
    const hash = createHash('sha256').update(bytes).digest('hex');
    if (hash !== expected.sha256 || bytes.length !== expected.bytes) mismatches.push(expected.path);
    if (outputs.has(expected.path)) outputs.set(expected.path, {bytes, sha256: hash});
  }));
  for (const result of checked) if (result.status === 'rejected') throw result.reason;
  if (mismatches.length) throw new Error(`Build inputs or outputs changed; rebuild the selected artifacts:\n${mismatches.join('\n')}`);
  const manifestSha256 = createHash('sha256').update(manifestBytes).digest('hex');
  return {manifest, filesChecked: records.size, manifestSha256, outputs};
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  const {filesChecked} = await verifyBuild(process.argv[2]);
  console.log(`Verified ${filesChecked} build input and output hashes.`);
}
