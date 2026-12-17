import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, createSession, pocketIcHashes} from '../session.mjs';

const [binary, output] = process.argv.slice(2);
assert.ok(binary && output && !process.env.RRT_PIC_SERVER_URL, 'expected a private PocketIC and output file');
const server = await pocketIcHashes(binary);
assert.equal(server.sha256, server.pin);
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const wat = await readFile(new URL('desk.wat', import.meta.url));
const wasm = execFileSync('wat2wasm', ['-', '--output=-'], {input: wat});
const wasmSha256 = sha256(wasm);
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const scenarios = [
  ['reply', 1, 1],
  ['silent', 0, 0, /CanisterRejectedMessage\. Certified: false$/],
  ['twice', 0, 0, /already called.*Certified: false$/s],
  ['trap', 0, 0, /inspect-trap.*CanisterCalledTrap\. Certified: false$/s],
  ['peer', 1, 0],
  ['reject', 1, 1, /review-reject.*CanisterRejectedMessage\. Certified: true$/s],
  ['callbackTrap', 1, 0, /review-trap.*CanisterCalledTrap\. Certified: true$/s],
];
const observations = [];
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;

async function install() {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg: new Uint8Array()});
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, wasmSha256);
  return canisterId;
}

async function run(mode, [step, entered, published, error]) {
  const canisterId = await install();
  const call = step === 'peer'
    ? pic.updateCall({sender, canisterId: await install(), method: 'forward',
        arg: Uint8Array.of(mode, ...canisterId.toUint8Array())})
    : pic.updateCall({sender, canisterId, method: 'publish', arg: Uint8Array.of(mode)});
  if (error) await assert.rejects(call, error);
  else assert.deepEqual([...await call], [published]);
  const bytes = await pic.queryCall({sender, canisterId, method: 'state', arg: new Uint8Array()});
  assert.deepEqual([...bytes], [entered, published, 0], step);
  observations.push({step, entered: Boolean(bytes[0]), published: Boolean(bytes[1])});
}

try {
  for (const [mode, scenario] of scenarios.entries()) await run(mode, scenario);
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat), wasmSha256,
  observations}, null, 2) + '\n', {flag: 'wx'});
