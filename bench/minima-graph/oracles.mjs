import assert from 'node:assert/strict';
export const KINDS = ['frozen-csr', 'packed', 'paged', 'delta'];
export const TOPOLOGIES = ['sparse', 'skewed', 'dense-ish', 'disconnected', 'cyclic'];
const keyOf = (source, relation, target) => `${source}:${relation}:${target}`;
const edgeOrder = (a, b) => a.relation - b.relation || Number(a.target) - Number(b.target);
const isAfter = (edge, after) => !after || edge.relation > after.relation || (edge.relation === after.relation && BigInt(edge.target) > BigInt(after.target));
export const apiEdge = e => ({source: BigInt(e.source), target: BigInt(e.target), relation: e.relation, weight: e.weight});
export const apiKey = e => e === null ? null : {some: {relation: e.relation, target: BigInt(e.target)}};
export const option = x => x === null || x === undefined ? null : {some: x};
export const scalar = x => x !== null && typeof x === 'object' && Object.hasOwn(x, 'some') ? x.some : x;
export const semanticEdge = e => ({target: Number(e.target), relation: Number(e.relation), weight: Number(e.weight)});

/** Independent exact labelled/weighted model. Its only storage is JS Map. */
export class Oracle {
  constructor(vertices, entries = []) {
    assert.ok(Number.isInteger(vertices) && vertices >= 0); this.vertices = vertices; this.edges = new Map(); this.revision = 0n;
    for (const e of entries) this.upsert(e);
  }
  checkVertex(v) { assert.ok(Number.isSafeInteger(Number(v)) && Number(v) >= 0 && Number(v) < this.vertices); }
  edge(source, relation, target) { this.checkVertex(source); this.checkVertex(target); return this.edges.get(keyOf(Number(source), relation, Number(target)))?.weight ?? null; }
  upsert(input) {
    const e = {source: Number(input.source), target: Number(input.target), relation: Number(input.relation), weight: Number(input.weight)};
    this.checkVertex(e.source); this.checkVertex(e.target); const id = keyOf(e.source, e.relation, e.target), old = this.edges.get(id)?.weight ?? null;
    this.edges.set(id, e); if (old !== e.weight) this.revision++; return old;
  }
  remove(e) { const old = this.edge(e.source, e.relation, e.target); if (old !== null) { this.edges.delete(keyOf(Number(e.source), e.relation, Number(e.target))); this.revision++; } return old; }
  apply(change) { return change.remove ? this.remove(change.edge) : this.upsert(change.edge); }
  neighbors(vertex, incoming = false, relation = null, after = null) {
    this.checkVertex(vertex); vertex = Number(vertex);
    return [...this.edges.values()].filter(e => (incoming ? e.target : e.source) === vertex && (relation === null || e.relation === relation)).map(e => ({target: incoming ? e.source : e.target, relation: e.relation, weight: e.weight})).filter(e => isAfter(e, after)).sort(edgeOrder);
  }
  page(vertex, incoming, relation, after, limit) { const edges = this.neighbors(vertex, incoming, relation, after); return {edges: edges.slice(0, limit), has_more: edges.length > limit}; }
  distances(source, incoming = false, relation = null) {
    this.checkVertex(source); source = Number(source); const adjacency = Array.from({length: this.vertices}, () => []);
    for (const e of this.edges.values()) if (relation === null || e.relation === relation) adjacency[incoming ? e.target : e.source].push(incoming ? e.source : e.target);
    const distances = Array(this.vertices).fill(-1), queue = [source]; distances[source] = 0;
    for (let head = 0; head < queue.length; head++) for (const target of adjacency[queue[head]]) if (distances[target] < 0) { distances[target] = distances[queue[head]] + 1; queue.push(target); }
    return distances;
  }
  intersection(left,right,incoming=false,relation=null) {
    const rightEdges=new Map(this.neighbors(right,incoming,relation).map(e=>[`${e.relation}:${e.target}`,e.weight]));
    return this.neighbors(left,incoming,relation).filter(e=>rightEdges.has(`${e.relation}:${e.target}`)).map(e=>({target:e.target,relation:e.relation,left_weight:e.weight,right_weight:rightEdges.get(`${e.relation}:${e.target}`)}));
  }
  scan(vertices, incoming, relation) {
    let value = 0x6a09e667f3bcc909n, count = 0, pages = 0;
    for (const vertex of vertices) {
      const edges = this.neighbors(vertex, incoming, relation); count += edges.length; pages += Math.max(1, Math.ceil(edges.length / 256));
      for (const e of edges) for (const item of [vertex, e.relation, e.target, e.weight]) value = BigInt.asUintN(64, ((value << 7n) | (value >> 57n)) ^ (BigInt(item) + 0x9e3779b97f4a7c15n));
    }
    return {checksum: value, edges: count, pages};
  }
  checkState(state, {kind, exactRevision = true} = {}) {
    if (kind !== undefined) assert.equal(Number(state.kind), kind);
    assert.equal(BigInt(state.vertices), BigInt(this.vertices)); assert.equal(BigInt(state.edges), BigInt(this.edges.size));
    if (exactRevision) assert.equal(BigInt(state.revision), this.revision);
    assert.equal(BigInt(state.blocks), BigInt(state.root_blocks));
  }
}

