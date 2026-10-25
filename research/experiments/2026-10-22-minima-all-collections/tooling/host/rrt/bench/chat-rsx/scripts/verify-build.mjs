import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const defaultManifest = fileURLToPath(new URL('../build/manifest.json', import.meta.url));

/** Refuse stale Wasm, generated bindings, libraries or compiler/plugin inputs. */
export async function verifyBuild(manifestPath = defaultManifest) {
  const manifest = JSON.parse(await readFile(manifestPath, 'utf8'));
  const records = new Map();
  function collect(value) {
    if (!value || typeof value !== 'object') return;
    if (typeof value.path === 'string' && typeof value.sha256 === 'string') {
      const previous = records.get(value.path);
      if (previous && previous.sha256 !== value.sha256) throw new Error(`Conflicting provenance for ${value.path}`);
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
  }));
  for (const result of checked) if (result.status === 'rejected') throw result.reason;
  if (mismatches.length) throw new Error(`Build inputs or outputs changed; run npm run build:\n${mismatches.join('\n')}`);
  return {manifest, filesChecked: records.size};
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  const {filesChecked} = await verifyBuild(process.argv[2]);
  console.log(`Verified ${filesChecked} build input and output hashes.`);
}
