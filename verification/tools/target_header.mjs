// Exact raw bytes are a verification-fixture result, not an application codec.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createSession} from '../../tests/pocketic/session.mjs';

const [binary, wasmFile, stateDirectory] = process.argv.slice(2);
assert.ok(binary && wasmFile && stateDirectory);
console.log('Creating isolated PocketIC instance');
const session = await createSession({binary, stateDirectory, subnets: 1});
try {
  const {pic} = session;
  console.log('Creating witness canister');
  const canisterId = await pic.createCanister({cycles: 100_000_000_000_000n});
  console.log('Installing compiled wasm32 witness');
  await pic.installCode({canisterId, wasm: await readFile(wasmFile), arg: new Uint8Array()});
  console.log('Executing production Pool validator');
  const response = new Uint8Array(await pic.queryCall({canisterId, method: 'check', arg: new Uint8Array()}));
  assert.deepEqual([...response], [32, 1, 1, 0, 1, 1]);
  console.log(JSON.stringify({status: 'EXECUTED_WASM32_HEADER_WITNESS', response: [...response]}));
} catch (error) {
  console.error(session.diagnostics());
  throw error;
} finally {
  try {await session.pic.tearDown()} finally {await session.shutdown()}
}
