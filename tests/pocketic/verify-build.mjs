import {readFile, realpath, stat} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {basename, dirname, isAbsolute, relative, resolve, sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';

function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

function inside(directory, path) {
  const name = relative(directory, path);
  return name !== '' && name !== '..' && !name.startsWith(`..${sep}`) && !isAbsolute(name);
}

async function verifyCompletion(manifestPath, manifest, manifestSha256) {
  const suffix = '.manifest.json';
  if (!manifestPath.endsWith(suffix)) throw new Error('Expected a canonical build manifest path');
  const markerPath = manifestPath.slice(0, -suffix.length) + '.SHA256SUMS';
  const expected = [...manifest.outputs, {path: manifestPath, sha256: manifestSha256}]
    .map(row => `${row.sha256}  ${basename(row.path)}\n`).join('');
  if (await readFile(markerPath, 'utf8') !== expected) {
    throw new Error('Canonical completion checksum must cover the verified manifest and outputs');
  }
}

async function frozenSourcePaths(manifestPath, manifest, records, frozenApp) {
  const originalManifest = manifest.canonicalBuild?.manifest_path;
  if (typeof originalManifest !== 'string' || !isAbsolute(originalManifest) ||
      resolve(originalManifest) !== originalManifest || basename(originalManifest) !== 'Cargo.toml') {
    throw new Error('Expected a canonical app Cargo.toml path in the frozen build manifest');
  }
  const originalRoot = dirname(originalManifest);
  const frozenRoot = await realpath(frozenApp.sourceRoot);
  if (frozenRoot === originalRoot || !(await stat(frozenRoot)).isDirectory()) {
    throw new Error('Frozen app sourceRoot must be a separate directory');
  }

  // The Cargo documents identify local SDK dependencies and producer packages
  // even when a workspace puts them underneath the application directory.
  const metadataPath = manifestPath.replace(/\.manifest\.json$/, '.metadata.json.gz');
  const metadata = manifest.outputs.find(row => row.path === metadataPath);
  if (!metadata) throw new Error('Frozen app verification requires the original Cargo metadata output');
  const metadataBytes = await readFile(metadata.path);
  if (metadataBytes.length !== metadata.bytes || sha256(metadataBytes) !== metadata.sha256) {
    throw new Error(`Build inputs or outputs changed; rebuild the selected artifacts:\n${metadataPath}`);
  }
  const [app, sdk] = JSON.parse(gunzipSync(metadataBytes));
  const tooling = manifest.canonicalBuild?.compatibility?.tooling?.inputs;
  let producerPackages;
  if (tooling?.format === 'cdk-rsx-compat-tooling-v1') {
    producerPackages = tooling.local_packages;
  } else if (tooling?.format === 'cdk-rsx-cli-tooling-v1' && Array.isArray(tooling.local_producers)) {
    producerPackages = tooling.local_producers.map(row => row?.package);
  }
  if (!Array.isArray(producerPackages) || producerPackages.some(pkg =>
    typeof pkg?.name !== 'string' || typeof pkg?.version !== 'string')) {
    throw new Error('Invalid local producer inventory in the artifact receipt');
  }
  const producers = new Set(producerPackages.map(({name, version}) => `${name}@${version}`));
  const protectedRoots = [
    sdk.workspace_root,
    ...sdk.packages.map(pkg => dirname(pkg.manifest_path)),
    ...app.packages.filter(pkg => pkg.source !== null || producers.has(`${pkg.name}@${pkg.version}`))
      .map(pkg => dirname(pkg.manifest_path)),
  ];
  for (const flag of manifest.canonicalBuild.rustflags) {
    const match = /^--remap-path-prefix=(.+)=\/(?:cargo|build|rust-src|icrustmem)$/.exec(flag);
    if (match) protectedRoots.push(match[1]);
  }
  const compiler = manifest.canonicalBuild.compiler_path;
  const canFreeze = row => !row.live && inside(originalRoot, row.path) && row.path !== compiler &&
    !protectedRoots.some(directory => inside(directory, row.path));
  if (!records.has(originalManifest) || !canFreeze(records.get(originalManifest))) {
    throw new Error('Frozen app mapping must cover the original application Cargo.toml');
  }

  async function sourcePath(row) {
    if (!canFreeze(row)) return row.path;
    const frozenPath = await realpath(resolve(frozenRoot, relative(originalRoot, row.path)));
    if (!inside(frozenRoot, frozenPath)) throw new Error(`Frozen source escapes sourceRoot: ${row.path}`);
    return frozenPath;
  }
  return {metadataPath, metadataBytes, sourcePath};
}

/** Refuse stale Wasm, generated bindings, libraries or compiler/plugin inputs. */
export async function verifyBuild(manifestPath, retainOutputs = [], {requireCompletion = false, frozenApp} = {}) {
  if (!manifestPath) throw new Error('A build manifest path is required');
  manifestPath = resolve(manifestPath);
  const manifestBytes = await readFile(manifestPath);
  const manifestSha256 = sha256(manifestBytes);
  if (frozenApp !== undefined) {
    if (typeof frozenApp?.sourceRoot !== 'string' || !frozenApp.sourceRoot ||
        typeof frozenApp.manifestSha256 !== 'string' || !/^[a-f0-9]{64}$/.test(frozenApp.manifestSha256)) {
      throw new Error('Frozen app verification requires sourceRoot and the saved manifestSha256');
    }
    if (manifestSha256 !== frozenApp.manifestSha256) {
      throw new Error('Frozen build manifest differs from the saved manifestSha256');
    }
  }
  const manifest = JSON.parse(manifestBytes);
  if (requireCompletion || frozenApp !== undefined) await verifyCompletion(manifestPath, manifest, manifestSha256);
  const outputs = new Map();
  for (const path of retainOutputs) {
    if (!manifest.outputs?.some(row => row.path === path && typeof row.sha256 === 'string')) {
      throw new Error(`No verified output for ${path}`);
    }
    outputs.set(path, null);
  }
  const records = new Map();
  function collect(value, live) {
    if (!value || typeof value !== 'object') return;
    if (typeof value.path === 'string' && typeof value.sha256 === 'string') {
      const previous = records.get(value.path);
      if (previous && (previous.sha256 !== value.sha256 || previous.bytes !== value.bytes)) {
        throw new Error(`Conflicting provenance for ${value.path}`);
      }
      records.set(value.path, {...value, live: live || previous?.live});
    }
    for (const item of Object.values(value)) collect(item, live);
  }
  const {sources, ...provenance} = manifest;
  collect(provenance, true);
  collect(sources, false);
  const frozen = frozenApp && await frozenSourcePaths(manifestPath, manifest, records, frozenApp);
  const mismatches = [];
  const checked = await Promise.allSettled([...records.values()].map(async expected => {
    const path = frozen ? await frozen.sourcePath(expected) : expected.path;
    const bytes = path === frozen?.metadataPath ? frozen.metadataBytes : await readFile(path);
    const hash = sha256(bytes);
    if (hash !== expected.sha256 || bytes.length !== expected.bytes) mismatches.push(expected.path);
    if (outputs.has(expected.path)) outputs.set(expected.path, {bytes, sha256: hash});
  }));
  for (const result of checked) if (result.status === 'rejected') throw result.reason;
  if (mismatches.length) throw new Error(`Build inputs or outputs changed; rebuild the selected artifacts:\n${mismatches.join('\n')}`);
  return {manifest, filesChecked: records.size, manifestSha256, outputs};
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  const {filesChecked} = await verifyBuild(process.argv[2]);
  console.log(`Verified ${filesChecked} build input and output hashes.`);
}
