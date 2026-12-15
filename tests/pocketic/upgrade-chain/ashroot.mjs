import assert from 'node:assert/strict';
import {clients, progress} from './shared.mjs';

const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;
const row = (a, b, score, name) => ({a, b, score, name});

// Derive the complete expected V1 snapshot from the fixture's public seed
// contract. Do not compare two snapshots that could both have lost a row.
function expected(groups) {
  const out = {people: [], cars: [], passes: [], locks: [], scores: [], names: [],
    countries: [], ages: [], car_owners: [], pass_owners: [], pass_cars: [], lock_passes: []};
  for (let id = 1n; id <= BigInt(groups); id++) {
    const car = 10_000n + id;
    const pass = 20_000n + id;
    const lock = 30_000n + id;
    const country = id % 7n;
    const score = id % 97n;
    out.people.push([id, row(20n + id % 70n, country, score, id)]);
    out.cars.push([car, row(id, 0n, id * 3n, car)]);
    out.passes.push([pass, row(id, car, id * 5n, pass)]);
    out.locks.push([lock, row(pass, 0n, id * 7n, lock)]);
    out.scores.push([score, id]);
    out.names.push([id, id]);
    out.countries.push([[country, score], id]);
    out.car_owners.push([id, car]);
    out.pass_owners.push([id, pass]);
    out.pass_cars.push([car, pass]);
    out.lock_passes.push([pass, lock]);
  }
  out.scores.sort(([a, x], [b, y]) => compare(b, a) || compare(x, y));
  out.countries.sort(([[a, b], x], [[c, d], y]) => compare(a, c) || compare(b, d) || compare(x, y));
  return out;
}

async function checkTables(call, images, groups) {
  const model = expected(groups);
  for (const image of images) {
    assert.equal(await call(image, 'version'), 1n, 'SDK upgrade must not change the app schema');
    const snapshot = {...await call(image, 'snapshot')};
    for (const table of ['people', 'cars', 'passes', 'locks']) {
      snapshot[table] = snapshot[table].map(([id, value]) => [id, {...value}]);
    }
    assert.deepEqual(snapshot, model);
  }
}

export async function seed({baseline, call}) {
  const groups = 64;
  await call(baseline, 'seed', groups);
  await checkTables(call, [baseline], groups);
  return {groups};
}

export async function verify(ctx) {
  const {baseline, current, state, call} = ctx;
  const images = clients(ctx);
  await check(ctx);
  const retained = state.groups * 4;
  for (const writer of [current, baseline]) {
    await call(writer, 'seed_range', state.groups + 1, 1);
    state.groups++;
    await checkTables(call, images, state.groups);
  }
  return progress(retained, state.groups * 4 - retained, images);
}

export async function check(ctx) {
  await checkTables(ctx.call, clients(ctx), ctx.state.groups);
}

export async function rollback({current, call, state}) {
  await checkTables(call, [current], state.groups);
  await call(current, 'seed_range', state.groups + 1, 1);
  await checkTables(call, [current], state.groups + 1);
  return 'Rejected KEEP retained the four tables, every index and relationship, and accepted new linked rows';
}
