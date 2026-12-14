#!/usr/bin/env node
// Untraced submit-to-reply latency on one server. Each revision owns one
// install. Each request window occupies every position in the order equally.
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {createSession, inspectCanister, json} from '../../../minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../../../tests/pocketic/wire-client.mjs';
import {loadPqArtifact, sha} from '../../artifacts.mjs';
import {schemes, validateCorpus} from '../corpus.mjs';
import {checkGroups, mlGroups, prepare} from '../scratch.mjs';
import {distribution} from '../scratch-summary.mjs';

const [inputs, destination, ...paths] = process.argv.slice(2);
assert.equal(paths.length, 3, 'expected INPUTS FRESH_OUTPUT BASE PAIR COMBINED');
const artifacts = [];
for (const path of paths) artifacts.push(await loadPqArtifact(path, 32, true));
const {iface} = artifacts[0];
assert.equal(new Set(artifacts.map(a => a.receipt.interfaceSha256)).size, 1);
const out = resolve(destination);
const scheme = schemes.get('ml-dsa-44');
const plan = mlGroups(18).filter(cell => cell.pattern === 'valid' && cell.count >= 32 && cell.phase !== 'recovery');
const corpora = {};
for (const pop of new Set(plan.map(cell => cell.population))) {
  const bytes = await readFile(join(inputs, 'ml-' + pop));
  checkGroups(scheme, bytes, pop);
  validateCorpus(scheme, bytes, ['one-key', 'distinct'].includes(pop) ? pop : 'mixed');
  corpora[pop] = bytes;
}
await mkdir(out);
await writeFile(join(out, 'builds.json'), JSON.stringify(artifacts.map(a => a.receipt), json, 2));
const session = await createSession({outputDir: out, binaryPath: resolve(process.env.POCKET_IC_BIN), deltaProfiler: true});
const orders = [[0,1,2], [2,1,0], [1,2,0], [0,2,1], [2,0,1], [1,0,2]];
try {
  const {pic} = session;
  const ids = [], cells = new Map();
  for (const {wasm, init} of artifacts) {
    const canisterId = await pic.createCanister({cycles: 10_000_000_000_000_000n});
    await pic.installCode({canisterId, wasm, arg: init});
    const {status} = await inspectCanister(session, canisterId, {label: 'build-' + ids.length});
    assert.equal(Buffer.from(status.module_hash[0]).toString('hex'), sha(wasm));
    ids.push(canisterId);
    const method = 'configure_scratch';
    await pic.updateCall({canisterId, method, arg: encodeWireArgs(iface, method, [3, scheme.id, false])});
  }
  for (const spec of plan) {
    const {bytes, keys, verdicts} = prepare(scheme, corpora, spec, spec.sample % 3, 85);
    const arg = encodeWireArgs(iface, 'fresh_verify_pq', [scheme.id, scheme.backends.indexOf('paired'), bytes]);
    const order = spec.sample ? orders[Math.floor((spec.sample - 1) / 3)] : orders[0];
    const elapsed = [];
    for (const i of order) {
      const start = performance.now();
      const raw = await pic.updateCall({canisterId: ids[i], method: 'scoped_verify_pq', arg});
      elapsed[i] = performance.now() - start;
      const result = decodeWireResponse(iface, 'fresh_verify_pq', raw);
      assert.ok(result.admitted);
      assert.equal(result.checked, spec.count);
      assert.equal(result.prepared_keys, keys);
      assert.deepEqual(Uint8Array.from(result.verdicts), verdicts);
    }
    await appendFile(join(out, 'rows.jsonl'), JSON.stringify({...spec, order, request: sha(arg), elapsed}) + '\n');
    if (!spec.sample) continue;
    const label = spec.population + '/' + spec.count;
    if (!cells.has(label)) cells.set(label, []);
    cells.get(label).push(elapsed);
  }
  for (const [label, rows] of cells) {
    assert.equal(rows.length, 18);
    console.log(JSON.stringify({label, millis: ids.map((_, i) => distribution(rows.map(r => r[i]))),
      pairedDifference: distribution(rows.map(r => r[2] - r[0]))}));
  }
} finally {
  await session.shutdown();
}
