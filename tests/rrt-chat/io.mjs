import assert from 'node:assert/strict';

// Bounded host I/O concurrency with no batch barrier between independent
// requests. The iterator may generate inputs lazily. All active calls settle
// before failure is reported, so a caller never ticks while submissions run.
export async function mapConcurrent(values, concurrency, visit) {
  assert.ok(Number.isSafeInteger(concurrency) && concurrency > 0);
  const iterator = values[Symbol.iterator](), results = [];
  let index = 0, failure;
  async function worker() {
    while (!failure) {
      const item = iterator.next();
      if (item.done) return;
      const current = index++;
      try {results[current] = await visit(item.value, current)} catch (error) {failure = error; return}
    }
  }
  await Promise.all(Array.from({length: concurrency}, worker));
  if (failure) throw failure;
  return results;
}
