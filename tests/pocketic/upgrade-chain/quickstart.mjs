import assert from 'node:assert/strict';
import {clients, progress} from './shared.mjs';

const initial = 7;

export function args() {
  return [initial];
}

export async function seed({baseline, call}) {
  assert.equal(await call(baseline, 'count'), initial);
  const state = {value: initial, writes: 0};
  for (let by = 1; by <= 32; by++) {
    assert.equal(await call(baseline, 'increment', by), true);
    state.value += by;
    state.writes++;
  }
  assert.equal(await call(baseline, 'increment', 0), false);
  assert.equal(await call(baseline, 'increment', 0xffff_ffff), false);
  assert.equal(await call(baseline, 'count'), state.value);
  return state;
}

export async function verify(ctx) {
  const {baseline, current, state, call} = ctx;
  const images = clients(ctx);
  await check(ctx);
  const retained = state.writes;
  for (const [image, by] of [[current, 2], [baseline, 3]]) {
    assert.equal(await call(image, 'increment', by), true);
    state.value += by;
    state.writes++;
    for (const reader of images) assert.equal(await call(reader, 'count'), state.value);
  }
  return progress(retained, state.writes - retained, images);
}

export async function check(ctx) {
  for (const image of clients(ctx)) assert.equal(await ctx.call(image, 'count'), ctx.state.value);
}

export async function rollback({current, call, state}) {
  assert.equal(await call(current, 'count'), state.value);
  assert.equal(await call(current, 'increment', 7), true);
  assert.equal(await call(current, 'count'), state.value + 7);
  return 'Rejected KEEP retained the populated counter and accepted a fresh write';
}
