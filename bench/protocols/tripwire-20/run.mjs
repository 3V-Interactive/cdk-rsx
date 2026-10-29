#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {appendFile, mkdir, readFile, readdir, stat, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession, traceCall, PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {codecs, candidPackageReceipt, tripwireContracts, encodeTripwire, decodeTripwire} from './codecs.mjs';
import {METHODS, BOUNDARIES, describe, fnv, packedRows, pattern, scenario, sha256, validateResponse} from './oracles.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const SDK_REVISION = '2b4884840bb97e8851d8d8a4b4a3203848e83606';
const CODECS = Object.freeze(['tripwire', 'wire', 'candid']);
const OBJDUMP_SHA256 = 'b3b369698d79ee6f732748b7ad94ca5893c50fb1f39af61ffc136ab02ee0f9b4';
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const digest = raw => ({bytes: raw.length, sha256: sha256(raw)});
function stats(values) {
  const items = values.map(BigInt), total = items.reduce((sum, value) => sum + value, 0n), count = BigInt(items.length);
  assert.ok(count > 0n);
  const fraction = ((total % count) * 100_000_000n / count).toString().padStart(8, '0').replace(/0+$/, '');
  return {samples: items.length, total, min: items.reduce((a, b) => a < b ? a : b), max: items.reduce((a, b) => a > b ? a : b),
    mean: (total / count).toString() + (fraction ? '.' + fraction : ''), meanNumerator: total, meanDenominator: items.length};
}
async function objdumpTool(path) {
  path = resolve(path); const binary = await readFile(path); assert.equal(sha256(binary), OBJDUMP_SHA256);
  const version = spawnSync(path, ['--version'], {encoding: 'utf8'}); assert.equal(version.status, 0, version.stderr); assert.equal(version.stdout.trim(), '1.0.36');
  return {path, version: version.stdout.trim(), ...digest(binary)};
}
async function sectionSizes(selected, tool, output) {
  const stem = selected.manifestPath.slice(0, -'.manifest.json'.length), result = {};
  for (const [name, suffix] of [['prepared', '.wasm'], ['raw', '.raw.wasm']]) {
    const path = stem + suffix, inspected = spawnSync(tool.path, ['-h', path], {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
    assert.equal(inspected.status, 0, inspected.stderr);
    const text = inspected.stdout + inspected.stderr;
    const match = text.match(/^\s*Code start=0x([0-9a-f]+) end=0x([0-9a-f]+) \(size=0x([0-9a-f]+)\) count: (\d+)\s*$/m);
    assert.ok(match, 'Official WABT output omitted Code section');
    const sectionBytes = Number.parseInt(match[3], 16); assert.equal(Number.parseInt(match[2], 16) - Number.parseInt(match[1], 16), sectionBytes);
    const receiptPath = join(output, 'size-inspection', `${selected.codec}-${name}.txt`);
    await writeFile(receiptPath, text, {flag: 'wx'});
    result[name] = {codeSectionBytes: sectionBytes, functionBodies: Number(match[4]), outputPath: receiptPath, output: digest(Buffer.from(text)), tool};
  }
  selected.receipt.codeSectionBytes = {raw: result.raw.codeSectionBytes, prepared: result.prepared.codeSectionBytes};
  selected.receipt.codeSectionScope = 'Code-section payload bytes parsed from pinned official WABT wasm-objdump -h output; complete output retained.';
  selected.receipt.sectionInspection = result;
  return result;
}

async function artifact(path, codec) {
  path = resolve(path);
  if ((await stat(path)).isDirectory()) {
    const manifests = (await readdir(path)).filter(name => name.endsWith('.manifest.json'));
    assert.equal(manifests.length, 1); path = join(path, manifests[0]);
  } else if (path.endsWith('.wasm')) path = path.slice(0, -5) + '.manifest.json';
  assert.ok(path.endsWith('.manifest.json'));
  const checked = await verifyFrozenArtifact(path), stem = path.slice(0, -'.manifest.json'.length);
  const get = suffix => {const raw = checked.outputs.get(stem + suffix); assert.ok(raw, `Missing ${suffix}`); return raw;};
  const iface = JSON.parse(get('.wire.json')), inspected = JSON.parse(get('.inspect.json'));
  const methods = iface.methods.map(method => method.name).sort();
  const rawMethods = Object.keys(inspected.raw_methods).filter(name => !name.startsWith('<cdk-rsx internal>')).sort();
  assert.deepEqual(methods, codec === 'wire' ? METHODS : []);
  assert.deepEqual(rawMethods, codec === 'tripwire' || codec === 'candid' ? METHODS : []);
  for (const method of iface.methods) {assert.equal(method.mode, 'update'); assert.equal(method.requestBytes, 2 * 1024 * 1024);}
  for (const method of rawMethods) assert.equal(inspected.raw_methods[method], 'update');
  assert.deepEqual([...checked.manifest.features].sort(), codec === 'empty' ? ['default'] : ['default', codec].sort());
  const wasm = get('.wasm'), rawWasm = get('.raw.wasm');
  return {codec, wasm, iface, runtimePath: stem + '.wire.runtime.mjs', moduleHash: sha256(wasm), manifestPath: path,
    receipt: {codec, manifestPath: path, manifest: digest(await readFile(path)), preparedWasm: digest(wasm), rawWasm: digest(rawWasm),
      rawMethods: inspected.raw_methods, features: checked.manifest.features, commit: checked.manifest.commit, sourceFiles: checked.sourceFiles,
      filesChecked: checked.filesChecked, operators: inspected.operators, simdOperators: inspected.simd_operators,
      codeSectionBytes: inspected.code_section_bytes ?? null,
      codeSectionScope: inspected.code_section_bytes === undefined ? 'Canonical official wasm-parser inspection exposes operators, not raw code-section byte length; not measured.' : 'Canonical official parser inspection.',
      sourceVerification: 'Frozen canonical source archive and all artifact outputs verified by exact byte hashes; no rebuilt or relocated source claim.'}};
}
async function sources() {
  const files = ['run.mjs', 'codecs.mjs', '../tripwire-codec.mjs', 'oracles.mjs', 'README.md', 'CONTRACT.md',
    '../../nyxus-graph/artifacts.mjs', '../../minima-graph/measurement.mjs', '../../minima/measurement.mjs',
    '../../minima/pic-http.mjs', '../../minima-writes/executions.mjs',
    '../../../tests/pocketic/binary.mjs', '../../../tests/pocketic/verify-build.mjs',
    '../../../tests/pocketic/wire-client.mjs', '../../../tests/pocketic/wire-runtime.mjs',
    '../../../tests/pocketic/.generated/wire-runtime.mjs', '../../../tests/pocketic/.generated/wire-codec.mjs',
    '../../../tests/pocketic/package.json', '../../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(files.map(async name => {
    const path = resolve(HERE, name); return [name, {path, ...digest(await readFile(path))}];
  })));
}
const rotate = amount => CODECS.map((_, index) => CODECS[(index + amount) % CODECS.length]);
function summarize(rows) {
  const fields = ['instructions', 'heapPageFees', 'accessPageFees', 'dirtyPageFees', 'accessedHeapRegions', 'dirtyHeapRegions', 'requestBytes', 'replyBytes'];
  return METHODS.flatMap(method => CODECS.map(codec => {
    const selected = rows.filter(row => row.method === method && row.codec === codec);
    const initial = selected.filter(row => row.phase === 'initial-suite');
    const steady = selected.filter(row => row.phase === 'steady');
    assert.equal(initial.length, 1); assert.equal(steady.length, 8);
    return {method, codec, initialPass: initial[0], steady: Object.fromEntries(fields.map(field => [field, stats(steady.map(row => row[field]))]))};
  }));
}