/** Build inputs are deduplicated independently of the collection under test. */
export function topology(name, vertices = 512) {
  assert.ok(TOPOLOGIES.includes(name)); assert.ok(Number.isInteger(vertices) && vertices >= 32 && vertices <= 65536);
  const entries = new Map(), active = vertices - 1;
  const add = (source, target, relation = 0) => {
    if (source < 0 || source >= active || target < 0 || target >= active) return;
    const weight = source === 0 && relation === 0 ? 0 : (source * 65537 + target * 131 + relation * 17) >>> 0;
    const e = {source, target, relation, weight}; entries.set(keyOf(source, relation, target), e);
  };
  if (name === 'sparse') {
    for (let v = 0; v + 1 < active; v++) add(v, v + 1, 0);
    for (let v = 0; v + 17 < active; v += 29) add(v, v + 17, 2);
  } else if (name === 'skewed') {
    for (let v = 1; v < active; v++) { add(0, v, 3); add(v, active - 1, 1); if (v % 3 === 0) add(v, 0, 0); }
    for (let v = 1; v + 2 < active; v += 3) { add(v, v + 1, 2); add(v + 1, v + 2, 2); add(v + 2, v, 2); }
  } else if (name === 'dense-ish') {
    for (let v = 0; v < active; v++) for (let d = 1; d <= Math.min(32, active - 1); d++) add(v, (v + d) % active, d % 4);
    for (let v = 0; v < active; v += 7) add(v, (v * 17 + 13) % active, 3);
  } else if (name === 'disconnected') {
    const width = Math.max(4, Math.floor(active / 4));
    for (let start = 0; start < active; start += width) { const end = Math.min(active, start + width), size = end - start; for (let v = start; v < end; v++) { add(v, start + (v - start + 1) % size, 0); if (size > 3) add(v, start + (v - start + 3) % size, 3); } }
  } else {
    for (let v = 0; v < active; v++) { add(v, (v + 1) % active, 0); if (v % 5 === 0) add(v, (v + 31) % active, 2); }
    for (let v = 0; v + 1 < active; v += 11) add(v + 1, v, 1);
  }
  add(0, 0, 0); add(0, 0, 3);
  return [...entries.values()].sort((a, b) => a.source - b.source || edgeOrder(a, b));
}
export function distant(vertices, start, count) { return Array.from({length: count}, (_, i) => Number((BigInt(start) + BigInt(i) * 104729n) % BigInt(vertices))); }
export function queries(oracle, start, count, hot = false) {
  return distant(oracle.vertices, start, count).map((v, i) => {
    const source = hot ? 0 : v, edges = oracle.neighbors(source), selected = edges.length && i % 3 !== 2 ? edges[(start + i * 7) % edges.length] : {target: (v * 97 + i * 7) % oracle.vertices, relation: i % 4, weight: 0};
    return {source, ...selected};
  });
}
export function mixedChanges(oracle, step, count = 8) {
  return Array.from({length: count}, (_, i) => ({remove: (step + i) % 3 === 0, edge: {source: (step * 97 + i * 13) % oracle.vertices, target: (step * 127 + i * 31) % oracle.vertices, relation: (step + i) % 4, weight: (step * 65537 + i * 17) >>> 0}}));
}
export function matrix() {
  return [
    {name: 'lookup-scalar-distant', method: 'lookup', count: 1},
    {name: 'lookup-batch-distant', method: 'lookup', count: 32},
    {name: 'lookup-batch-hot', method: 'lookup', count: 32, hot: true},
    {name: 'scan-scalar-distant', method: 'scan', count: 1},
    {name: 'scan-batch-distant', method: 'scan', count: 16},
    {name: 'scan-hot', method: 'scan', count: 1, hot: true},
    {name: 'scan-incoming-hot', method: 'scan', count: 1, hot: true, incoming: true},
    {name: 'scan-filtered', method: 'scan', count: 16, relation: 3},
    {name: 'intersection-distant', method: 'intersection', count: 1},
    {name: 'intersection-filtered', method: 'intersection', count: 1, relation: 3},
    {name: 'neighbor-page', method: 'neighbors', limit: 16},
    {name: 'neighbor-filtered-anchor', method: 'neighbors', limit: 16, relation: 3, anchor: true},
  ];
}
export function selfTest() {
  const rows = [];
  for (const vertices of [32, 127, 512]) for (const name of TOPOLOGIES) {
    const entries = topology(name, vertices), oracle = new Oracle(vertices, entries);
    assert.equal(oracle.edges.size, entries.length); assert.equal(oracle.neighbors(vertices - 1).length, 0); assert.equal(oracle.neighbors(vertices - 1, true).length, 0);
    for (const e of entries) assert.equal(oracle.edge(e.source, e.relation, e.target), e.weight);
    for (const source of [0, 1, vertices - 1]) for (const target of [0, 1, vertices - 1]) assert.equal(oracle.distances(source)[target], oracle.distances(target, true)[source]);
    const first = entries[0], revision = oracle.revision; assert.equal(oracle.upsert(first), first.weight); assert.equal(oracle.revision, revision); assert.equal(oracle.remove(first), first.weight); assert.equal(oracle.remove(first), null); oracle.upsert(first);
    assert.deepEqual(oracle.page(0, false, null, null, 0), {edges: [], has_more: oracle.neighbors(0).length > 0});
    rows.push({name, vertices, edges: entries.length});
  }
  const graph = new Oracle(6, [{source:0,target:1,relation:0,weight:0},{source:1,target:2,relation:0,weight:2},{source:2,target:0,relation:0,weight:3},{source:2,target:3,relation:3,weight:4},{source:4,target:5,relation:0,weight:5}]);
  assert.deepEqual(graph.distances(0), [0,1,2,3,-1,-1]); assert.deepEqual(graph.distances(0, false, 0), [0,1,2,-1,-1,-1]); assert.deepEqual(graph.distances(3, true), [3,2,1,0,-1,-1]);
  assert.equal(graph.edge(0, 0, 1), 0); assert.equal(graph.edge(0, 1, 1), null); assert.equal(graph.page(2, false, null, {relation: 0, target: 99}, 4).edges[0].relation, 3);
  return {status: 'PASS', datasets: rows};
}
