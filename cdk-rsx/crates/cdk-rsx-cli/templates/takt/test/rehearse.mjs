import assert from 'node:assert/strict';
import {Principal} from '@icp-sdk/core/principal';

const visitor = Principal.anonymous();
const cases = [
  [{expected_guests: 40, hours: 2, plan_submitted: false}, false, false],
  [{expected_guests: 41, hours: 8, plan_submitted: false}, false, true],
  [{expected_guests: 100, hours: 9, plan_submitted: true}, true, false],
  [{expected_guests: 250, hours: 12, plan_submitted: false}, true, true],
];

async function submit(call, image, application) {
  const {ok: id} = await call(image, 'submit', application);
  assert.equal(typeof id, 'bigint');
  return id;
}

async function checkDecision(callAs, image, id, expected) {
  const result = await callAs(visitor, image, 'decision', id);
  assert.deepEqual({...result?.some}, expected);
}

export async function seed({baseline, call, callAs}) {
  await assert.rejects(callAs(visitor, baseline, 'submit', cases[0][0]), /controller required/);
  const refused = await call(baseline, 'submit', {...cases[0][0], hours: 0});
  assert.equal(refused.err?.tag, 'InvalidApplication');
  assert.equal(await callAs(visitor, baseline, 'decision', 1_000_000n), null);

  const retained = new Map();
  for (let i = 0; i < 24; i++) {
    const [application, requires_staffing, requires_plan] = cases[i % cases.length];
    const id = await submit(call, baseline, application);
    assert.ok(!retained.has(id));
    const expected = {definition: 1, requires_staffing, requires_plan};
    await checkDecision(callAs, baseline, id, expected);
    retained.set(id, expected);
  }
  return retained;
}

export async function verify({baseline, current, state, call, callAs}) {
  for (const [id, expected] of state) {
    await checkDecision(callAs, baseline, id, expected);
    await checkDecision(callAs, current, id, expected);
  }
  const [application, requires_staffing, requires_plan] = cases[3];
  const id = await submit(call, current, application);
  assert.ok(!state.has(id));
  await checkDecision(callAs, baseline, id, {definition: 1, requires_staffing, requires_plan});
  return `Checked ${state.size} retained permit decisions and a new submission`;
}
