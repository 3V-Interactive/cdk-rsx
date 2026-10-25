// Offline replay of the captured setup, conformance and measured windows.
// No application modules, external packages, network or canister calls.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {ForumModel, selfTest} from './inputs/heavy-model.mjs';

const normalize = value => {
  if (typeof value === 'bigint') return String(value);
  if (Array.isArray(value)) return value.map(normalize);
  if (value && typeof value === 'object') return Object.fromEntries(
    Object.keys(value).sort().map(key => [key, normalize(value[key])]));
  return value;
};
const hash = value => createHash('sha256').update(JSON.stringify(normalize(value))).digest('hex');
selfTest(); // Includes slow BigInt FNV crosschecks and independent known values.
const output = {};
const manifest = JSON.parse(await readFile(new URL('./manifest.json', import.meta.url)));
let selected;
for (const name of [...manifest.selectedScaleRuns, ...(manifest.additionalAttempts ?? [])]) {
  const record = JSON.parse(await readFile(new URL('./' + manifest.records[name].path, import.meta.url)));
  if (record.heavy?.status === 'PASS') { selected = record; break; }
}
assert.ok(selected, 'A completed heavy scale suite is required for oracle replay');
for (const fixture of ['scale10']) {
  const input = selected.heavy;
  const config = Object.fromEntries(Object.entries(input.config).map(([key, value]) => [key, BigInt(value)]));
  const model = new ForumModel(config);
  for (let i = 0n; i < 16n; i++) {
    const post = model.post(1n + (i * 6151n) % config.posts);
    post.body = `Maintenance ${i}: ` + 'alpha βeta\t'.repeat(48) + '\nlast word';
    post.hidden = true;
    model.sequence += 2n;
  }
  for (let i = 0n; i < 8n; i++) {
    model.topic(1n + (i * 131n) % config.topics).locked = true;
    model.sequence++;
  }
  for (let i = 0n; i < 16n; i++) {
    const post = model.post(2n + (i * 6113n) % (config.posts - 1n));
    if (!post.hidden) { post.like_count++; model.sequence++; }
  }
  for (let user = 1n; user <= 32n; user++) for (let j = 0n; j < 4n; j++) {
    const topic = 1n + (user * 97n + j * 173n) % config.topics;
    model.watch(user, topic, (topic - 1n) * 10n + (j % 2n === 0n ? 10n : 1n));
    model.sequence += 2n;
  }
  for (let i = 0n; i < 8n; i++) {
    assert.equal(model.topic(2n + i).locked, false);
    model.reply(1n + i, 2n + i, `A real additional reply ${i}: ` + 'more discussion '.repeat(48));
  }
  const methods = ['audit_content', 'reconcile_topics', 'rollup_authors'];
  for (const method of methods) {
    model.expect(method, (1n << 64n) - 1n, 1);
    for (const [after, limit] of [[0n, 3], [1n, 2], [0n, 3]]) model.expect(method, after, limit);
  }
  model.post(1n).hidden = false;
  model.post(1n).body = 'changed after summary\n' + 'κείμενο '.repeat(96);
  model.sequence += 2n;
  for (const method of methods) model.expect(method, 0n, 3);
  const conformance = {passed: true, sequence: model.sequence,
    topicSummaryRows: model.topicSummaries.size, authorSummaryRows: model.authorSummaries.size};
  const phases = [];
  for (const phase of input.benchmark.phases) {
    const total = phase.kind === 'query' ? model.posts.length :
      phase.method === 'reconcile_topics' ? model.topics.length : model.users.length;
    const maximum = phase.kind === 'query' ? 4096 : phase.method === 'reconcile_topics' ? 128 : 256;
    const count = Math.min(maximum, phase.kind === 'query' ? Math.max(1, Math.floor(total / 2)) : total);
    const span = Math.max(0, total - count);
    const windows = Array.from({length: 16}, (_, i) => BigInt(Math.floor(i * span / 15)));
    assert.equal(phase.limit, count);
    assert.deepEqual(phase.windows, windows.map(String));
    const expected = windows.map(after => model.expect(phase.method, after, count));
    const work = expected.map(result => ({posts: result.scanned_posts,
      bytes: phase.kind === 'query' ? result.body_bytes : result.rows.reduce((n, row) => n + row.body_bytes, 0n),
      summaryRows: BigInt(result.rows?.length ?? 0)}));
    const categoryRows = expected.map(result => result.categories?.length ?? 0);
    phases.push({name: phase.name, responseDigest: hash(expected), work, categoryRows,
      meanCategoryRows: categoryRows.reduce((n, count) => n + count, 0) / categoryRows.length});
  }
  const finalSequence = model.sequence;
  const summaryRows = {topics: model.topicSummaries.size, authors: model.authorSummaries.size};
  // These expected previous-row folds are what run-heavy.mjs asserts after KEEP.
  const afterUpgradeExpected = {topics: model.reconcile(0n, 3), authors: model.rollup(0n, 3)};
  output[fixture] = {conformance, phases, finalSequence, summaryRows, afterUpgradeExpected};
}
process.stdout.write(JSON.stringify(normalize(output)) + '\n');
