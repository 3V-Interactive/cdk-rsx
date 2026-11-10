import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createSession, traceCall, Principal} from '../implementation/bench/minima-graph/measurement.mjs';
import {execution, profile} from '../implementation/crypto/bench/profile.mjs';
import {queryExecution, queryProfile} from '../implementation/crypto/bench/radix-query-profile.mjs';

const root = dirname(fileURLToPath(import.meta.url));
const output = join(root, 'results');
const binary = '/dev/shm/newstack-schnorr-radix-20261026/frozen/pocket-ic';
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const rows = [];
let session;

try {
  await mkdir(output);
  const wasm = await readFile(join(root, 'control.wasm'));
  const source = await readFile(join(root, 'control.c'));
  const sourceFiles = [
    'run.mjs', 'control.c',
    '../implementation/bench/minima-graph/measurement.mjs',
    '../implementation/bench/minima/measurement.mjs',
    '../implementation/bench/minima-papers/profile.mjs',
    '../implementation/crypto/bench/profile.mjs',
    '../implementation/crypto/bench/radix-query-profile.mjs',
  ];
  const sources = {};
  for (const name of sourceFiles) {
    const bytes = await readFile(join(root, name));
    sources[name] = {bytes: bytes.length, sha256: sha(bytes)};
  }
  await save(join(output, 'host-receipt.json'), {node: process.version, argv: process.argv,
    wasmBytes: wasm.length, wasmSha256: sha(wasm), sourceSha256: sha(source), sources,
    scope: 'Standalone wasm64 direct-store control. Empty arguments/reply; no SDK, allocator, globals, buffers, preparation or page-charge subtraction. One complete profiled execution per case.'});
  session = await createSession({outputDir: output, binaryPath: binary});
  const canisterId = await session.pic.createCanister({cycles: 10_000_000_000_000n});
  await session.pic.installCode({canisterId, wasm, arg: new Uint8Array()});
  for (const [method, query, pages] of [['q1', true, 1], ['q2', true, 2], ['u1', false, 1], ['u2', false, 2]]) {
    const sender = Principal.selfAuthenticating(createHash('sha256').update(`query-write-control/${method}`).digest());
    let response;
    const capture = await traceCall(session, {canisterId, label: method, expectedCalls: 1, profile: true,
      invoke: async () => {
        const args = {canisterId, method, sender, arg: new Uint8Array()};
        response = query ? await session.pic.queryCall(args) : await session.pic.updateCall(args);
        assert.equal(response.length, 0);
        return null;
      }});
    assert.equal(capture.trace.executions.length, 1);
    const turn = query ? queryExecution(capture, method, sha(wasm)) : execution(capture, method);
    const ledger = query ? queryProfile(capture, method, sha(wasm)) : profile(capture);
    assert.equal(turn.module_hash, sha(wasm));
    assert.equal(turn.module_hash_kind, 'installed_uncompressed_sha256');
    assert.equal(turn.outcome, 'reply');
    assert.equal(turn.detail_truncated, false);
    assert.equal(turn.attempt.instructions_available, true);
    assert.equal(turn.attempt.memory_details_available, true);
    assert.equal(turn.dirty_pages_tracked, !query);
    const expected = BigInt(pages) * (query ? 80_000n : 160_000n);
    assert.equal(BigInt(turn.page_access_instructions), expected);
    assert.equal(BigInt(ledger.ledger.heap_page_instructions), expected);
    assert.equal(BigInt(ledger.ledger.stable_page_instructions), 0n);
    const memoryRules = ledger.rules.filter(rule => rule.rule_id.startsWith('ic.memory.heap.'));
    const access = memoryRules.find(rule => rule.rule_id === 'ic.memory.heap.access.v1');
    assert.ok(access);
    assert.equal(BigInt(access.events), BigInt(pages));
    assert.equal(BigInt(access.instructions), 80_000n * BigInt(pages));
    const dirty = memoryRules.find(rule => rule.rule_id === 'ic.memory.heap.dirty.v1');
    assert.equal(BigInt(dirty?.instructions ?? 0), query ? 0n : 80_000n * BigInt(pages));
    assert.equal(ledger.pageCharges.length, pages * (query ? 1 : 2));
    for (const page of ledger.pageCharges) {
      assert.equal(page.memory, 'heap');
      assert.ok(['1', '2'].includes(String(page.region_index)));
      assert.equal(BigInt(page.instructions), 80_000n);
    }
    const row = {method, mode: query ? 'nonreplicated-query' : 'update', stores: pages,
      sender: sender.toText(), instructions: turn.instructions,
      pageInstructions: turn.page_access_instructions, ledger: ledger.ledger,
      pageCharges: ledger.pageCharges, memoryRules, cycles: {
        before: capture.metadata.beforeCycles, after: capture.metadata.afterCycles,
        debit: capture.metadata.cycleDebit},
      accessedPages: turn.accessed_pages, dirtyPages: turn.dirty_pages,
      dirtyPagesTracked: turn.dirty_pages_tracked,
      attempt: turn.attempt, disposition: turn.disposition,
      moduleHash: turn.module_hash, tracePath: capture.tracePath};
    rows.push(row);
    await save(join(output, `${method}-ledger.json`), {...row, profile: ledger});
    console.log(`${method}: whole=${row.instructions} page=${row.pageInstructions} cycles=${row.cycles.debit}`);
  }
  await save(join(output, 'summary.json'), {status: 'PASS', binarySha256: session.receipt.binarySha256,
    wasmSha256: sha(wasm), sourceSha256: sha(source), rows,
    conclusion: 'On the exact pinned binary, each new written 64KiB region in an ordinary nonreplicated query pays80000 access instructions and no additional dirty instructions; an update pays80000 access plus80000 dirty. Whole instructions also include normal Wasm/API work.',
    scope: 'Four actual complete profiled calls. Query and update cycles are kept separate from instructions. No runtime or SDK modifications.'});
} catch (error) {
  await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows});
  throw error;
} finally {
  if (session) {
    await session.shutdown();
    const stopped = JSON.parse(await readFile(join(output, 'session/shutdown.json')));
    const owned = join(output, 'session/pocket-ic');
    if (stopped.exitCode === 0 && sha(await readFile(owned)) === session.receipt.binarySha256) {
      await unlink(owned);
      await save(join(output, 'session/closed-binary-removal.json'), {
        sha256: session.receipt.binarySha256, reason: 'Owned server stopped; redundant executable removed'});
    }
  }
}
