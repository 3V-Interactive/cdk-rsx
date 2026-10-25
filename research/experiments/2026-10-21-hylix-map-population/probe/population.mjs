import assert from 'node:assert/strict';

// Host admission order only. Each seed(start, count) call still inserts its
// original contiguous keys in ascending order into all three maps.
export function populationPlan(population, argv = []) {
  assert.ok(Number.isSafeInteger(population) && population >= 4096 && population <= 1_000_000,
    'population must be an integer from 4096 through 1000000');
  const option = (name, fallback) => {
    const prefix = `--${name}=`, bare = `--${name}`;
    const supplied = argv.filter(arg => arg === bare || arg.startsWith(prefix));
    assert.ok(supplied.length <= 1, `Specify --${name} only once`);
    if (!supplied.length) return fallback;
    assert.ok(supplied[0].startsWith(prefix), `Use --${name}=value`);
    return supplied[0].slice(prefix.length);
  };
  const order = option('population-order', 'ascending');
  assert.ok(['ascending', 'shuffled-chunks'].includes(order),
    'population-order must be ascending or shuffled-chunks');
  const seedText = option('population-seed', '739');
  assert.match(seedText, /^\d+$/, 'population-seed must be a decimal uint32');
  const seed = Number(seedText);
  assert.ok(Number.isSafeInteger(seed) && seed <= 0xffffffff,
    'population-seed must be a decimal uint32');
  const chunkSize = 1000;
  const chunks = Array.from({length: Math.ceil(population / chunkSize)}, (_, index) => {
    const start = index * chunkSize;
    return {start, count: Math.min(chunkSize, population - start)};
  });
  if (order === 'shuffled-chunks') {
    let state = seed;
    for (let index = chunks.length - 1; index > 0; index--) {
      state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
      const chosen = Math.floor(state / 0x100000000 * (index + 1));
      [chunks[index], chunks[chosen]] = [chunks[chosen], chunks[index]];
    }
  }
  return {order, seed, chunkSize, withinChunkOrder: 'ascending',
    algorithm: order === 'ascending' ? 'ascending' : 'lcg32-fisher-yates-v1', chunks};
}
