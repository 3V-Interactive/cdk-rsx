// Use the exported helper and a fresh CLI model check from model_starter.py.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

const { readEdgeGraph } = await import(pathToFileURL(process.argv[2]));
const spec = { target: 'portable', module: 'Design', operator: 'Show' };
const { summary, match } = await readEdgeGraph('good', spec);
const is = label => edge => edge.action === label;
for (const label of ['Left', 'Right']) {
  assert.deepEqual(match([is(label), is('Done'), is('Done')]), [1, 1, 1]);
}
assert.throws(() => match([is('Done')]), /step 1/);
assert.throws(() => match([is('Left'), is('Right')]), /step 2/);
assert.throws(() => match([]), /at least one/);
assert.throws(() => match([async () => false]), /boolean/);
assert.throws(() => match([edge => (edge.observation.changed = false)]), TypeError);
await assert.rejects(readEdgeGraph('good', { ...spec, target: 'ic' }), /target/);
await assert.rejects(readEdgeGraph('good', { ...spec, operator: 'Different' }), /edge export/);

// Two indistinguishable states with different possible futures. Arbitrarily
// keeping one would reject a possible history. Merging them permits a splice.
const rows = [
  { from: null, to: 0, action: 'Init', observation: null },
  { from: 0, to: 1, action: 'Left', observation: 0 },
  { from: 0, to: 2, action: 'Right', observation: 0 },
  { from: 1, to: 1, action: 'Paid', observation: 1 },
  { from: 2, to: 2, action: 'Blocked', observation: 1 },
];
const data = rows.map(row => JSON.stringify(row) + '\n').join('');
Object.assign(summary.edges, { rows: 5, transitions: 4, distinctStates: 3,
  sha256: createHash('sha256').update(data).digest('hex') });
Object.assign(summary.results[0], { statesGenerated: 5, distinctStates: 3 });
await writeFile('summary.json', JSON.stringify(summary));
await writeFile('edges.ndjson', data);
const branch = await readEdgeGraph('.', spec);
for (const label of ['Paid', 'Blocked']) {
  assert.deepEqual(branch.match([edge => edge.observation === 0, is(label)]), [2, 1]);
}
assert.throws(() => branch.match([is('Right'), is('Paid')]), /step 2/);
await writeFile('edges.ndjson', data.replace('Paid', 'Free'));
await assert.rejects(readEdgeGraph('.', spec), /digest/);
await writeFile('edges.ndjson', data);
summary.edges.initialRows++;
await writeFile('summary.json', JSON.stringify(summary));
await assert.rejects(readEdgeGraph('.', spec), /counts/);
