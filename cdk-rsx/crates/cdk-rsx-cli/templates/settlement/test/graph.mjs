import assert from 'node:assert/strict';
import {client, deadline, install, spender, waitFor} from './rehearse.mjs';

// Each label makes one generated desk update. The two canisters run the
// actual credit and receipt calls. Read both roles at the declared boundary.
export async function seed(ctx) {
  const {pic, canisterId, sender, baseline, call, callAs, observeGraph} = ctx;
  const vaultId = await install(ctx);
  const vault = client(pic, vaultId, baseline, sender);
  assert.equal(await vault('configure', canisterId.toUint8Array(), true, true, spender.toUint8Array()), true);
  const desk = (...args) => call(baseline, ...args);
  const first = await deadline(pic);
  const times = [0n, first, first + 1_000_000_000n];
  function expiry(ns) {
    const index = times.indexOf(ns);
    assert.ok(index >= 0, 'unrecognized receipt expiry');
    return index;
  }
  await observeGraph({
    actions: [
      [0,0,0,0], [1,7,37,0], [1,7,37,1], [1,8,26,2], [2,0,64,0], [2,0,37,0],
      [3,0,0,0], [3,0,0,0], [1,7,38,1], [1,8,26,2], [2,0,37,0], [3,0,0,0],
    ],
    async project() {
      const p = await desk('account');
      const v = await vault('account');
      return [p.available, p.held, p.settled, p.withdrawn, p.order, p.amount, expiry(p.expires),
              v.credited, v.order, v.amount, expiry(v.expires), p.blocked].map(Number);
    },
    async step([op, order, amount, expires]) {
      let ok;
      switch (op) {
        case 0:
          ok = await desk('configure', vaultId.toUint8Array(), false, false, spender.toUint8Array());
          break;
        case 1:
          ok = await desk('submit', BigInt(order), BigInt(amount), times[expires]);
          if (ok) await waitFor(pic, desk, 'blocked');
          break;
        case 2:
          ok = await callAs(spender, baseline, 'withdraw', BigInt(amount));
          break;
        case 3:
          ok = await desk('reconcile');
          if (ok) await waitFor(pic, desk, 'succeeded');
          break;
        default: assert.fail('unknown desk action');
      }
      return {kind: ok ? 'commit' : 'refusal', reply: [Number(ok)]};
    },
  });
}