export async function hostSelfTest(layoutPath) {
  assert.equal(METHODS.length, 20); assert.equal(BOUNDARIES.length, 9);
  assert.equal(fnv(new TextEncoder().encode('hello')), 0xa430d84680aabd0bn);
  assert.deepEqual(Array.from(pattern(4, 0)), [3, 20, 37, 54]);
  assert.equal(new DataView(packedRows(1).buffer).getBigUint64(8, true), 11n);
  assert.equal(scenario('case01', 8).expected, 0n);
  assert.equal(scenario('case02', 0).expected.accepted, false);
  for (const method of METHODS) {
    const test = scenario(method, 0); validateResponse(test, test.expected);
    assert.ok(test.input !== undefined); assert.ok(test.expected !== undefined);
  }
  if (layoutPath) {
    const manifest = JSON.parse(await readFile(layoutPath, 'utf8')), layout = tripwireContracts(manifest);
    for (const method of METHODS) {
      const test = scenario(method, 1), input = ['case01', 'case04', 'case05', 'case15', 'case16', 'case17', 'case18'].includes(method) ? {value: test.input} : test.input;
      assert.deepEqual(decodeTripwire(layout.get(method).request, encodeTripwire(layout.get(method).request, input)), input);
    }
  }
  return {status: 'PASS', cases: METHODS.length, candid: await candidPackageReceipt(), layoutChecked: Boolean(layoutPath)};
}

