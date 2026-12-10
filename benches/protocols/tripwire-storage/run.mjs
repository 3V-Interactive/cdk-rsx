#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, readdir, stat, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession, traceCall, inspectCanister, PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {normalizeRecordPrototypes} from '../tripwire-20/oracles.mjs';
import {parseLayout, encodeUpload, decodeAck, pattern} from './codec.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const CODECS = ['wire', 'tripwire'], ENGINES = ['nyxus', 'hylix'], SIZES = [32, 4096, 32768, 262144, 1048576];
const COMMON = ['delete_hylix', 'delete_nyxus', 'read_hylix', 'read_nyxus'];
const UPLOADS = ['upload_hylix', 'upload_hylix_trap', 'upload_nyxus', 'upload_nyxus_trap'];
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const digest = bytes => ({bytes: bytes.length, sha256: sha256(bytes)});
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

async function artifact(path, codec) {
  path = resolve(path);
  if ((await stat(path)).isDirectory()) {
    const files = (await readdir(path)).filter(name => name.endsWith('.manifest.json'));
    assert.equal(files.length, 1); path = join(path, files[0]);
  } else if (path.endsWith('.wasm')) path = path.slice(0, -5) + '.manifest.json';
  assert.ok(path.endsWith('.manifest.json'));
  const checked = await verifyFrozenArtifact(path), stem = path.slice(0, -'.manifest.json'.length);
  const get = suffix => {const raw = checked.outputs.get(stem + suffix); assert.ok(raw, `Missing ${suffix}`); return raw;};
  const iface = JSON.parse(get('.wire.json')), inspected = JSON.parse(get('.inspect.json'));
  const applicationMethods = iface.methods.filter(method => method.name !== 'set_dispatch_paused');
  const typed = applicationMethods.map(method => method.name).sort();
  const raw = Object.keys(inspected.raw_methods).filter(name => !name.startsWith('<cdk-rsx internal>')).sort();
  assert.deepEqual(typed, [...COMMON, ...(codec === 'wire' ? UPLOADS : [])].sort());
  assert.deepEqual(raw, codec === 'tripwire' ? UPLOADS : []);
  for (const method of applicationMethods) assert.equal(method.mode, method.name.startsWith('read_') ? 'query' : 'update');
  for (const method of UPLOADS) {
    if (codec === 'wire') assert.equal(iface.methods.find(item => item.name === method).requestBytes, 2 * 1024 * 1024);
    else assert.equal(inspected.raw_methods[method], 'update');
  }
  assert.ok(checked.manifest.features.includes(codec));
  assert.ok(!checked.manifest.features.includes(codec === 'wire' ? 'tripwire' : 'wire'));
  const wasm = get('.wasm');
  const runtime = await import(pathToFileURL(stem + '.wire.runtime.mjs').href);
  const methods = new Map(iface.methods.map(method => [method.name, runtime.createMethodCodec(method, iface.types)]));
  const constructor = Object.hasOwn(iface, 'constructor') && iface.constructor;
  const init = !constructor || constructor.request.k === 'unit' ? new Uint8Array() : runtime.createPayloadCodec({
    schema:constructor.request, bytes:constructor.requestBytes, nodes:constructor.requestNodes,
    depth:constructor.requestDepth}, iface.types).encode([null]);
  const sdkSources = checked.manifest.sources.filter(record => record.path.includes('/cdk-rsx/'))
    .map(record => ({path: record.path.split('/cdk-rsx/')[1], bytes: record.bytes, sha256: record.sha256}))
    .sort((a, b) => a.path.localeCompare(b.path));
  assert.ok(sdkSources.length > 0, 'Canonical artifact must identify its SDK sources');
  return {codec, wasm, methods, init, sdkSources, moduleHash: sha256(wasm),
    receipt: {manifestPath: path, manifest: digest(await readFile(path)), preparedWasm: digest(wasm), rawWasm: digest(get('.raw.wasm')),
      features: checked.manifest.features, commit: checked.manifest.commit, filesChecked: checked.filesChecked, sourceFiles: checked.sourceFiles,
      rawMethods: inspected.raw_methods, typedMethods: iface.methods.map(method => ({name: method.name, mode: method.mode, requestBytes: method.requestBytes})),
      sdkSourceSet: {files: sdkSources.length, sha256: sha256(Buffer.from(JSON.stringify(sdkSources)))},
      sourceVerification: 'Exact canonical frozen source archive and all artifact output hashes verified.'}};
}

