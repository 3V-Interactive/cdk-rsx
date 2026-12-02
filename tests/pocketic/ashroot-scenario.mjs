import assert from 'node:assert/strict';

const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;

export async function populateMixedTables(call, count = 32) {
  await call('seed', count);
  const before = await call('snapshot');
  for (const table of ['people', 'cars', 'passes', 'locks']) assert.equal(before[table].length, count);
  return before;
}

export async function seed({baseline, call, expectedRejection}) {
  const before = await populateMixedTables((method, ...args) => call(baseline, method, ...args),
    expectedRejection ? 128 : 32);
  assert.equal(await call(baseline, 'version'), 1n);
  return {before};
}

export async function verify({baseline, current, previous, call, step, state}) {
  const base = (method, ...args) => call(baseline, method, ...args);
  const next = (method, ...args) => call(current, method, ...args);
  if (step === 1) {
    assert.equal(await base('version'), 2n);
    const {before} = state;
    const ages = before.people.map(([id, person]) => [person.a, id]);
    ages.sort(([a, aId], [b, bId]) => compare(a, b) || compare(aId, bId));
    const reindexed = await base('snapshot');
    assert.deepEqual({...reindexed}, {...before, ages});
    assert.deepEqual(await next('snapshot'), reindexed);

    const added = {a: 30n, b: 2n, score: 140n, name: 33n};
    assert.equal((await next('insert', 0, 33n, added)).code, 0);
    const beforeRecode = await next('snapshot');
    assert.deepEqual(beforeRecode.people.slice(0, -1), before.people);
    const [addedId, addedRow] = beforeRecode.people.at(-1);
    assert.deepEqual([addedId, {...addedRow}], [33n, added]);
    assert.ok(beforeRecode.ages.some(([age, id]) => age === added.a && id === addedId));
    state.beforeRecode = beforeRecode;
    return 'V2 Reindex preserved the original rows and indexes and maintained the new age index on insert';
  }
  assert.equal(step, 2);
  assert.equal(await base('version'), 3n);
  const {beforeRecode} = state;
  const recoded = await base('snapshot');
  const cars = beforeRecode.cars.map(([id, row]) => [id, {...row, a: 1n, b: row.a}]);
  const scores = beforeRecode.scores.map(([score, id]) => [score / 10n, id]);
  scores.sort(([a, aId], [b, bId]) => compare(b, a) || compare(aId, bId));
  assert.deepEqual({...recoded, cars: recoded.cars.map(([id, row]) => [id, {...row}])},
    {...beforeRecode, cars, scores, locks: [], countries: [], lock_passes: [], pass_owners: []});
  assert.deepEqual(await call(previous, 'snapshot'), recoded);
  assert.deepEqual(await next('snapshot'), recoded);
  const {code, deleted, nullified} = await next('remove_effects', 0, 1n, 10_000, 100_000, 4_000_000);
  assert.deepEqual([code, deleted, nullified], [0, 1n, 1n]);
  const after = await next('snapshot');
  assert.deepEqual(after.people, recoded.people.slice(1));
  assert.deepEqual({...after.cars[0][1]}, {...recoded.cars[0][1], a: 0n, b: 0n});
  assert.deepEqual(after.cars.slice(1), recoded.cars.slice(1));
  assert.deepEqual(after.car_owners, recoded.car_owners.slice(1));
  assert.deepEqual(after.passes, recoded.passes);
  return 'V3 Recode preserved the V2 insert and all clients agreed on the converted rows, indexes, and SetNull relationship';
}

export async function rollback({baseline, call, state}) {
  assert.equal(await call(baseline, 'version'), 1n);
  assert.deepEqual(await call(baseline, 'snapshot'), state.before);
  const fresh = BigInt(state.before.people.length + 1);
  const added = {a: 30n, b: 2n, score: 140n, name: fresh};
  assert.equal((await call(baseline, 'insert', 0, fresh, added)).code, 0);
  const after = await call(baseline, 'snapshot');
  assert.deepEqual(after.people.slice(0, -1), state.before.people);
  const [id, row] = after.people.at(-1);
  assert.deepEqual([id, {...row}], [fresh, added]);
  return 'Rejected migration preserved every original row and index and accepted a fresh write';
}
