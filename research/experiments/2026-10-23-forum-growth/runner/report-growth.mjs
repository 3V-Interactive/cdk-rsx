#!/usr/bin/env node
// Fixed supplemental public report admission/growth workload. The primary
// forum runner is unchanged; this fixture checks actual boundary calls.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, readdir, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {performance} from 'node:perf_hooks';
import {createSession, inspectCanister, json, traceCall} from '../app/bench/minima/measurement.mjs';
import {createWireActor, encodeWireInit} from '../app/ver1/tools/wire-client.mjs';
import {verifyBuild} from '../app/rrt/bench/chat-rsx/scripts/verify-build.mjs';
import {ForumOracle, anonymous, controller, digest, error, ok, userPrincipal} from '../app/bench/forum-analytics/model.mjs';
import {ModerationOracle, acceptedReport, acceptedResolution} from '../app/bench/forum-analytics/growth.mjs';

const HERE = dirname(fileURLToPath(import.meta.url)), sha = bytes => createHash('sha256').update(bytes).digest('hex');
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'}), variant = tag => ({tag, value: null});
const args = {};
for (let at = 2; at < process.argv.length; at++) { assert.ok(/^--(artifact|out|pocket-ic)$/.test(process.argv[at])); const name = process.argv[at++].slice(2); assert.ok(!Object.hasOwn(args, name)); args[name] = process.argv[at]; }
assert.ok(args.artifact && args.out && args['pocket-ic']);
const output = resolve(args.out); await mkdir(output);
const result = {status: 'RUNNING', count: 2_304, boundaries: [1, 32, 512, 1_024, 1_025, 2_048, 2_049, 2_304], rows: [], lifecycle: []};
const stats = values => { const total = values.reduce((sum, value) => sum + BigInt(value), 0n); return {samples: values.length, total, meanNumerator: total, meanDenominator: values.length, mean: Number(total) / values.length,
  min: values.reduce((a, b) => BigInt(a) < BigInt(b) ? BigInt(a) : BigInt(b)), max: values.reduce((a, b) => BigInt(a) > BigInt(b) ? BigInt(a) : BigInt(b))}; };
