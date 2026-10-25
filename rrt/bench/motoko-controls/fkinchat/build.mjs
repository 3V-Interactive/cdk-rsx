import {readFile, writeFile, mkdir, readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {dirname, resolve, relative, join} from 'node:path';

const root = dirname(fileURLToPath(import.meta.url));
process.chdir(root);
const flags = new Set(process.argv.slice(2));
for (const flag of flags) if (!['--generate-only', '--check'].includes(flag)) throw new Error(`Unknown build option ${flag}`);
const build = join(root, 'build');
await mkdir(build, {recursive: true});

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {cwd: root, env: process.env, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, ...options});
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed:\n${result.stderr || result.stdout || result.error?.message}`);
  if (result.stderr) process.stderr.write(result.stderr);
  return result.stdout.trim();
}
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
async function fileRecord(path) {
  const bytes = await readFile(path);
  return {path, bytes: bytes.length, sha256: sha256(bytes)};
}
async function treeRecords(directory, extensions, prefix = '') {
  const result = [];
  for (const entry of (await readdir(directory, {withFileTypes: true})).sort((a, b) => a.name.localeCompare(b.name))) {
    const path = join(directory, entry.name), label = join(prefix, entry.name);
    if (entry.isDirectory()) result.push(...await treeRecords(path, extensions, label));
    else if (extensions.some(extension => entry.name.endsWith(extension))) result.push({...await fileRecord(path), relative: label});
  }
  return result;
}

// mops prints compiler arguments; dependency paths in this workspace contain no
// spaces. Refuse an unexpected shape rather than silently compiling other inputs.
const arguments_ = run('mops', ['sources']).split(/\s+/).filter(Boolean);
const packages = [];
for (let index = 0; index < arguments_.length; index += 3) {
  if (arguments_[index] !== '--package' || !arguments_[index + 2]) throw new Error('Unrecognized mops sources output');
  packages.push({name: arguments_[index + 1], path: resolve(root, arguments_[index + 2])});
}
const packagesFile = join(build, 'packages.json');
await writeFile(packagesFile, JSON.stringify(packages, null, 2) + '\n');
process.env.FKINCHAT_PACKAGES_FILE = packagesFile;
process.env.TAKT_MOC = join(root, 'scripts/moc.py');
const moc = process.env.TAKT_MOC;

const {generateProjects} = await import(pathToFileURL(resolve(root, '../takt/generator/inspection.mjs')));
const projects = JSON.parse(await readFile(join(root, 'src/workflows/projects.json'), 'utf8'));
const generated = await generateProjects(projects, {rootDirectory: root});
console.log(`Generated and typechecked ${generated.workflows.length} workflow(s).`);
if (flags.has('--generate-only')) process.exit(0);
if (flags.has('--check')) {
  run(moc, ['--check', join(root, 'src/main.mo')]);
  console.log('Chat actor typecheck passed.');
  process.exit(0);
}

const compilerInfo = JSON.parse(run(moc, ['--toolchain-info']));
const compilerArgs = ['--enhanced-orthogonal-persistence', '--idl', '--stable-types', '-o', join(build, 'chat.wasm'), join(root, 'src/main.mo')];
run(moc, compilerArgs);
await writeFile(join(build, 'chat.idl.mjs'), run('didc', ['bind', join(build, 'chat.did'), '--target', 'js']) + '\n');

const sourcePackages = [];
for (const package_ of packages) sourcePackages.push({...package_, files: await treeRecords(package_.path, ['.mo'])});
const plugins = [];
for (const plugin of compilerInfo.plugins) plugins.push({...plugin, files: await treeRecords(plugin.path, ['.cmxs', '.wasm', '.json'])});
let pocketIc = null;
try {
  const launch = JSON.parse(run(join(root, 'scripts/pocket-ic.py'), ['--toolchain-info']));
  pocketIc = {...await fileRecord(launch.binary), version: run(join(root, 'scripts/pocket-ic.py'), ['--version']), launch};
} catch (error) {
  console.warn(`PocketIC provenance unavailable: ${error.message}`);
}
const manifest = {
  format: 1, createdAt: new Date().toISOString(), root,
  compiler: {...await fileRecord(compilerInfo.compiler), version: run(moc, ['--version']), launch: compilerInfo.native, arguments: compilerArgs},
  rts: {release: await fileRecord(compilerInfo.releaseRts), debug: await fileRecord(compilerInfo.debugRts)},
  plugins, packages: sourcePackages,
  application: await treeRecords(join(root, 'src'), ['.mo', '.json']),
  generator: await treeRecords(resolve(root, '../takt/generator'), ['.mjs', '.json']),
  tooling: [...await treeRecords(join(root, 'scripts'), ['.py', '.mjs']), ...await Promise.all(['build.mjs', 'mops.toml', 'package.json', 'package-lock.json'].map(path => fileRecord(join(root, path))))],
  dcidTypescript: await treeRecords(resolve(root, '../dcid/typescript/dist'), ['.js', '.d.ts']),
  versions: {node: process.version, npm: run('npm', ['--version']), mops: run('mops', ['--version']), didc: run('didc', ['--version'])},
  pocketIc,
  outputs: await Promise.all(['chat.wasm', 'chat.did', 'chat.idl.mjs', 'chat.most'].map(path => fileRecord(join(build, path))))
};
await writeFile(join(build, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
console.log(`Built build/chat.wasm (${manifest.outputs[0].bytes} bytes), Candid bindings and provenance manifest.`);
