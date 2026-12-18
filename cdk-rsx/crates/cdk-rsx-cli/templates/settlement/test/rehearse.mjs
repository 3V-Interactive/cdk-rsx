import assert from 'node:assert/strict';
import {writeFile} from 'node:fs/promises';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';

const visitor = Principal.anonymous();
const order = 7n;
const amount = 37n;
const empty = [0n, 0n, 0n];
export const spender = Principal.selfAuthenticating(Uint8Array.of(2));
export const deadline = async pic => (BigInt(await pic.getTime()) + 60_000n) * 1_000_000n;

// Only this IC management request uses Candid. Peer calls use Wire.
async function assertImage(pic, sender, canisterId, image) {
  const reply = await pic.updateCall({
    canisterId: Principal.managementCanister(), sender, method: 'canister_status',
    targetSubnetId: await pic.getCanisterSubnetId(canisterId),
    arg: IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: canisterId}]),
  });
  const [status] = IDL.decode([IDL.Record({module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))})], reply);
  assert.equal(Buffer.from(status.module_hash[0]).toString('hex'), image.wasmSha256);
}

// The CLI installs the desk. Use the same verified image for the second
// principal. Every application call goes through its generated Wire codec.
export async function install({pic, sender, baseline}) {
  const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  await pic.installCode({
    canisterId, sender, wasm: baseline.wasm, arg: baseline.constructor.encode([null]),
  });
  await assertImage(pic, sender, canisterId, baseline);
  return canisterId;
}

export function client(pic, canisterId, image, sender) {
  return async (name, ...args) => {
    const method = image.wire[name];
    const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(args)};
    const reply = await (method.mode === 'update' ? pic.updateCall(request) : pic.queryCall(request));
    return method.decodeResponse(reply);
  };
}

export async function waitFor(pic, desk, field) {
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
  const draw = client(pic, deskId, baseline, spender);
  const expires = await deadline(pic);
  await assert.rejects(guest('configure', vaultId.toUint8Array(), false, false, spender.toUint8Array()), /controller required/);
  assert.equal(await desk('configure', vaultId.toUint8Array(), false, false, spender.toUint8Array()), true);
  assert.equal(await vault('configure', deskId.toUint8Array(), true, withhold, spender.toUint8Array()), true);
  assert.equal(await desk('configure', vaultId.toUint8Array(), true, false, spender.toUint8Array()), false);
  await assert.rejects(guest('submit', order, amount, expires), /controller required/);
  assert.deepEqual(await vault('credit', order, amount, expires), empty);
  assert.equal((await vault('account')).credited, 0n);
  assert.equal(await desk('submit', order, 101n, expires), false);
  assert.equal(await desk('submit', 0n, amount, expires), false);
  assert.equal((await desk('account')).available, 100n);
  assert.equal(await desk('withdraw', 1n), false);
  assert.equal(await desk('submit', order, amount, 1n), false);
  assert.equal(await desk('submit', order, amount, expires), true);
  assert.equal(await desk('submit', order, amount, expires), false);
  const checkpoints = [];
  async function observe(step, account, retry = '') {
    const peer = await vault('account');
    conserved(account, peer);
    checkpoints.push({
      step, execution: String(account.execution.some), retry,
      order: Number(account.order), available: Number(account.available),
      held: Number(account.held), settled: Number(account.settled), credited: Number(peer.credited),
      blocked: account.blocked, attempts: account.attempts, succeeded: account.succeeded,
    });
  }
  if (withhold) {
    const before = await waitFor(pic, desk, 'blocked');
    await observe('Blocked', before);
    assert.equal(before.held, amount);
    assert.equal(before.attempts, 1);
    await assert.rejects(guest('reconcile'), /controller required/);
    assert.equal(await draw('withdraw', 64n), false);
    assert.equal(await desk('submit', order + 1n, 1n, expires), false);
    // Paused work must survive a rejected KEEP, including the saved payment.
    await assert.rejects(pic.upgradeCanister({
      canisterId: deskId, sender, wasm: baseline.wasm, arg: baseline.constructor.encode([null]),
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
    }), /shutdown requires drained/);
    await assertImage(pic, sender, deskId, baseline);
    assert.deepEqual(await desk('account'), before);
    await pic.advanceTime(61_000);
    const retry = await desk('retry');
    assert.equal(retry.tag, 'Unsafe');
    const denied = await desk('account');
    assert.deepEqual(denied, before);
    await observe('Denied', denied, retry.tag);
    assert.equal(await desk('reconcile'), true);
  }
  const paid = await waitFor(pic, desk, 'succeeded');
  assert.equal(paid.held, 0n);
  assert.equal(paid.settled, amount);
  await observe('Paid', paid);
  assert.equal(await desk('reconcile'), false);
  assert.equal(await desk('submit', order, amount, await deadline(pic)), false);

  // Local fault injection only. Replay an authenticated delivery at the vault
  // with PocketIC's sender override, independently of Takt's retry policy.
  const replay = client(pic, vaultId, baseline, deskId);
  assert.deepEqual(await replay('credit', order, amount, expires), [order, amount, expires]);
  assert.deepEqual(await replay('credit', order, amount + 1n, expires), empty);
  assert.deepEqual(await replay('credit', order, amount, expires + 1n), empty);
  assert.deepEqual(await replay('credit', order - 1n, amount, expires), empty);
  assert.deepEqual(await replay('credit', order + 1n, amount, 1n), empty);
  conserved(await desk('account'), await vault('account'));
  if (withhold && process.env.CDK_RSX_OBSERVATIONS) {
    await writeFile(process.env.CDK_RSX_OBSERVATIONS, JSON.stringify({
      workflow: 'escrow.payout', version: 1, execution: String(paid.execution.some), checkpoints,
    }), {flag: 'wx'});
  }
  return {vaultId, paid, expires};
}

