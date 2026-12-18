import assert from 'node:assert/strict';
import {Principal} from '@icp-sdk/core/principal';

const visitor = Principal.anonymous();
const order = 7n;
const amount = 37n;
const empty = [0n, 0n];

// The CLI installs the desk. Use the same verified image for the second
// principal. Every application call goes through its generated Wire codec.
async function install({pic, sender, baseline}) {
  const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  await pic.installCode({
    canisterId, sender, wasm: baseline.wasm, arg: baseline.constructor.encode([null]),
  });
  return canisterId;
}

function client(pic, canisterId, image, sender) {
  return async (name, ...args) => {
    const method = image.wire[name];
    const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(args)};
    const reply = await (method.mode === 'update' ? pic.updateCall(request) : pic.queryCall(request));
    return method.decodeResponse(reply);
  };
}

async function waitFor(pic, desk, field) {
  for (let i = 0; i < 30; i++) {
    await pic.tick(2);
    const account = await desk('account');
    if (account[field]) return account;
  }
  assert.fail(`workflow never reached ${field}`);
}

function conserved(desk, vault) {
  assert.equal(desk.order, order);
  assert.equal(vault.order, order);
  assert.equal(desk.available, 63n);
  assert.equal(desk.held + desk.settled + desk.available, 100n);
  assert.equal(vault.credited, amount);
  assert.ok(desk.settled <= vault.credited && vault.credited <= desk.settled + desk.held);
}

async function exercise(ctx, deskId, withhold) {
  const {pic, sender, baseline} = ctx;
  const vaultId = await install(ctx);
  const desk = client(pic, deskId, baseline, sender);
  const vault = client(pic, vaultId, baseline, sender);
  const guest = client(pic, deskId, baseline, visitor);
  await assert.rejects(guest('configure', vaultId.toUint8Array(), false, false), /controller required/);
  assert.equal(await desk('configure', vaultId.toUint8Array(), false, false), true);
  assert.equal(await vault('configure', deskId.toUint8Array(), true, withhold), true);
  assert.equal(await desk('configure', vaultId.toUint8Array(), true, false), false);
  await assert.rejects(guest('submit', order, amount), /controller required/);
  assert.deepEqual(await vault('credit', order, amount), empty);
  assert.equal((await vault('account')).credited, 0n);
  assert.equal(await desk('submit', order, 101n), false);
  assert.equal(await desk('submit', 0n, amount), false);
  assert.equal((await desk('account')).available, 100n);
  assert.equal(await desk('submit', order, amount), true);
  assert.equal(await desk('submit', order, amount), false);
  if (withhold) {
    const before = await waitFor(pic, desk, 'blocked');
    conserved(before, await vault('account'));
    assert.equal(before.held, amount);
    assert.equal(before.attempts, 1);
    await assert.rejects(guest('reconcile'), /controller required/);
    assert.equal((await desk('retry')).tag, 'Unsafe');
    assert.deepEqual(await desk('account'), before);
    assert.equal(await desk('reconcile'), true);
  }
  const paid = await waitFor(pic, desk, 'succeeded');
  assert.equal(paid.held, 0n);
  assert.equal(paid.settled, amount);
  conserved(paid, await vault('account'));
  assert.equal(await desk('reconcile'), false);
  assert.equal(await desk('submit', order + 1n, 1n), false);

  // Local fault injection only. Replay an authenticated delivery at the vault
  // with PocketIC's sender override, independently of Takt's retry policy.
  const replay = client(pic, vaultId, baseline, deskId);
  assert.deepEqual(await replay('credit', order, amount), [order, amount]);
  assert.deepEqual(await replay('credit', order, amount + 1n), empty);
  assert.deepEqual(await replay('credit', order + 1n, amount), empty);
  conserved(await desk('account'), await vault('account'));
  return {vaultId, paid};
}

export async function seed(ctx) {
  await exercise(ctx, await install(ctx), false);
  return exercise(ctx, ctx.canisterId, true);
}

export async function verify({pic, sender, baseline, current, state, call, canisterId}) {
  const {vaultId, paid} = state;
  await pic.upgradeCanister({
    canisterId: vaultId, sender, wasm: current.wasm, arg: current.constructor.encode([null]),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
  });
  for (const image of [baseline, current]) {
    const desk = await call(image, 'account');
    assert.deepEqual(desk, paid);
    const vault = client(pic, vaultId, image, sender);
    conserved(desk, await vault('account'));
    const replay = client(pic, vaultId, image, canisterId);
    assert.deepEqual(await replay('credit', order, amount), [order, amount]);
    assert.equal((await vault('account')).credited, amount);
    assert.equal(await call(image, 'submit', order, amount), false);
  }
  return 'Both roles retained the same single settlement and rejected conflicting use';
}
