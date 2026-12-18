// Inputs common to the WAT probes. Each runner owns its schedule and assertions.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {createSession, pocketIcHashes} from './session.mjs';

export const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

export function compileWat(input, annotations = false) {
  const options = annotations ? ['--enable-annotations'] : [];
  return execFileSync('wat2wasm', [...options, '-', '--output=-'], {input});
}

export async function prepareProbe(runner, {source = 'desk.wat', annotations = false} = {}) {
  const [binary, output] = process.argv.slice(2);
  assert.ok(binary && output && !process.env.RRT_PIC_SERVER_URL, 'expected a private PocketIC and output file');
  const server = await pocketIcHashes(binary);
  assert.equal(server.sha256, server.pin);
  const wat = await readFile(new URL(source, runner));
  const wasm = compileWat(wat, annotations);
  const receipt = {
    serverSha256: server.sha256,
    watSha256: sha256(wat),
    wasmSha256: sha256(wasm),
    runnerSha256: sha256(await readFile(new URL(runner))),
    helperSha256: sha256(await readFile(import.meta.filename)),
    sessionSha256: sha256(await readFile(new URL('session.mjs', import.meta.url))),
    wat2wasm: execFileSync('wat2wasm', ['--version'], {encoding: 'utf8'}).trim(),
  };
  return {
    wat, wasm, wasmSha256: receipt.wasmSha256,
    start: (subnets = 1) => createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets}),
    async save(result) {
      await mkdir(dirname(output), {recursive: true});
      await writeFile(output, JSON.stringify({...result, ...receipt}, null, 2) + '\n', {flag: 'wx'});
    },
  };
}