export async function seed(ctx) {
  await exercise(ctx, await install(ctx), false);
  return exercise(ctx, ctx.canisterId, true);
}

export async function verify({pic, sender, baseline, current, state, call, canisterId}) {
  const {vaultId, paid, expires} = state;
  await pic.upgradeCanister({
    canisterId: vaultId, sender, wasm: current.wasm, arg: current.constructor.encode([null]),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
  });
  await assertImage(pic, sender, vaultId, current);
  for (const image of [baseline, current]) {
    const desk = await call(image, 'account');
    assert.deepEqual(desk, paid);
    const vault = client(pic, vaultId, image, sender);
    conserved(desk, await vault('account'));
    const replay = client(pic, vaultId, image, canisterId);
    assert.deepEqual(await replay('credit', order, amount, expires), [order, amount, expires]);
    assert.equal((await vault('account')).credited, amount);
    assert.equal(await call(image, 'submit', order, amount, expires), false);
  }
  // The original client starts a second order. While its receipt is uncertain
  // a different principal can withdraw exactly the remaining free funds.
  const second = await deadline(pic);
  const desk = client(pic, canisterId, baseline, sender);
  const vault = client(pic, vaultId, baseline, sender);
  const draw = client(pic, canisterId, baseline, spender);
  assert.equal(await desk('submit', order + 1n, 26n, second), true);
  const blocked = await waitFor(pic, desk, 'blocked');
  assert.equal(blocked.held, 26n);
  assert.equal(blocked.settled, 37n);
  assert.equal(await draw('withdraw', 38n), false);
  assert.equal(await draw('withdraw', 37n), true);
  assert.equal(await draw('withdraw', 37n), false);
  assert.equal(await desk('reconcile'), true);
  const final = await waitFor(pic, desk, 'succeeded');
  assert.deepEqual([final.available, final.held, final.withdrawn, final.settled], [0n, 0n, 37n, 63n]);
  const replay = client(pic, vaultId, baseline, canisterId);
  assert.deepEqual(await replay('credit', order, amount, expires), empty);
  assert.deepEqual(await replay('credit', order, amount, second), empty);
  assert.deepEqual(await replay('credit', order + 1n, 26n, second), [order + 1n, 26n, second]);
  assert.equal((await vault('account')).credited, 63n);
  return 'Two settlements and one withdrawal conserved 100 units across rejected and drained KEEP';
}
