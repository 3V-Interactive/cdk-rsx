// Match app observations against consecutive transitions from a checked
// model. The app supplies the mapping, step count and trusted input hashes.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

export async function readEdgeGraph(directory, { target, module, operator }) {
  const summary = JSON.parse(await readFile(join(directory, 'summary.json'), 'utf8'));
  const { edges, results: [safety, ...witnesses] } = summary;
  assert.ok(summary.schema === 1 && summary.status === 'bounded' && summary.importable === false
    && summary.target === target && summary.module === module, 'unexpected model or target');
  assert.ok(safety.case === 'Safety' && safety.outcome === 'bounded' && safety.queuedAtExit === 0
    && witnesses.every(row => row.outcome === 'witness' && row.expectedViolation === row.case),
    'incomplete model check');
  assert.ok(edges.schema === 1 && edges.file === 'edges.ndjson' && edges.operator === operator,
    'unexpected edge export');
  const data = await readFile(join(directory, edges.file));
  assert.equal(createHash('sha256').update(data).digest('hex'), edges.sha256, 'edge digest mismatch');

  // Keep the original TLC IDs, including states with identical public views.
  const initial = new Set();
  const outgoing = [];
  let expanded = -1;
  let rows = 0;
  let seeds = 0;
  for (let offset = 0; offset < data.length;) {
    const end = data.indexOf(10, offset);
    assert.ok(end >= 0, 'incomplete edge row');
    // A predicate must not change a later observation on a self-loop.
    const edge = JSON.parse(data.toString('utf8', offset, end), (_, value) =>
      value !== null && typeof value === 'object' ? Object.freeze(value) : value);
    const { from, to, action, observation } = edge;
    offset = end + 1;
    rows++;
    assert.ok(Number.isInteger(to) && to >= 0 && to <= outgoing.length && typeof action === 'string',
      'invalid edge destination or action');
    if (from === null) {
      assert.ok(expanded === -1 && action === 'Init' && observation === null, 'invalid initial edge');
      initial.add(to);
      seeds++;
    } else {
      assert.ok(Number.isInteger(from) && from >= 0 && from < outgoing.length && observation != null
        && (from === expanded || from === expanded + 1), 'invalid or missing edge source');
      expanded = from;
      outgoing[from].push(edge);
    }
    if (to === outgoing.length) outgoing.push([]);
  }
  assert.ok(seeds > 0 && seeds === edges.initialRows && rows === edges.rows
    && rows - seeds === edges.transitions && rows === safety.statesGenerated
    && expanded + 1 === outgoing.length && outgoing.length === edges.distinctStates
    && outgoing.length === safety.distinctStates, 'wrong edge counts');

  function match(steps) {
    assert.ok(Array.isArray(steps) && steps.length > 0, 'expected at least one step');
    let current = initial;
    const counts = [];
    for (const accept of steps) {
      const next = new Set();
      for (const id of current) {
        for (const edge of outgoing[id]) {
          const accepted = accept(edge);
          assert.equal(typeof accepted, 'boolean', 'edge matcher must return a boolean');
          if (accepted) next.add(edge.to);
        }
      }
      assert.ok(next.size, `no connected model path at step ${counts.length + 1}`);
      counts.push(next.size);
      current = next;
    }
    return counts;
  }

  return { summary, match };
}
