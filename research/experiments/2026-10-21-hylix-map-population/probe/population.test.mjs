import assert from 'node:assert/strict';
import test from 'node:test';
import {populationPlan} from './population.mjs';

test('default population preserves every ascending seed call and rejects invalid options', () => {
  for (const population of [4096, 100_000, 1_000_000]) {
    const plan = populationPlan(population, ['--artifact=elsewhere']);
    const original = [];
    for (let start = 0; start < population; start += 1000) {
      original.push({start, count: Math.min(1000, population - start)});
    }
    assert.deepEqual(plan.chunks, original);
    assert.equal(plan.order, 'ascending');
    assert.equal(plan.seed, 739);
    assert.equal(plan.chunkSize, 1000);
    assert.equal(plan.withinChunkOrder, 'ascending');
    assert.equal(plan.algorithm, 'ascending');
  }
  for (const order of ['', 'random', 'shuffled', 'ASCENDING']) {
    assert.throws(() => populationPlan(4096, [`--population-order=${order}`]), /population-order/);
  }
  for (const seed of ['', '-1', '1.5', '1e3', '0x123', 'NaN', 'Infinity', '4294967296']) {
    assert.throws(() => populationPlan(4096, [`--population-seed=${seed}`]), /population-seed/);
  }
  for (const name of ['population-order', 'population-seed']) {
    const value = name.endsWith('order') ? 'ascending' : '739';
    assert.throws(() => populationPlan(4096, [`--${name}`]), /value/);
    assert.throws(() => populationPlan(4096, [`--${name}=${value}`, `--${name}=${value}`]), /only once/);
  }
  for (const population of [4095, 1_000_001, 4096.5, NaN]) {
    assert.throws(() => populationPlan(population), /population must/);
  }
});

test('seeded shuffle is reproducible and permutes whole chunks without changing any record', () => {
  const args = ['--population-order=shuffled-chunks', '--population-seed=739'];
  // Independently calculated LCG/Fisher-Yates vector includes the short chunk
  // in the middle, proving its original count and start move together.
  assert.deepEqual(populationPlan(4096, args).chunks, [
    {start: 3000, count: 1000}, {start: 0, count: 1000}, {start: 4000, count: 96},
    {start: 1000, count: 1000}, {start: 2000, count: 1000},
  ]);
  for (const population of [4096, 100_000, 1_000_000]) {
    const ascending = populationPlan(population);
    for (const seed of [0, 739, 0xffffffff]) {
      const options = ['--population-order=shuffled-chunks', `--population-seed=${seed}`];
      const plan = populationPlan(population, options);
      assert.deepEqual(plan, populationPlan(population, options));
      assert.equal(plan.seed, seed);
      assert.equal(plan.algorithm, 'lcg32-fisher-yates-v1');
      assert.equal(plan.withinChunkOrder, 'ascending');
      assert.notDeepEqual(plan.chunks, ascending.chunks);
      assert.deepEqual([...plan.chunks].sort((a, b) => a.start - b.start), ascending.chunks);
      const seen = new Uint8Array(population);
      for (const {start, count} of plan.chunks) {
        assert.equal(start % 1000, 0);
        assert.equal(count, Math.min(1000, population - start));
        for (let key = start; key < start + count; key++) {
          assert.equal(seen[key]++, 0, `key ${key} admitted twice`);
        }
      }
      assert.ok(seen.every(count => count === 1));
    }
    assert.notDeepEqual(populationPlan(population, args).chunks,
      populationPlan(population, ['--population-order=shuffled-chunks', '--population-seed=740']).chunks);
  }
});

// Reject option typos before dependency lookup, server access or installation.
test('driver rejects misspelled population options before creating a session', async () => {
  const {spawnSync} = await import('node:child_process');
  const {fileURLToPath} = await import('node:url');
  const run = fileURLToPath(new URL('./run.mjs', import.meta.url));
  const reply = spawnSync(process.execPath, [run, '--population-oder=shuffled-chunks'], {encoding: 'utf8'});
  assert.notEqual(reply.status, 0);
  assert.match(reply.stderr, /Unknown population-probe option/);
});
