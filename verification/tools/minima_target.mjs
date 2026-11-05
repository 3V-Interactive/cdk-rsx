// Raw fixture bytes are separate from application protocol encoding.
import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createSession} from '../../tests/pocketic/session.mjs';
const [binary, wasmFile, stateDirectory, mode, output] = process.argv.slice(2);
assert.ok(binary && wasmFile && stateDirectory && output);
assert.ok(['baseline', 'fixed'].includes(mode));
const wasm = await readFile(wasmFile);
const expected = mode === 'baseline' ? 29 : 31;
const direct = await WebAssembly.instantiate(wasm, {ic0: {
  msg_reply_data_append() {}, msg_reply() {}, msg_arg_data_size() {return 0},
  msg_arg_data_copy() {}, performance_counter() {return 0n},
}});
assert.equal(direct.instance.exports.report(), expected);
const session = await createSession({binary, stateDirectory, subnets: 1});
try {
  const {pic} = session;
  const canisterId = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId, wasm, arg: new Uint8Array()});
  const response = new Uint8Array(await pic.queryCall({canisterId, method: 'check', arg: new Uint8Array()}));
  assert.deepEqual([...response], [32, expected]);
  const work = [];
  for (const count of [0, 1, 1024, 4096]) {
    const input = new Uint8Array(4); new DataView(input.buffer).setUint32(0, count, true);
    const bytes = new Uint8Array(await pic.queryCall({canisterId, method: 'work', arg: input}));
    assert.equal(bytes.length, 16);
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const instructions = view.getBigUint64(0, true), completed = view.getBigUint64(8, true);
    assert.equal(completed, BigInt(count));
    work.push({count, instructions: instructions.toString(), completed: completed.toString()});
  }
  await writeFile(output, JSON.stringify({mode, directWasm: true, pocketIc: true,
    response: [...response], work}, null, 2) + '\n');
} catch (error) {
  console.error(session.diagnostics());
  throw error;
} finally {
  try {await session.pic.tearDown()} finally {await session.shutdown()}
}
