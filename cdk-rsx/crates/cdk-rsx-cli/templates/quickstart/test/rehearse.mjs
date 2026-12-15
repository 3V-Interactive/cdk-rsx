import assert from 'node:assert/strict';
import {Principal} from '@icp-sdk/core/principal';

const initial = 7;
const visitor = Principal.anonymous();

export function args() {
  return [initial];
}

export async function seed({baseline, call, callAs, pic, canisterId, sender}) {
  assert.equal(await callAs(visitor, baseline, 'count'), initial);
  let expected = initial;
  for (let by = 1; by <= 16; by++) {
    assert.equal(await call(baseline, 'increment', by), true);
    expected += by;
  }
  await assert.rejects(callAs(visitor, baseline, 'increment', 1), /controller required/);

  // Use the controller and bypass client validation to exercise the installed decoder.
  const increment = baseline.wire.increment;
  const sendRaw = arg => pic.updateCall({canisterId, sender, method: increment.methodName, arg});
  const truncated = increment.encodeRequest([1]).slice(0, -1);
  await assert.rejects(sendRaw(truncated), /invalid or excessive evolving Wire arguments/);
  await assert.rejects(sendRaw(new Uint8Array(400 * 1024 + 1)), /raw request exceeds endpoint byte allowance/);
  assert.equal(await call(baseline, 'count'), expected);

  // A well-formed request can also receive a normal business refusal.
  assert.equal(await call(baseline, 'increment', 0), false);
  assert.equal(await call(baseline, 'increment', 0xffff_ffff), false);
  assert.equal(await callAs(visitor, baseline, 'count'), expected);
  return {count: expected};
}

export async function verify({baseline, current, state, call, callAs}) {
  const retained = state.count;
  assert.equal(await callAs(visitor, baseline, 'count'), retained);
  assert.equal(await call(current, 'increment', 2), true);
  state.count += 2;
  assert.equal(await callAs(visitor, current, 'count'), state.count);
  return `KEEP retained ${retained}. A fresh write stored ${state.count}.`;
}
