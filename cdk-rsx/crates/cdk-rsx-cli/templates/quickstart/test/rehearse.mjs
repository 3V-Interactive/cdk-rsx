import assert from 'node:assert/strict';
import {Principal} from '@icp-sdk/core/principal';

const initial = 7;
const visitor = Principal.anonymous();

export function args() {
  return [initial];
}

export async function seed({baseline, call, callAs}) {
  assert.equal(await callAs(visitor, baseline, 'count'), initial);
  let expected = initial;
  for (let by = 1; by <= 16; by++) {
    assert.equal(await call(baseline, 'increment', by), true);
    expected += by;
  }
  await assert.rejects(callAs(visitor, baseline, 'increment', 1), /controller required/);
  assert.equal(await call(baseline, 'increment', 0), false);
  assert.equal(await call(baseline, 'increment', 0xffff_ffff), false);
  assert.equal(await callAs(visitor, baseline, 'count'), expected);
  return expected;
}

export async function verify({baseline, current, state, call, callAs}) {
  assert.equal(await callAs(visitor, baseline, 'count'), state);
  assert.equal(await call(current, 'increment', 2), true);
  assert.equal(await callAs(visitor, current, 'count'), state + 2);
  return `KEEP retained ${state} after 16 increments and checked refusals. A fresh write stored ${state + 2}.`;
}
