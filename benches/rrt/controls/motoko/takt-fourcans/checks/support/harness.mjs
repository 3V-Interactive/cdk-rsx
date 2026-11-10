import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {createPocketIcInstance} from '../../../ash/src/pocketic';

export const owner = Principal.fromUint8Array(Uint8Array.of(10, 1));
export const day = 86_400_000;
const artifacts = new Map();
export const buildDirectory = process.env.TAKT_BUILD_DIR
  ? pathToFileURL(resolve(process.env.TAKT_BUILD_DIR) + '/')
  : new URL('../build/', import.meta.url);
export async function artifact(name) {
  if (!artifacts.has(name)) {
    const definitions = await import(new URL(`${name}.idl.mjs`, buildDirectory));
    artifacts.set(name, {definitions, wasm: gzipSync(await readFile(new URL(`${name}.wasm`, buildDirectory)))});
  }
  return artifacts.get(name);
}
export async function install(pic, name, args = [], canisterOptions = {}) {
  const {definitions, wasm} = await artifact(name);
  const canisterId = await pic.createCanister(canisterOptions);
  await pic.installCode({canisterId, wasm, arg: IDL.encode(definitions.init({IDL}), args)});
  const actor = pic.createActor.length === 2
    ? pic.createActor(definitions.idlFactory, canisterId)
    : pic.createActor({canisterId, idlFactory: definitions.idlFactory});
  actor.setPrincipal(owner);
  return {name, args, canisterId, actor};
}
export async function upgrade(pic, fixture) {
  const {definitions, wasm} = await artifact(fixture.name);
  await pic.upgradeCanister({canisterId: fixture.canisterId, wasm,
    arg: IDL.encode(definitions.init({IDL}), fixture.args),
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
    const session = await createPocketIcInstance(options);
    try {await body(session.pic)} finally {await session.shutdown()}
  }, timeoutMillis);
}