async function sourceReceipts() {
  const files = ['run.mjs', 'codec.mjs', '../tripwire-codec.mjs', 'CONTRACT.md', '../tripwire-20/oracles.mjs', '../../nyxus-graph/artifacts.mjs',
    '../../minima-graph/measurement.mjs', '../../minima/measurement.mjs', '../../minima/pic-http.mjs',
    '../../minima-writes/executions.mjs', '../../../tests/pocketic/binary.mjs', '../../../tests/pocketic/verify-build.mjs',
    '../../../tests/pocketic/wire-client.mjs', '../../../tests/pocketic/wire-runtime.mjs',
    '../../../tests/pocketic/.generated/wire-runtime.mjs', '../../../tests/pocketic/.generated/wire-codec.mjs',
    '../../../tests/pocketic/package.json', '../../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(files.map(async name => [name, {path: resolve(HERE, name), ...digest(await readFile(resolve(HERE, name)))}])));
}

function averages(values) {
  const selected = values.map(BigInt), count = BigInt(selected.length), total = selected.reduce((sum, value) => sum + value, 0n);
  assert.ok(count > 0n);
  return {samples: selected.length, total, min: selected.reduce((a, b) => a < b ? a : b), max: selected.reduce((a, b) => a > b ? a : b),
    meanNumerator: total, meanDenominator: selected.length, mean: `${total / count}.${((total % count) * 1000000n / count).toString().padStart(6, '0')}`};
}

export async function main(argv = process.argv.slice(2)) {
  const args = {};
  for (let index = 0; index < argv.length; index++) {
    const key = argv[index].replace(/^--/, '');
    assert.ok(['wire', 'tripwire', 'layout', 'out', 'pocket-ic', 'sdk-revision'].includes(key), `Unknown ${argv[index]}`);
    args[key] = argv[++index]; assert.ok(args[key], `Missing ${key} value`);
  }
  for (const key of ['wire', 'tripwire', 'layout', 'out', 'sdk-revision']) assert.ok(args[key], `Missing --${key}`);
  assert.match(args['sdk-revision'], /^[0-9a-f]{40}$/);
  const output = resolve(args.out); await mkdir(output);
  const rows = [], startup = [], lifecycle = [], order = [], inspections = [], expected = new Map();
  let session, sources;
  try {
    sources = await sourceReceipts(); await save(join(output, 'sources.json'), sources);
    const loaded = Object.fromEntries(await Promise.all(CODECS.map(async codec => [codec, await artifact(args[codec], codec)])));
    assert.deepEqual(loaded.wire.sdkSources, loaded.tripwire.sdkSources, 'Codec images use different SDK source cohorts');
    const layoutBytes = await readFile(resolve(args.layout)), layout = parseLayout(JSON.parse(layoutBytes));
    await writeFile(join(output, 'layout.json'), layoutBytes, {flag: 'wx'});
    await save(join(output, 'artifacts.json'), {sdkRevision: args['sdk-revision'], artifacts: Object.fromEntries(CODECS.map(codec => [codec, loaded[codec].receipt])),
      layout: {path: resolve(args.layout), ...digest(layoutBytes)}, codecLabels: {wire: 'IC Wire, ordinary typed byte-adapted endpoints', tripwire: 'Scoped Tripwire direct allocator destination / bounded Hylix reader'},
      scope: 'Separate Nyxus+Hylix images, identical private module tree/provider setup; no Candid or mixed upload codec image.'});
    process.env.CDK_RSX_BENCH_TMPDIR ??= '/dev/shm/tws';
    session = await createSession({outputDir: output, ...(args['pocket-ic'] ? {binaryPath: args['pocket-ic']} : {})});
    const canisters = {};
    for (const codec of CODECS) {
      canisters[codec] = await session.pic.createCanister({cycles: 100_000_000_000_000_000n});
      await session.pic.installCode({canisterId: canisters[codec], wasm: loaded[codec].wasm, arg: loaded[codec].init});
      inspections.push({codec, phase: 'installed-empty', observation: await inspectCanister(session, canisters[codec], {label: `${codec}-installed-empty`})});
    }
    const uploadArg = (codec, method, input) => codec === 'wire' ? loaded[codec].methods.get(method).encodeRequest([input]) : encodeUpload(layout, input);
    const uploadReply = (codec, method, raw) => normalizeRecordPrototypes(codec === 'wire' ? loaded[codec].methods.get(method).decodeResponse(raw) : decodeAck(layout, raw));
    async function typed(codec, method, value, query = false) {
      const selected = loaded[codec].methods.get(method), request = selected.encodeRequest([value]);
      const reply = new Uint8Array(await session.pic[query ? 'queryCall' : 'updateCall']({canisterId: canisters[codec], method, arg: request}));
      return normalizeRecordPrototypes(selected.decodeResponse(reply));
    }
    async function verify(codec, engine, body, id = 7n) {
      const hasher = createHash('sha256'), receipts = [];
      for (let start = 0; start < body.length; start += 65536) {
        const length = Math.min(65536, body.length - start);
        const result = await typed(codec, `read_${engine}`, {request_id: id, start, len: length}, true);
        assert.equal(result.found, true); assert.equal(result.total, BigInt(body.length));
        const data = new Uint8Array(result.data); assert.deepEqual(data, body.subarray(start, start + length));
        hasher.update(data); receipts.push({start, length, ...digest(data)});
      }
      const actual = hasher.digest('hex'); assert.equal(actual, sha256(body));
      return {status: 'PASS-every-byte', bytes: body.length, sha256: actual, queries: receipts,
        scope: 'Bounded readback queries completed after trace capture, excluded from upload measurements.'};
    }
    for (const codec of CODECS) {
      const input = {request_id: 999n, user_id: 42n, body: pattern(32, 73)}, method = 'upload_nyxus', request = uploadArg(codec, method, input);
      const raw = new Uint8Array(await session.pic.updateCall({canisterId: canisters[codec], method, arg: request}));
      assert.deepEqual(uploadReply(codec, method, raw), {accepted: true, request_id: 999n, len: 32n});
      await verify(codec, 'nyxus', input.body, 999n);
      assert.equal(await typed(codec, 'delete_nyxus', 999n), true);
      startup.push({codec, method, id: '999', request: digest(request), reply: digest(raw), includedInMeasurements: false});
    }
    await save(join(output, 'startup.json'), startup);
    for (const [engineIndex, engine] of ENGINES.entries()) {
      for (const [sizeIndex, size] of SIZES.entries()) {
        for (const codec of CODECS) {
          await typed(codec, `delete_${engine}`, 7n);
          const missing = await typed(codec, `read_${engine}`, {request_id: 7n, start: 0, len: 0}, true);
          assert.deepEqual(missing, {found: false, total: 0n, data: new Uint8Array()});
        }
        for (let repetition = 0; repetition <= 8; repetition++) {
          const phase = repetition === 0 ? 'first-insert' : 'replacement', seed = (engineIndex * 37 + sizeIndex * 11 + repetition) & 255;
          const body = pattern(size, seed), method = `upload_${engine}`, input = {request_id: 7n, user_id: 42n, body};
          const selectedOrder = (engineIndex + sizeIndex + repetition) % 2 ? [...CODECS].reverse() : CODECS;
          order.push({engine, size, repetition, phase, codecs: selectedOrder});
          for (const codec of selectedOrder) {
            const request = uploadArg(codec, method, input); let reply;
            const captured = await traceCall(session, {canisterId: canisters[codec], label: `${engine}-${size}-${phase}-r${repetition}-${codec}`, expectedCalls: 1,
              invoke: async () => {reply = new Uint8Array(await session.pic.updateCall({canisterId: canisters[codec], method, arg: request}));}});
            assert.deepEqual(uploadReply(codec, method, reply), {accepted: true, request_id: 7n, len: BigInt(size)});
            const measured = logicalExecutions(captured, {method, calls: 1, moduleHash: loaded[codec].moduleHash}), call = measured.perCall[0];
            assert.equal(call.committedHeapPageFees, 80000n * (call.accessedHeapRegions + call.dirtyHeapRegions));
            const verification = await verify(codec, engine, body); expected.set(`${codec}:${engine}`, {body, seed});
            let memory = null;
            if (repetition === 0 || repetition === 8) {
              const observation = await inspectCanister(session, canisters[codec], {label: `${codec}-${engine}-${size}-${phase}`});
              memory = observation.status.memory_metrics;
              inspections.push({codec, engine, size, repetition, phase, observation});
            }
            const row = {codec, engine, size, repetition, phase, seed, id: '7', request: digest(request), reply: digest(reply), requestBytes: request.length, replyBytes: reply.length,
              instructions: call.instructions, heapPageFees: call.heapPageFees, committedAccessPageFees: 80000n * call.accessedHeapRegions, committedDirtyPageFees: 80000n * call.dirtyHeapRegions,
              accessedHeapRegions: call.accessedHeapRegions, dirtyHeapRegions: call.dirtyHeapRegions, attemptCount: call.attemptCount,
              cycleDebit: captured.metadata.cycleDebit, tracePath: captured.tracePath, rawTrace: {sha256: captured.metadata.rawSha256, bytes: captured.metadata.rawBytes},
              traceReceiptPath: join(dirname(captured.tracePath), 'receipt.json'), attemptAccounting: measured.attemptAccounting, verification, memory,
              scope: 'One complete logical replicated upload including every discarded attempt: request admission/copy, final destination allocation, payload writes, replacement retirement, Store publication, reply and cleanup. Access/dirty component fields describe committed regions; total instructions/page counters retain discarded work. Verification/deletion excluded.'};
            rows.push(row); await appendFile(join(output, 'rows.ndjson'), JSON.stringify(row, json) + '\n');
            console.log(`${engine} ${size} ${phase} r${repetition} ${codec}: ${call.instructions} instructions; every stored byte verified`);
          }
        }
      }
    }
    for (const codec of CODECS) {
      await session.pic.upgradeCanister({canisterId: canisters[codec], wasm: loaded[codec].wasm, arg: new Uint8Array(),
        upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
      for (const engine of ENGINES) {
        const old = expected.get(`${codec}:${engine}`);
        lifecycle.push({codec, engine, kind: 'same-artifact-KEEP', verification: await verify(codec, engine, old.body)});
        const method = `upload_${engine}_trap`, input = {request_id: 7n, user_id: 42n, body: pattern(4097, 223)}, request = uploadArg(codec, method, input);
        await assert.rejects(() => session.pic.updateCall({canisterId: canisters[codec], method, arg: request}), /intentional storage rollback/);
        lifecycle.push({codec, engine, kind: 'post-Store-frame-trap-rollback', attemptedRequest: digest(request), verification: await verify(codec, engine, old.body)});
        const rejectedMethod = `upload_${engine}`, rejected = {request_id: 7n, user_id: 0n, body: pattern(65536, 91)};
        const raw = new Uint8Array(await session.pic.updateCall({canisterId: canisters[codec], method: rejectedMethod, arg: uploadArg(codec, rejectedMethod, rejected)}));
        assert.deepEqual(uploadReply(codec, rejectedMethod, raw), {accepted: false, request_id: 7n, len: 0n});
        lifecycle.push({codec, engine, kind: 'business-rejection-preserves-old-owner', verification: await verify(codec, engine, old.body)});
      }
    }
    assert.equal(rows.length, 180); assert.equal(startup.length, 2);
    assert.equal(rows.filter(row => row.phase === 'first-insert').length, 20);
    assert.equal(rows.filter(row => row.phase === 'replacement').length, 160);
    assert.deepEqual(await sourceReceipts(), sources, 'Runner sources changed during measurement');
    assert.equal(sha256(await readFile(resolve(args.layout))), sha256(layoutBytes), 'Layout changed during measurement');
    const fields = ['instructions', 'heapPageFees', 'committedAccessPageFees', 'committedDirtyPageFees', 'requestBytes', 'replyBytes'];
    const cohorts = ENGINES.flatMap(engine => SIZES.flatMap(size => CODECS.map(codec => {
      const selected = rows.filter(row => row.engine === engine && row.size === size && row.codec === codec);
      const first = selected.filter(row => row.phase === 'first-insert'), replacement = selected.filter(row => row.phase === 'replacement');
      assert.equal(first.length, 1); assert.equal(replacement.length, 8);
      return {engine, size, codec, firstInsert: first[0], replacements: Object.fromEntries(fields.map(field => [field, averages(replacement.map(row => row[field]))]))};
    })));
    const result = {status: 'PASS', sdkRevision: args['sdk-revision'], serverSha256: PINNED_POCKET_IC_SHA256,
      measuredUploads: rows.length, firstInserts: 20, replacements: 160, excludedStartupUploads: startup.length, cohorts, rows, lifecycle, inspections,
      images: Object.fromEntries(CODECS.map(codec => [codec, loaded[codec].receipt])),
      scope: 'Matched final-storage uploads on private Nyxus and Hylix owners. First insert is domain-absent, not globally cold. Whole physical update costs; exact full-byte readback, same-artifact KEEP and trap rollback verified outside measured calls.'};
    await save(join(output, 'order.json'), order); await save(join(output, 'lifecycle.json'), lifecycle); await save(join(output, 'inspection.json'), inspections); await save(join(output, 'result.json'), result);
    console.log(JSON.stringify({status: 'PASS', measuredUploads: rows.length, lifecycleChecks: lifecycle.length}, json, 2));
    return result;
  } catch (error) {
    await save(join(output, 'failure.json'), {message: String(error), stack: error.stack, completedRows: rows.length}).catch(() => {});
    throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(error => {console.error(error); process.exitCode = 1;});
}