export async function main(argv = process.argv.slice(2)) {
  const args = {};
  for (let index = 0; index < argv.length; index++) {
    const name = argv[index].replace(/^--/, '');
    assert.ok(['tripwire', 'wire', 'candid', 'empty', 'layout', 'out', 'pocket-ic', 'wasm-objdump', 'self-test'].includes(name), `Unknown argument ${argv[index]}`);
    args[name] = name === 'self-test' ? true : argv[++index];
  }
  if (args['self-test']) {console.log(JSON.stringify(await hostSelfTest(args.layout), json, 2)); return;}
  for (const name of ['tripwire', 'wire', 'candid', 'empty', 'layout', 'out']) assert.ok(args[name], `Missing --${name}`);
  const output = resolve(args.out); await mkdir(output);
  const rows = [], startup = []; let session, initialSources, loaded;
  try {
    initialSources = await sources(); await save(join(output, 'sources.json'), initialSources);
    loaded = Object.fromEntries(await Promise.all([...CODECS, 'empty'].map(async codec => [codec, await artifact(args[codec], codec)])));
    const layoutBytes = await readFile(resolve(args.layout)), layout = JSON.parse(layoutBytes);
    await writeFile(join(output, 'layout.json'), layoutBytes, {flag: 'wx'});
    const wireRuntime = await import(pathToFileURL(loaded.wire.runtimePath).href);
    const selected = codecs(loaded.wire.iface, layout, wireRuntime);
    const candid = await candidPackageReceipt();
    const objdump = await objdumpTool(args['wasm-objdump'] ?? '/home/devbox/.nix-profile/bin/wasm-objdump');
    await mkdir(join(output, 'size-inspection'));
    for (const selectedArtifact of Object.values(loaded)) await sectionSizes(selectedArtifact, objdump, output);
    await save(join(output, 'artifacts.json'), {sdkRevision: SDK_REVISION, artifacts: Object.fromEntries(Object.entries(loaded).map(([codec, data]) => [codec, data.receipt])),
      tripwireLayout: {path: resolve(args.layout), ...digest(layoutBytes)}, candidHost: candid,
      codecLabels: {tripwire: 'SDK Tripwire at frozen SDK revision', wire: 'Published ic-wire 0.7.21, ordinary typed SDK path', candid: 'SDK Candid 0.10.38 optimized cache; host @dfinity/candid 3.4.3'},
      sizeScope: 'Separate 20-endpoint single-codec images and identical empty-feature control. Raw/prepared uncompressed byte sizes; no mixed-codec image.'});
    process.env.CDK_RSX_BENCH_TMPDIR ??= '/dev/shm/tw20';
    session = await createSession({outputDir: output, ...(args['pocket-ic'] ? {binaryPath: args['pocket-ic']} : {})});
    const canisters = {};
    for (const codec of CODECS) {
      const canisterId = await session.pic.createCanister({cycles: 100_000_000_000_000_000n});
      await session.pic.installCode({canisterId, wasm: loaded[codec].wasm, arg: new Uint8Array()});
      canisters[codec] = canisterId;
      const test = {...scenario('case01', 4), numericBoundary: '73', input: 73n, expected: 74n}, request = selected[codec].encode(test.method, test.input);
      const reply = new Uint8Array(await session.pic.updateCall({canisterId, method: test.method, arg: request}));
      validateResponse(test, selected[codec].decode(test.method, reply));
      startup.push({codec, method: test.method, numericBoundary: test.numericBoundary, request: digest(request), reply: digest(reply),
        includedInMeasurements: false, scope: 'Exactly one physical startup update before tracing; this does not make later shared shapes globally cold.'});
    }
    await save(join(output, 'startup.json'), startup);
    const order = [];
    const schedule = [
      ...METHODS.map((_, caseIndex) => ({caseIndex, repetition: 0})),
      ...METHODS.flatMap((_, caseIndex) => Array.from({length: 8}, (_, index) => ({caseIndex, repetition: index + 1}))),
    ];
    for (const {caseIndex, repetition} of schedule) {
        const method = METHODS[caseIndex], test = scenario(method, repetition), phase = repetition === 0 ? 'initial-suite' : 'steady';
        const codecOrder = rotate(caseIndex + repetition); order.push({phase, repetition, method, codecs: codecOrder});
        for (const codec of codecOrder) {
          const request = selected[codec].encode(method, test.input); assert.ok(request.length <= 2 * 1024 * 1024);
          let reply;
          const captured = await traceCall(session, {canisterId: canisters[codec], label: `${phase}-${method}-r${repetition}-${codec}`, expectedCalls: 1,
            invoke: async () => {reply = new Uint8Array(await session.pic.updateCall({canisterId: canisters[codec], method, arg: request}));}});
          validateResponse(test, selected[codec].decode(method, reply));
          const measured = logicalExecutions(captured, {method, calls: 1, moduleHash: loaded[codec].moduleHash});
          assert.equal(measured.attemptAccounting.physicalAttempts, 1, 'Contract requires one physical update execution per recorded sample');
          const call = measured.perCall[0], access = call.accessedHeapRegions, dirty = call.dirtyHeapRegions;
          assert.equal(call.heapPageFees, 80_000n * (access + dirty), 'Pinned server page fees must equal recorded access plus dirty charges');
          const row = {phase, repetition, method, codec, seed: test.seed, seeds: test.seeds, numericBoundary: test.numericBoundary,
            logicalInput: describe(test.input), logicalResult: describe(test.expected), request: digest(request), reply: digest(reply), requestBytes: request.length, replyBytes: reply.length,
            instructions: call.instructions, heapPageFees: call.heapPageFees, accessPageFees: 80_000n * access, dirtyPageFees: 80_000n * dirty,
            accessedHeapRegions: access, dirtyHeapRegions: dirty, attemptCount: call.attemptCount, semanticEquality: 'PASS-full-response',
            cycleDebit: captured.metadata.cycleDebit, tracePath: captured.tracePath, rawTrace: {sha256: captured.metadata.rawSha256, bytes: captured.metadata.rawBytes},
            traceReceiptPath: join(dirname(captured.tracePath), 'receipt.json'), attemptAccounting: measured.attemptAccounting,
            scope: phase === 'initial-suite' ? 'Recorded first suite pass after one startup update; shared shapes and codec caches may already be warm. Complete physical update instructions and page fees.' :
              'One complete physical replicated update, including decoder/header admission, selected business work, actual framed reply encoding, cleanup and page fees. No observer queries or body-counter substitution.'};
          rows.push(row); await appendFile(join(output, 'rows.ndjson'), JSON.stringify(row, json) + '\n');
          console.log(`${phase} ${method} r${repetition} ${codec}: ${call.instructions} instructions, ${request.length}/${reply.length} request/reply bytes`);
        }
    }
    await save(join(output, 'order.json'), order);
    assert.deepEqual(await sources(), initialSources, 'Runner/helper sources changed during the run');
    assert.deepEqual(await candidPackageReceipt(), candid, 'Candid host package changed during run');
    assert.deepEqual(await objdumpTool(objdump.path), objdump, 'WABT tool changed during run');
    assert.deepEqual(digest(await readFile(resolve(args.layout))), digest(layoutBytes), 'Native layout manifest changed during run');
    assert.equal(rows.length, 540);
    const result = {status: 'PASS', sdkRevision: SDK_REVISION, serverSha256: PINNED_POCKET_IC_SHA256,
      recordedPhysicalUpdates: rows.length, startupPhysicalUpdates: startup.length, initialSuiteScope: 'First suite pass, not a globally cold codec/type measurement.',
      cases: summarize(rows), rows, sizeDeltasFromEmpty: Object.fromEntries(CODECS.map(codec => [codec, {
        preparedWasmBytes: loaded[codec].receipt.preparedWasm.bytes - loaded.empty.receipt.preparedWasm.bytes,
        rawWasmBytes: loaded[codec].receipt.rawWasm.bytes - loaded.empty.receipt.rawWasm.bytes,
        preparedCodeBytes: loaded[codec].receipt.codeSectionBytes.prepared - loaded.empty.receipt.codeSectionBytes.prepared,
        rawCodeBytes: loaded[codec].receipt.codeSectionBytes.raw - loaded.empty.receipt.codeSectionBytes.raw,
      }])), sizeArtifacts: Object.fromEntries(Object.entries(loaded).map(([codec, data]) => [codec, data.receipt])),
      scope: 'Matched full logical requests/results and selected work; 20 cases, separate codec images, one initial suite pass and eight steady physical updates per case per codec.'};
    await save(join(output, 'result.json'), result);
    console.log(JSON.stringify({status: 'PASS', recordedPhysicalUpdates: rows.length, startupPhysicalUpdates: startup.length}, json, 2));
    return result;
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error), stack: error.stack, rowsCompleted: rows.length, startup, lastCompleted: rows.at(-1) ?? null});
    throw error;
  } finally {if (session) await session.shutdown();}
}
if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) await main();
