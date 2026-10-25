import assert from 'node:assert/strict';
import {mkdtemp, readFile, writeFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join, relative, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {spawnSync} from 'node:child_process';
import {test} from 'bun:test';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {compiler} from '../../../../checks/support/compiler.mjs';
import {install, owner, until, upgrade, withPocketIc} from '../../../../checks/support/harness.mjs';

const check = withPocketIc(test, undefined, 180_000);

check('participant telemetry is opt-in, authorized and independent of business results', async pic => {
  const directory = await mkdtemp(join(tmpdir(), 'takt-participant-telemetry-'));
  try {
    const endpointPath = relative(directory, resolve('examples/reactor/fourcans/Endpoints')).replaceAll('\\', '/');
    const wirePath = relative(directory, resolve('examples/reactor/fourcans/wire')).replaceAll('\\', '/');
    const stem = join(directory, 'Client');
    await writeFile(stem + '.mo', `import Reactor "mo:n-reactor";
import Principal "mo:core/Principal";
import Runtime "mo:core/Runtime";
import Endpoints ${JSON.stringify(endpointPath)};
import Wire ${JSON.stringify(wirePath)};
persistent actor class Client() = self {
  let memory = Reactor.newMemory(Reactor.DEFAULT_SETTINGS);
  transient let reactor = Reactor.Reactor<system>(memory, Principal.fromActor(self), Endpoints.READER_VERSION);
  public func addPeer(peer : Principal) : async () {reactor.addPeer<system>(peer)};
  public shared ({caller}) func dispatch(peer : Principal, input : Endpoints.Input) : async Nat {
    let #ok(address) = reactor.request<system, Endpoints.Input, Endpoints.Output>(peer, #Interactive,
      reactor.origin(caller, to_candid(input.metadata)), Endpoints.dispatch, input) else Runtime.trap("Request rejected"); address.id
  };
  public shared ({caller}) func observe(peer : Principal) : async Nat {
    let #ok(address) = reactor.request<system, Wire.ObserveInput, Wire.ObserveOutput>(peer, #Interactive,
      reactor.origin(caller, "observe"), Endpoints.observe, {run = 1; job = 1; slot = 0}) else Runtime.trap("Request rejected"); address.id
  };
  public query func result(id : Nat) : async ?Blob {
    switch (reactor.result({canister = Principal.fromActor(self); id})) {case (?#Reply(bytes)) ?bytes; case _ null}
  };
  public func takeDispatch(id : Nat) : async ?Endpoints.Output {
    switch (reactor.takeResult<system>({canister = Principal.fromActor(self); id})) {
      case (?#Reply(bytes)) Endpoints.dispatch.output.decode(bytes); case _ null
    }
  };
  public func takeObservation(id : Nat) : async ?Wire.ObserveOutput {
    switch (reactor.takeResult<system>({canister = Principal.fromActor(self); id})) {
      case (?#Reply(bytes)) Endpoints.observe.output.decode(bytes); case _ null
    }
  };
  public shared ({caller}) func reactor_receive(batch : Reactor.Batch) : async Reactor.Acknowledgement {reactor.receive<system>(caller, batch)};
};
`);
    const {bin, packages} = compiler();
    const compiled = spawnSync(bin, [...packages, '--idl', '-o', stem + '.wasm', stem + '.mo'], {encoding: 'utf8'});
    assert.equal(compiled.status, 0, compiled.stderr);
    const bound = spawnSync('didc', ['bind', '-t', 'js', stem + '.did'], {encoding: 'utf8'});
    assert.equal(bound.status, 0, bound.stderr);
    await writeFile(stem + '.idl.mjs', bound.stdout);
    const {idlFactory} = await import(pathToFileURL(stem + '.idl.mjs').href);
    const canisterId = await pic.createCanister();
    await pic.installCode({canisterId, wasm: await readFile(stem + '.wasm'), arg: IDL.encode([], [])});
    const client = pic.createActor.length === 2 ? pic.createActor(idlFactory, canisterId) : pic.createActor({canisterId, idlFactory});
    client.setPrincipal(owner);
    const cell = await install(pic, 'reactor_cell', [owner, 64n, 1_000_000_000n, 512n, 1_900_000n, 40n]);
    await client.addPeer(cell.canisterId);
    assert.equal(await cell.actor.addPeer(canisterId), true);
    const read = async (method, id) => {
      await until(pic, async () => (await client.result(id)).length === 1);
      return (await client[method](id))[0];
    };
    const observe = async () => read('takeObservation', await client.observe(cell.canisterId));
    const dispatch = async input => read('takeDispatch', await client.dispatch(cell.canisterId, input));
    const now = BigInt(await pic.getTime()) * 1_000_000n;
    const command = {kind: {Audit: null}, run: 1n, job: 1n, units: 3n, topic: new Uint8Array(),
      metadata: {memo: [Uint8Array.of(1)], created_at_time: [now], expireAt: [now + 3_600_000_000_000n]}};
    const first = await dispatch(command);
    assert.ok('Ok' in first.result);
    assert.deepEqual(first.metrics, [], 'Participant telemetry is disabled by default');
    const before = await observe();
    assert.deepEqual(before.metrics, []);
    assert.equal(before.total, 3n);

    cell.actor.setPrincipal(Principal.anonymous());
    assert.equal(await cell.actor.setEndpointTelemetry(true), false);
    cell.actor.setPrincipal(owner);
    assert.deepEqual((await observe()).metrics, [], 'An unauthorized caller cannot enable telemetry');
    assert.equal(await cell.actor.setEndpointTelemetry(true), true);
    const measured = await observe();
    assert.equal(measured.metrics.length, 1);
    assert.ok(measured.metrics[0].instructions > 0n);
    assert.deepEqual({...measured, metrics: []}, before, 'Telemetry must not alter selector results');
    const repeated = await dispatch(command);
    assert.equal(repeated.metrics.length, 1);
    assert.deepEqual({...repeated, metrics: []}, first, 'Duplicate dispatch preserves the original block result');
    assert.equal((await cell.actor.state()).counts.audit, 1n);
    await dispatch({...command, job: 2n, metadata: {...command.metadata, memo: [Uint8Array.of(2)]}});
    assert.equal((await cell.actor.state()).counts.audit, 2n, 'Measured requests still execute business dispatch');
    await upgrade(pic, cell);
    assert.equal((await observe()).metrics.length, 1, 'The explicit participant setting survives upgrade');
    assert.equal(await cell.actor.setEndpointTelemetry(false), true);
    assert.deepEqual((await observe()).metrics, []);
  } finally {await rm(directory, {recursive: true, force: true})}
});
