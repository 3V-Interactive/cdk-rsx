import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {gzipSync} from 'node:zlib';
import {test, after} from 'node:test';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from '../session.mjs';
import {createWireActor, encodeWireInit} from '../wire-client.mjs';
import {verifyBuild} from '../verify-build.mjs';

const [stem, binary] = process.argv.slice(2);
const {manifest} = await verifyBuild(`${stem}.manifest.json`);
assert.equal(manifest.package, 'rrt-callback-probe-canister');
const iface = JSON.parse(await readFile(`${stem}.wire.json`, 'utf8'));
const wasm = gzipSync(await readFile(`${stem}.wasm`));
const arg = encodeWireInit(iface, []);
const {pic, shutdown} = await createSession({binary, subnets: 1});
after(shutdown);

// Reactor waits this long before pumping again after a discarded wake.
const lostWakeRetry = 60_000;
const failedLog = /^\[cdk-rsx-timers\] timer failed \(code 5\): .*intentional Reactor pump trap/;
const logsRequest = IDL.Record({canister_id: IDL.Principal});
const logsResponse = IDL.Record({canister_log_records: IDL.Vec(IDL.Record({
  idx: IDL.Nat64, timestamp_nanos: IDL.Nat64, content: IDL.Vec(IDL.Nat8),
}))});

async function install() {
  const id = await pic.createCanister({cycles: 100_000_000_000_000});
  await pic.installCode({canisterId: id, wasm, arg});
  return {id, actor: createWireActor({pic, canisterId: id, interface: iface})};
}

async function pair() {
  const sender = await install(), peer = await install();
  await sender.actor.add_peer(peer.id);
  await peer.actor.add_peer(sender.id);
  return {sender, peer};
}

async function ticks(rounds = 20) {
  for (let round = 0; round < rounds; round++) await pic.tick();
}

async function advance(millis, rounds = 20) {
  await pic.advanceTime(millis + 1);
  await ticks(rounds);
}

async function failures(id) {
  const reply = await pic.client.queryCall({
    canisterId: Principal.managementCanister(), sender: Principal.anonymous(),
    effectivePrincipal: {canisterId: id}, method: 'fetch_canister_logs',
    payload: new Uint8Array(IDL.encode([logsRequest], [{canister_id: id}])),
  });
  return IDL.decode([logsResponse], reply.body)[0].canister_log_records
    .map(row => new TextDecoder().decode(row.content))
    .filter(line => failedLog.test(line)).length;
}

const deliveries = async cell => (await cell.actor.state()).deliveries;
const outgoing = async cell => (await cell.actor.state()).outgoing;

async function deliverOne({sender, peer}) {
  await sender.actor.send(Uint8Array.of(1));
  await ticks();
  assert.equal(await deliveries(peer), 1n);
  assert.equal(await outgoing(sender), 0n);
}

test('a trapped pump retries after the delay and delivers the saved frame', async () => {
  const cells = await pair(), {sender, peer} = cells;
  await deliverOne(cells);

  await sender.actor.pump_fault(true);
  await sender.actor.send(Uint8Array.of(2));
  await ticks();
  assert.equal(await failures(sender.id), 1);
  assert.equal(await outgoing(sender), 1n);
  assert.equal(await deliveries(peer), 1n);

  // A pump that keeps trapping runs once per delay, not every round.
  await advance(lostWakeRetry);
  assert.equal(await failures(sender.id), 2);
  assert.equal(await deliveries(peer), 1n);

  await sender.actor.pump_fault(false);
  await ticks();
  assert.equal(await deliveries(peer), 1n);
  await advance(lostWakeRetry);
  assert.equal(await failures(sender.id), 2);
  assert.equal(await outgoing(sender), 0n);
  assert.equal(await deliveries(peer), 2n);
  assert.deepEqual((await peer.actor.state()).delivered, Uint8Array.of(1, 2));

  await sender.actor.send(Uint8Array.of(3));
  await ticks();
  assert.equal(await deliveries(peer), 3n);
});
