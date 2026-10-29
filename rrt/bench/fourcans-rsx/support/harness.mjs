import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {artifactDirectory, flagValue, selectBlockVerifier} from './run-io.mjs';
import {createWireActor, encodeWireInit} from '../../../../tests/pocketic/wire-client.mjs';
import {Principal} from '@icp-sdk/core/principal';
import {bindRechainInterface} from './rechain-client.mjs';
import {ingressCodec, headerCodec} from './tripwire-client.mjs';
import {session as createSession} from '../bench/session.mjs';

export const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
export const day = 86_400_000;
const artifacts = new Map();
export const buildDirectory = artifactDirectory(process.argv, process.env,
  new URL('../../../tmp/fourcans-rsx/', import.meta.url));
export async function artifact(name) {
  if (!artifacts.has(name)) {
    const definitions = JSON.parse(await readFile(new URL(`${name}.wire.json`, buildDirectory), 'utf8'));
    let ingress=null,header=null;
    const manifest=JSON.parse(await readFile(new URL('manifest.json',buildDirectory),'utf8'));
    if(manifest.features?.includes('tripwire-workload')){
      ingress=ingressCodec(JSON.parse(await readFile(new URL('tripwire-ingress.json',buildDirectory),'utf8')));
      header=headerCodec(JSON.parse(await readFile(new URL('tripwire-header.json',buildDirectory),'utf8')));
    }
    artifacts.set(name, {definitions, manifest, ingress, header, wasm: gzipSync(await readFile(new URL(`${name}.wasm`, buildDirectory)))});
  }
  return artifacts.get(name);
}
export async function install(pic, name, args = [], canisterOptions = {}) {
  const {definitions, manifest, wasm, ingress, header} = await artifact(name);
  const canisterId = await pic.createCanister(canisterOptions);
  await pic.installCode({canisterId, wasm, arg: encodeWireInit(definitions, args)});
  const actor = createWireActor({pic, canisterId, interface: definitions, sender: owner});
  bindRechainInterface(actor, definitions, manifest, header);
  actor.setPrincipal(owner);
  if(ingress){let sender=owner;const set=actor.setPrincipal;actor.setPrincipal=value=>{sender=value;set(value);};actor.start=async(kind,input)=>ingress.decode(await pic.updateCall({canisterId,sender,method:'start',arg:ingress.encode(kind,input)}));}
  return {name, args, canisterId, actor, ingress};
}
export async function upgrade(pic, fixture) {
  const {definitions, wasm} = await artifact(fixture.name);
  await pic.upgradeCanister({canisterId: fixture.canisterId, wasm,
    arg: encodeWireInit(definitions, fixture.args),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}
export async function until(pic, condition) {
  for (let round = 0; round < 40; round++) {
    if (await condition()) return;
    await pic.tick(10);
  }
  assert.fail('Execution did not reach the expected state');
}
export async function advance(pic, millis) {await pic.advanceTime(millis); await pic.tick(40)}
// Bind the calling file's test function. A cached bun:test import in a shared
// helper can otherwise register cases against a suite that already ran.
export function withPocketIc(test, options, timeoutMillis = 120_000) {
  return (name, body) => test(name, async () => {
    const manifestPath = flagValue(process.argv, 'build-manifest', new URL('manifest.json', buildDirectory));
    await selectBlockVerifier(JSON.parse(await readFile(manifestPath, 'utf8')));
    const session = await createSession(options);
    try {await body(session.pic)} finally {await session.shutdown()}
  }, timeoutMillis);
}
