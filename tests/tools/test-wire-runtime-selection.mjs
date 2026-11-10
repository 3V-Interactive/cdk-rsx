import test from 'node:test';
import assert from 'node:assert/strict';
import {copyFile, mkdir, mkdtemp, rm, writeFile} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {spawnSync} from 'node:child_process';

const loader = fileURLToPath(new URL('../pocketic/wire-runtime.mjs', import.meta.url));
const inspect = `
const runtime = await import(process.argv[1]);
console.log(JSON.stringify({sources: runtime.runtimeSourceUrls,
  frozen: Object.isFrozen(runtime.runtimeSourceUrls),
  method: runtime.createMethodCodec(), payload: runtime.createPayloadCodec()}));`;

async function fixture(t) {
  const root = await mkdtemp(join(tmpdir(), 'selected Wire runtime '));
  t.after(() => rm(root, {recursive: true, force: true}));
  const pocketic = join(root, 'tests/pocketic');
  await mkdir(pocketic, {recursive: true});
  const copied = join(pocketic, 'wire-runtime.mjs');
  await copyFile(loader, copied);
  const artifact = join(root, 'canonical artifact');
  await mkdir(artifact);
  const module = join(artifact, 'wire-runtime.mjs');
  const codec = join(artifact, 'wire-codec.mjs');
  await writeFile(module, "export {createMethodCodec, createPayloadCodec} from './wire-codec.mjs';\n");
  await writeFile(codec, "export const createMethodCodec = () => 'selected-method'; export const createPayloadCodec = () => 'selected-payload';\n");
  const run = selected => spawnSync(process.execPath, ['--input-type=module', '-e', inspect, pathToFileURL(copied).href],
    {cwd: root, env: {...process.env, CDK_RSX_WIRE_RUNTIME: selected}, encoding: 'utf8'});
  return {root, pocketic, module, codec, run};
}

test('selected artifact sources are the loaded runtime pair without an ambient generated tree', async t => {
  const f = await fixture(t);
  assert.equal(existsSync(join(f.pocketic, '.generated')), false);
  const child = f.run(f.module);
  assert.equal(child.status, 0, child.stderr);
  const value = JSON.parse(child.stdout);
  assert.deepEqual(value.sources.map(fileURLToPath), [f.module, f.codec]);
  assert.equal(value.frozen, true);
  assert.equal(value.method, 'selected-method');
  assert.equal(value.payload, 'selected-payload');
  assert.equal(existsSync(join(f.pocketic, '.generated')), false);
});

test('a relative artifact selection is refused', async t => {
  const f = await fixture(t);
  const child = f.run('canonical artifact/wire-runtime.mjs');
  assert.notEqual(child.status, 0);
  assert.match(child.stderr, /CDK_RSX_WIRE_RUNTIME must be an absolute module path/);
});

test('a missing explicit runtime cannot fall back to ambient generated code', async t => {
  const f = await fixture(t);
  const ambient = join(f.pocketic, '.generated');
  await mkdir(ambient);
  await writeFile(join(ambient, 'wire-runtime.mjs'), "export const createMethodCodec = () => 'ambient'; export const createPayloadCodec = () => 'ambient';\n");
  const child = f.run(join(f.root, 'absent artifact/wire-runtime.mjs'));
  assert.notEqual(child.status, 0);
  assert.match(child.stderr, /Generated IC Wire host runtime is missing/);
});
