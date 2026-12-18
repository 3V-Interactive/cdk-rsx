import assert from 'node:assert/strict';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, untilTick} from '../session.mjs';
import {prepareProbe} from '../ic-probe.mjs';

const {wasm, wasmSha256, start, save} = await prepareProbe(import.meta.url);
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const management = Principal.managementCanister();
assert.equal(management.toText(), 'aaaaa-aa');
const url = 'https://example.invalid/';
const blob = IDL.Vec(IDL.Nat8);
const headers = IDL.Vec(IDL.Record({name: IDL.Text, value: IDL.Text}));
const response = IDL.Record({status: IDL.Nat, body: blob, headers});
const transform = IDL.Record({function: IDL.Func([IDL.Record({response, context: blob})], [response], ['query']),
  context: blob});
const request = IDL.Record({url: IDL.Text, max_response_bytes: IDL.Opt(IDL.Nat64),
  method: IDL.Variant({get: IDL.Null}), headers, transform: IDL.Opt(transform)});
const stop = IDL.Record({canister_id: IDL.Principal});
const session = await start();
const {pic} = session;
const observations = [];

async function run(cancel, trap, checkTransform = false) {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  const body201 = Uint8Array.of(23);
  const arg = IDL.encode([response], [{status: 201n, headers: [], body: body201}]);
  await pic.installCode({sender, canisterId, wasm, arg});
  const args = IDL.encode([request], [{url, max_response_bytes: [1024n], method: {get: null}, headers: [],
    transform: checkTransform ? [{function: [canisterId, 'transform'], context: new Uint8Array()}] : []}]);
  const phase = async () => {
    const {moduleHash, status} = await canisterStatus(pic, canisterId, sender);
    assert.equal(moduleHash, wasmSha256);
    return Object.keys(status)[0];
  };
  const ping = () => pic.updateCall({canisterId, sender, method: 'ping', arg: new Uint8Array()});
  await assert.rejects(pic.stopCanister({canisterId, sender: Principal.anonymous()}), /InvalidController/);
  assert.equal(await phase(), 'running');
  const sent = await pic.client.submitCall({canisterId, sender, method: 'send',
    payload: Uint8Array.of(Number(trap), ...args)});
  const pending = await untilTick(pic, 'pending HTTPS request', async () => {
    const calls = await pic.getPendingHttpsOutcalls();
    assert.ok(calls.length <= 1);
    return calls[0];
  });
  assert.equal(pending.url, url);
  assert.equal(pending.httpMethod, 'GET');
  assert.equal(Number(pending.maxResponseBytes), 1024);
  const waiter = await pic.client.submitCall({canisterId: management, sender,
    effectivePrincipal: {canisterId}, method: 'stop_canister',
    payload: IDL.encode([stop], [{canister_id: canisterId}])});
  await untilTick(pic, 'stopping', async () => (await phase()) === 'stopping');
  await assert.rejects(ping(), /CanisterStopping/);
  if (cancel) {
    await pic.startCanister({canisterId, sender});
    await assert.rejects(pic.client.awaitCall(waiter), /CanisterStoppingCancelled/);
  }
  const during = await phase();
  const body = Uint8Array.of(80, 81);
  await pic.mockPendingHttpsOutcall({requestId: pending.requestId, subnetId: pending.subnetId,
    response: {type: 'success', statusCode: 200, headers: [], body}});
  if (trap) {
    await assert.rejects(pic.client.awaitCall(sent), /callback-trap/);
  } else {
    const result = await pic.client.awaitCall(sent);
    const [reply] = IDL.decode([response], result.body);
    assert.equal(reply.status, checkTransform ? 201n : 200n);
    assert.deepEqual(reply.body, checkTransform ? body201 : body);
  }
  if (!cancel) await pic.client.awaitCall(waiter);
  const after = await phase();
  if (!cancel) {
    await assert.rejects(ping(), /CanisterStopped/);
    await pic.startCanister({canisterId, sender});
  }
  const bytes = await ping();
  assert.equal(bytes.length, 1);
  if (!checkTransform) observations.push({cancel, trap, during, after, marker: bytes[0]});
}

try {
  for (const cancel of [false, true]) for (const trap of [false, true]) await run(cancel, trap);
  // An extra transform control beyond the four stop projections.
  await run(true, false, true);
} finally {
  await session.shutdown();
}
await save({observations});
