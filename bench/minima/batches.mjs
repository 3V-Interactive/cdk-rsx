#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createWireActor} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {createSession, inspectCanister, json, traceCall} from './measurement.mjs';
import {executionRows, expected, loadArtifact, profileDetails, stats} from './run.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const POPULATION = 100_000n, SAMPLES = 32;
const STARTS = Array.from({length: SAMPLES}, (_, sample) => (BigInt(sample + 1) * 7919n + 17n) % POPULATION);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

export function batchRows() {
  const rows = [];
  for (const [kind, name] of [[3, 'frozen-hash'], [4, 'frozen-sorted'], [10, 'frozen-hash-set']]) {
    for (const count of [32, 256]) for (const [pattern, patternName] of ['repeat', 'neighbor', 'distant', 'missing'].entries()) {
      for (const grouped of [false, true]) rows.push({method: 'lookup', kind, pattern, count, grouped,
        label: `${name}-${patternName}-${count}-${grouped ? 'grouped' : 'scalar'}`});
    }
  }
  return rows;
}

function check(reply, row, start) {
  const wanted = expected(row, start);
  assert.deepEqual(Object.keys(reply).sort(), ['body_instructions', 'checksum', 'exact_lookups', 'found']);
  assert.equal(BigInt(reply.checksum), wanted.checksum, row.label);
  assert.equal(BigInt(reply.found), wanted.found, row.label);
  assert.equal(BigInt(reply.exact_lookups), BigInt(row.count));
  assert.ok(BigInt(reply.body_instructions) > 0n);
  return wanted;
}

async function sourceReceipt() {
  const files = ['batches.mjs', 'run.mjs', 'measurement.mjs', 'pic-http.mjs',
    '../../cdk-rsx/ver1/tools/wire-client.mjs', '../../tests/pocketic/package-lock.json'];
  return Promise.all(files.map(async name => {
    const path = resolve(HERE, name), bytes = await readFile(path);
    return {path, bytes: bytes.length, sha256: sha(bytes)};
  }));
}

export async function main(argv = process.argv.slice(2)) {
  const args = {};
  for (let i = 0; i < argv.length; i++) {
    const name = argv[i].replace(/^--/, '');
    assert.ok(['artifact', 'out', 'pocket-ic', 'self-test'].includes(name));
    if (name === 'self-test') args[name] = true;
    else {assert.ok(argv[i + 1] && !argv[i + 1].startsWith('--')); args[name] = argv[++i];}
  }
  const selected = batchRows();
  assert.equal(selected.length, 48); assert.equal(new Set(selected.map(row => row.label)).size, 48);
  for (const row of selected) for (const start of STARTS) {
    const wanted = expected(row, start);
    assert.equal(wanted.found, row.pattern === 3 ? 0n : BigInt(row.count));
    if (row.pattern === 3) assert.equal(wanted.checksum, 0n);
  }
  if (args['self-test']) {console.log('PASS: 48 scenarios, 1536 deterministic request/oracle pairs'); return;}
  assert.ok(args.artifact && args.out && args['pocket-ic']);
  const output = resolve(args.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], profiles = []; let session, artifact;
  const provenance = await sourceReceipt();
  const invoke = (actor, row, start) => actor.lookup(row.kind, row.pattern, start, row.count, row.grouped);
  try {
    artifact = await loadArtifact({artifact: args.artifact}, 'batch-access');
    await save(join(output, 'host-receipt.json'), {argv, provenance, artifact: artifact.receipt,
      population: POPULATION, samples: SAMPLES, starts: STARTS, selected});
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});
    session = await createSession({outputDir: output, binaryPath: resolve(args['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 1_000_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: gzipSync(artifact.wasm), arg: artifact.init});
    const actor = createWireActor({pic: session.pic, canisterId: id, interface: artifact.iface});
    for (let start = 0n; start < POPULATION; start += 1000n) await actor.seed(start, 1000);
    await actor.freeze(); const layout = await actor.layout(); await inspectCanister(session, id, {label: 'batches-populated'});
    for (const row of selected) {
      check(await invoke(actor, row, STARTS[0]), row, STARTS[0]);
      const replies = [], oracles = STARTS.map(start => expected(row, start));
      const capture = await traceCall(session, {canisterId: id, label: row.label, expectedCalls: SAMPLES,
        invoke: async () => {for (const start of STARTS) {
          const reply = await invoke(actor, row, start); check(reply, row, start); replies.push(reply);
        }}});
      const executions = executionRows(capture, 'lookup', SAMPLES);
      const result = {...row, samples: SAMPLES, starts: STARTS, replies, oracles,
        instructions: stats(executions.map(item => item.instructions)),
        bodyCounter0: stats(replies.map(reply => reply.body_instructions)),
        heapPageFees: stats(executions.map(item => item.pageAccessInstructions)),
        accessedHeapRegions: stats(executions.map(item => item.accessedPages)),
        dirtyHeapRegions: stats(executions.map(item => item.dirtyPages)), tracePath: capture.tracePath};
      rows.push(result); await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, json) + '\n');
      console.log(`${row.label}: ${result.instructions.mean} endpoint instructions`);
    }
    for (const row of selected.filter(row => row.grouped && row.count === 32 && row.pattern === 0)) {
      const capture = profile => traceCall(session, {canisterId: id, label: `${profile ? 'profile' : 'reference'}-${row.label}`,
        profile, expectedCalls: 1, invoke: async () => {const reply = await invoke(actor, row, STARTS[0]);
          check(reply, row, STARTS[0]); return reply;}});
      const off = await capture(false), on = await capture(true);
      const a = executionRows(off, 'lookup', 1)[0], b = executionRows(on, 'lookup', 1)[0];
      const delta = BigInt(b.instructions) - BigInt(a.instructions); assert.equal(delta, 0n);
      profiles.push({row, profile: profileDetails(on), observerInstructionDelta: delta, value: on.value,
        tracePath: on.tracePath, unprofiledCompanion: {value: off.value, tracePath: off.tracePath, execution: a}});
    }
    assert.deepEqual(await actor.layout(), layout); assert.deepEqual(await sourceReceipt(), provenance);
    await save(join(output, 'results.json'), {status: 'PASS', rows, profiles, artifact: artifact.receipt,
      provenance, population: POPULATION, samples: SAMPLES, starts: STARTS,
      scope: 'Read-only batch API comparison. Complete endpoint costs include preparation, sorting and output scratch. Baseline ignores grouped for these kinds and uses scalar reads. No KEEP or rollback qualification from this supplemental lane.'});
  } catch (error) {
    await save(join(output, 'failure.json'), {status: 'FAIL', error: String(error.stack ?? error), rows, profiles}); throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) await main();
