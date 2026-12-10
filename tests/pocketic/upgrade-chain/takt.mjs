import assert from 'node:assert/strict';
import {clients, progress} from './shared.mjs';

const cases = [
  [{expected_guests: 40, hours: 2, plan_submitted: false}, false, false],
  [{expected_guests: 41, hours: 8, plan_submitted: false}, false, true],
  [{expected_guests: 100, hours: 9, plan_submitted: true}, true, false],
  [{expected_guests: 250, hours: 12, plan_submitted: false}, true, true],
];

async function submit(call, image, records) {
  assert.ok(records.size < 128, 'the frozen Takt fixture has a 128-result retention limit');
  const [request, requires_staffing, requires_plan] = cases[records.size % cases.length];
  const {ok: id} = await call(image, 'submit', request);
  assert.equal(typeof id, 'bigint');
  assert.ok(!records.has(id), 'Takt must not reuse a retained execution ID');
  records.set(id, {definition: 1, requires_staffing, requires_plan});
}

async function checkDecisions(call, images, records) {
  for (const image of images) {
    assert.equal(await call(image, 'decision', 1_000_000n), null);
    for (const [id, decision] of records) {
      const actual = await call(image, 'decision', id);
      assert.deepEqual({...actual?.some}, decision);
    }
  }
}

export async function seed({baseline, call}) {
  const refused = await call(baseline, 'submit', {...cases[0][0], hours: 0});
  assert.equal(refused.err?.tag, 'InvalidApplication');
  const records = new Map();
  for (let i = 0; i < 24; i++) await submit(call, baseline, records);
  await checkDecisions(call, [baseline], records);
  return records;
}

export async function verify(ctx) {
  const {baseline, current, state, call} = ctx;
  const images = clients(ctx);
  await check(ctx);
  const retained = state.size;
  for (const writer of [current, baseline]) await submit(call, writer, state);
  await checkDecisions(call, images, state);
  return progress(retained, state.size - retained, images);
}

export async function check(ctx) {
  await checkDecisions(ctx.call, clients(ctx), ctx.state);
}

export async function rollback({current, state, call}) {
  await checkDecisions(call, [current], state);
  await submit(call, current, state);
  await checkDecisions(call, [current], state);
  return 'Rejected KEEP retained every prior permit decision and accepted a new execution';
}