const hostFiles = ['report-growth.mjs', '../app/bench/forum-analytics/model.mjs', '../app/bench/forum-analytics/growth.mjs', '../app/bench/minima/measurement.mjs', '../app/bench/minima/pic-http.mjs', '../app/ver1/tools/wire-client.mjs', '../app/ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs', '../app/rrt/bench/chat-rsx/scripts/verify-build.mjs', '../app/rrt/bench/chat-rsx/package-lock.json'];
async function hostReceipt() { return Object.fromEntries(await Promise.all(hostFiles.map(async name => { const bytes = await readFile(resolve(HERE, name)); return [name, {bytes: bytes.length, sha256: sha(bytes)}]; }))); }
let session, manifestPath; const started = performance.now();
try {
  result.host = await hostReceipt(); const directory = resolve(args.artifact), names = (await readdir(directory)).filter(name => name.endsWith('.manifest.json')); assert.equal(names.length, 1);
  manifestPath = join(directory, names[0]); const manifestBytes = await readFile(manifestPath), manifest = JSON.parse(manifestBytes); assert.equal(manifest.sourceUnchangedDuringBuild, true); await verifyBuild(manifestPath);
  const stem = manifestPath.slice(0, -'.manifest.json'.length), wasm = await readFile(stem + '.wasm'), ifaceBytes = await readFile(stem + '.wire.json'), iface = JSON.parse(ifaceBytes), init = encodeWireInit(iface, []);
  assert.equal(sha(wasm), manifest.wasmSha256); assert.ok(manifest.features.includes('rollback-probe'));
  result.artifact = {manifestPath, manifestSha256: sha(manifestBytes), wasmSha256: sha(wasm), interfaceSha256: sha(ifaceBytes), commit: manifest.commit};
  await save(join(output, 'receipt.json'), {argv: process.argv.slice(2), node: process.version, host: result.host, artifact: result.artifact});
  await writeFile(join(output, 'replies.jsonl'), '', {flag: 'wx'});
  session = await createSession({outputDir: output, binaryPath: resolve(args['pocket-ic'])}); result.session = session.receipt; await session.pic.setTime(1_794_000_000_000);
  const id = await session.pic.createCanister({sender: controller, controllers: [controller], cycles: 100_000_000_000_000_000n}); result.canisterId = id.toText();
  await session.pic.installCode({canisterId: id, sender: controller, wasm: gzipSync(wasm), arg: init});
  const actors = new Map(), as = sender => { const key = sender.toText(); if (!actors.has(key)) actors.set(key, createWireActor({pic: session.pic, canisterId: id, interface: iface, sender})); return actors.get(key); };
  const config = {users: 100n, categories: 16n, topics: 200n, posts: 2_000n, likes: 6_000n}, pub = as(anonymous), moderator = as(userPrincipal(1n)); result.config = config;
  const setup = await traceCall(session, {canisterId: id, label: 'population', invoke: async () => { for (const phase of ['Users', 'Categories', 'Topics', 'Posts', 'Likes']) {
    const total = config[phase.toLowerCase()]; for (let start = 0n; start < total; start += 500n) ok(await as(controller).seed_batch({config, phase: variant(phase), start, count: Number(total - start < 500n ? total - start : 500n)}));
  } }}); assert.equal(setup.summary.instructionTotalsComplete, true); assert.equal(setup.summary.memoryDetailsComplete, true); result.population = {summary: setup.summary, tracePath: setup.tracePath};
  const model = new ForumOracle(config), moderation = new ModerationOracle(model), context = {session, id, as, model, moderation}; assert.deepEqual(await pub.stats(), model.seedStats());
  result.beforeReports = await inspectCanister(session, id, {sender: controller, label: 'before-reports'});
  async function capture(label, inputs, invoke) {
    const replies = [], latencies = [], measured = await traceCall(session, {canisterId: id, label, invoke: async () => { for (const input of inputs) { const before = performance.now(), reply = await invoke(input); latencies.push(performance.now() - before); replies.push(reply); await appendFile(join(output, 'replies.jsonl'), JSON.stringify({label, input, reply}, json) + '\n'); } }});
    assert.equal(measured.summary.instructionTotalsComplete, true); assert.equal(measured.summary.memoryDetailsComplete, true);
    const rows = measured.summary.rows.filter(row => row.category !== 'inspection'); assert.equal(rows.length, inputs.length);
    for (const row of rows) { assert.equal(row.attempt.status, 'completed'); assert.equal(row.disposition.state, row.category === 'query' ? 'not_applicable' : 'committed'); }
    const sorted = [...latencies].sort((a, b) => a - b), quantile = p => sorted[Math.ceil(sorted.length * p) - 1];
    const row = {label, samples: inputs.length, inputs, instructions: stats(rows.map(row => row.instructions)), pageFees: stats(rows.map(row => row.pageAccessInstructions)), heapAccessRegions: stats(rows.map(row => row.accessedPages)),
      latencyMillis: {p50: quantile(0.5), p95: quantile(0.95), max: sorted.at(-1)}, replyDigest: digest(replies), replies, tracePath: measured.tracePath}; result.rows.push(row);
    console.log(JSON.stringify({label, samples: inputs.length, meanInstructions: row.instructions.mean}));
  }
  const critical = new Set(result.boundaries); let next = 1;
  while (next <= result.count) {
    const start = next, criticalCall = critical.has(start); let end = start;
    if (!criticalCall) while (end < result.count && end - start < 31 && !critical.has(end + 1)) end++;
    const inputs = Array.from({length: end - start + 1}, (_, at) => start + at);
    await capture(`${criticalCall ? 'boundary' : 'ordinary'}-submit-${start}-${end}`, inputs, async number => {
      const at = number - 1, user = 3n + BigInt(Math.floor(at / Number(config.posts))), post = 1n + BigInt(at) % config.posts, reason = number % 2 ? 'Spam' : 'Other';
      const receipt = await acceptedReport(context, user, post, reason); assert.equal(receipt.id, BigInt(number)); return receipt;
    }); next = end + 1;
  }
  result.afterReports = await inspectCanister(session, id, {sender: controller, label: 'after-reports'});
  await capture('pending-page-50', Array.from({length: 16}, (_, at) => BigInt(at * 97)), async after => { const reply = ok(await moderator.pending_reports(after, 50)); moderation.checkPending(reply, after, 50); return reply; });
  await capture('own-report-read', Array.from({length: 16}, (_, at) => 1n + BigInt(at * 97)), async reportId => { const record = moderation.records.get(reportId), reply = ok(await as(userPrincipal(record.report.user_id)).own_report(record.report.post_id)); assert.deepEqual(reply, {some: record}); return reply; });
  const decisions = [1, 32, 512, 1_024, 1_025, 2_048, 2_049, 2_304, 51, 91, 129, 257, 513, 1_100, 1_500, 2_100].map(BigInt);
  await capture('resolve-reports', decisions, async reportId => acceptedResolution(context, reportId, reportId % 2n ? 1n : 2n, reportId % 2n ? 'ActionTaken' : 'Dismissed'));
  await capture('resolve-retries', decisions, async reportId => { const original = moderation.records.get(reportId).resolution.some, reply = ok(await moderator.resolve_report(reportId, original.outcome)); assert.deepEqual(reply, original); return reply; });
  error(await moderator.resolve_report(1n, variant('Dismissed')), 'Conflict');
  const before = await moderation.snapshot(as), stages = [
    ['report-rollback', 'probe_report_then_trap', () => as(userPrincipal(5n)).probe_report_then_trap(1n, variant('Spam'))],
    ['resolution-rollback', 'probe_resolve_then_trap', () => moderator.probe_resolve_then_trap(2n, variant('ActionTaken'))],
  ];
  for (const [name, method, invoke] of stages) { const measured = await traceCall(session, {canisterId: id, label: name, invoke: async () => assert.rejects(invoke, /rollback|trap/i)});
    assert.equal(measured.summary.rows.filter(row => row.function === `canister_update ${method}` && row.disposition.state === 'discarded').length, 1); assert.deepEqual(await moderation.snapshot(as), before);
    result.lifecycle.push({name, status: 'PASS', tracePath: measured.tracePath, summary: measured.summary}); }
  const keep = await traceCall(session, {canisterId: id, label: 'populated-keep', invoke: () => session.pic.upgradeCanister({canisterId: id, sender: controller, wasm: gzipSync(wasm), arg: init, upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}})});
  assert.deepEqual(await moderation.snapshot(as), before); result.lifecycle.push({name: 'populated-keep', status: 'PASS', tracePath: keep.tracePath, summary: keep.summary});
  const fresh = await acceptedReport(context, 5n, 1n, 'Other'); assert.equal(fresh.id, 2_305n); await acceptedResolution(context, fresh.id, 2n, 'Dismissed');
  result.lifecycle.push({name: 'fresh-report-resolution-after-keep', status: 'PASS'}); result.accuracy = await moderation.verify(as);
  result.final = await inspectCanister(session, id, {sender: controller, label: 'final'}); assert.deepEqual(await hostReceipt(), result.host); await verifyBuild(manifestPath);
  result.status = 'PASS'; result.hostMillis = performance.now() - started; await save(join(output, 'result.json'), result); console.log(JSON.stringify({status: 'PASS', output, rows: result.rows.length, hostMillis: result.hostMillis}));
} catch (error) { result.status = 'FAIL'; result.error = String(error.stack ?? error); await save(join(output, 'failure.json'), result); throw error; }
finally { if (session) await session.shutdown(); }
