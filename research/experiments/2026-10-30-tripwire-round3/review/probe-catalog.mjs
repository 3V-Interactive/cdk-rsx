// Execute only the exact raw compiler module's pure catalog admission hook.
// No IC import may run. This is not a PocketIC install/KEEP test.
import fs from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn } from 'node:child_process';
import readline from 'node:readline';

const directory = '/dev/shm/tripwire-r3-20261030';
const output = path.join(import.meta.dirname, 'compiled-catalog-repeat-probe.json');
const savedCatalog = 16_777_344;

async function admissionInstructions(file) {
  const child = spawn('wasm-objdump', ['-d', file], { stdio: ['ignore', 'pipe', 'inherit'] });
  const completed = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', code => code === 0 ? resolve() : reject(new Error(`WABT exit ${code}`)));
  });
  let selected = false;
  const instructions = [];
  for await (const line of readline.createInterface({ input: child.stdout, crlfDelay: Infinity })) {
    if (/^[0-9a-f]+ func\[\d+\]/.test(line)) {
      selected = line.includes('<__cdk_rsx_memory_abi_admit>');
    }
    if (selected && line.includes('|')) {
      const instruction = line.slice(line.indexOf('|') + 1).trim();
      if (instruction) instructions.push(instruction);
    }
  }
  await completed;
  if (!instructions.length) throw new Error('Missing admission body');
  return instructions;
}

async function load(role) {
  const artifacts = path.join(directory, `${role}-artifacts`);
  const manifest = JSON.parse(await fs.readFile(path.join(artifacts, 'reactor_cell.manifest.json'), 'utf8'));
  const rawFile = path.join(artifacts, 'reactor_cell.raw.wasm');
  const installedFile = path.join(artifacts, 'reactor_cell.wasm');
  const rawInstructions = await admissionInstructions(rawFile);
  const installedInstructions = await admissionInstructions(installedFile);
  if (JSON.stringify(rawInstructions) !== JSON.stringify(installedInstructions)) {
    throw new Error(`${role}: raw and installed admission operations differ`);
  }
  const rawBytes = await fs.readFile(rawFile);
  const rawHash = crypto.createHash('sha256').update(rawBytes).digest('hex');
  if (rawHash !== manifest.canonicalBuild.raw_wasm_sha256) throw new Error(`${role}: raw hash differs`);
  const module = await WebAssembly.compile(rawBytes);
  const imports = {};
  const attemptedImports = [];
  for (const entry of WebAssembly.Module.imports(module)) {
    if (entry.kind !== 'function') throw new Error(`Unexpected import kind ${entry.kind}`);
    imports[entry.module] ??= {};
    imports[entry.module][entry.name] = () => {
      attemptedImports.push(`${entry.module}.${entry.name}`);
      throw new Error('IC import called during pure catalog probe');
    };
  }
  const instance = await WebAssembly.instantiate(module, imports);
  const { memory, __stack_pointer: stack, __cdk_rsx_memory_abi_admit: admit } = instance.exports;
  if (!(memory instanceof WebAssembly.Memory) || !(stack instanceof WebAssembly.Global) || typeof admit !== 'function') {
    throw new Error('Missing exact raw hook/memory/stack exports');
  }
  const originalStack = Number(stack.value);
  const fresh = admit(0);
  if (fresh !== 1 || Number(stack.value) !== originalStack) throw new Error('Fresh admission or stack restoration failed');
  // Both exact admission bodies above reserve 64 bytes and ask Catalog::digest
  // to fill the first 32. These bytes remain after the stack pointer restores.
  const digest = Buffer.from(memory.buffer, originalStack - 64, 32);
  const digestCopy = Buffer.from(digest);
  const ownDigest = digestCopy.toString('hex');
  const saved = new Uint8Array(memory.buffer, savedCatalog, 32);
  saved.set(digestCopy);
  const matching = admit(1);
  if (matching !== 1) throw new Error('Own compiled catalog rejected');
  return { role, artifacts, manifest, rawHash, attemptedImports, memory, admit, saved,
    result: { installed_sha256: manifest.wasmSha256, raw_sha256: rawHash,
      normalized_admission_sha256: crypto.createHash('sha256').update(rawInstructions.join('\n')).digest('hex'),
      raw_installed_admission_operations_equal: true, node_version: process.version,
      fresh_admission: fresh, matching_saved_admission: matching, compiled_catalog_digest: ownDigest,
      memory_bytes: memory.buffer.byteLength, stack_before_after: originalStack, attempted_ic_imports: attemptedImports } };
}

const loaded = [];
for (const role of ['control', 'state-copy', 'streaming-flat']) loaded.push(await load(role));
const control = loaded[0];
const equal = loaded.every(row => row.result.compiled_catalog_digest === control.result.compiled_catalog_digest);
const cross = [];
for (const row of loaded.slice(1)) {
  row.saved.set(Buffer.from(control.result.compiled_catalog_digest, 'hex'));
  cross.push({role: row.role, admission_with_control_saved_digest: row.admit(1)});
}
const result = {
  status: equal && cross.every(row => row.admission_with_control_saved_digest === 1) ? 'PASS' : 'REVIEW',
  scope: 'Local exact raw-Wasm pure catalog/admission execution; no IC imports, server, install or KEEP.',
  all_compiled_catalog_digests_equal: equal,
  images: loaded.map(row => ({role: row.role, ...row.result})),
  cross,
  caveat: 'Equal compiled catalog digest is an admission contract observation, not actual IC KEEP/recovery qualification. Physical calls and application drain rules remain unchanged.'
};
await fs.writeFile(output, JSON.stringify(result, null, 2) + '\n');
process.stdout.write(JSON.stringify(result) + '\n');
