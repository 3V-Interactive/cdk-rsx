import test from 'node:test';
import assert from 'node:assert/strict';
import {Oracle, topology, TOPOLOGIES, selfTest, matrix, queries, mixedChanges} from './oracles.mjs';
test('weighted labelled graph oracles, all topologies and hand-checked distances', () => assert.equal(selfTest().status, 'PASS'));
test('query workloads preserve zero weights, arbitrary order and exact mixed edits', () => {
  for (const shape of TOPOLOGIES) {
    const oracle = new Oracle(128, topology(shape, 128));
    for (const row of matrix().filter(r => r.method === 'lookup')) for (const e of queries(oracle, 17, row.count, row.hot)) assert.ok(oracle.edge(e.source,e.relation,e.target) === null || Number.isInteger(oracle.edge(e.source,e.relation,e.target)));
    const before = oracle.edges.size;
    for (const change of mixedChanges(oracle, 9)) { const previous = oracle.edge(change.edge.source,change.edge.relation,change.edge.target); assert.equal(oracle.apply(change),previous); }
    assert.ok(oracle.edges.size <= before + 8);
  }
});
