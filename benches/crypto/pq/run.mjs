#!/usr/bin/env node
// Every update carries all public keys, messages and signatures. No staged input.
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {runtimeSourceUrls} from '../../../tests/pocketic/wire-runtime.mjs';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {gzipSync} from 'node:zlib';
import {createSession, inspectCanister} from '../../minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../../tests/pocketic/wire-client.mjs';
import {loadPqArtifact, sha} from '../artifacts.mjs';
import {traceDeltaCall} from '../delta-capture.mjs';
import {execution, committedDelta, profile, symbolize} from '../profile.mjs';
import {schemes, messageBytes, validateCorpus, width} from './corpus.mjs';

const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const list = (option, allowed) => {
  const values = option.split(',');
  assert.ok(values.every(value => allowed.includes(value)) && new Set(values).size === values.length, option);
  return values;
};
const regions = ranges => ranges.reduce((n, [a, b]) => n + Number(b) - Number(a), 0);
const names = ['ml', 'lean', 'slh', 'xmss'];

export function challenge(scheme, records, pattern) {
  const bytes = Buffer.from(records), stride = width(scheme);
  const verdicts = new Uint8Array(bytes.length / stride);
  assert.equal(bytes.length, verdicts.length * stride);
  assert.ok(['valid', 'invalid', 'mixed', 'early'].includes(pattern));
  for (let i = 0; i < verdicts.length; i++) {
    if (pattern === 'valid' || (pattern === 'mixed' && i % 2 === 0)) {
      verdicts[i] = 1;
      continue;
    }
    const start = i * stride + scheme.pk + messageBytes;
    const end = (i + 1) * stride - 1;
    if (pattern === 'early') {
      // ML-DSA malformed last hint endpoint or upstream-checked first WOTS+C counter.
      if (scheme.id === 0) bytes[end] = 255;
      else if (scheme.id === 1) bytes[start + 18 + 16 * 198 + 3] ^= 1;
      else throw new Error('No qualified early mutation for this scheme');
    } else bytes[scheme.id === 0 ? start : end] ^= 1;
  }
  return {bytes, verdicts};
}

async function corpus(dir, output, scheme, population, count) {
  const identical = population === 'identical';
  const base = names[scheme.id] + '-' + (identical ? 'distinct' : population);
  const source = await readFile(join(dir, base));
  const size = width(scheme);
  assert.ok(source.length % size === 0 && source.length >= (identical ? 1 : count) * size, base);
  const records = identical ? Buffer.alloc(count * size, source.subarray(0, size)) : source.subarray(0, count * size);
  const counts = validateCorpus(scheme, records, population);
  if (scheme.id === 1 && population === 'distinct') {
    const known = await readFile(new URL('../cases/src/lean_sphincs/distinct.bin', import.meta.url));
    assert.deepEqual(records.subarray(0, known.length), known.subarray(0, records.length));
  }
  const file = names[scheme.id] + '-' + population + '-' + count;
  await writeFile(join(output, file), records, {flag: 'wx'});
  return {records, counts, file};
}

export async function main(argv = process.argv.slice(2)) {
  const string = {type: 'string'};
  const {values: opt} = parseArgs({args: argv, options: {
    artifact: string, out: string, corpora: string, 'pocket-ic': string, bits: string,
    schemes: string, batches: string, populations: string, patterns: string, samples: string,
    profiles: {type: 'boolean'}, delta: {type: 'boolean'}, backends: string,
    'scratch-artifact': {type: 'boolean'}, variant: {type: 'string', multiple: true, default: []},
  }});
  assert.ok(opt.artifact && opt.out && opt.corpora && opt['pocket-ic'],
    'run.mjs --artifact DIR --bits 64 --corpora DIR --pocket-ic BINARY --out NEW_DIR');
  const batches = (opt.batches ?? '100').split(',').map(Number);
  assert.ok(batches.every(n => Number.isInteger(n) && n > 0 && n <= 500) && new Set(batches).size === batches.length);
  const samples = Number(opt.samples ?? '1');
  assert.ok(Number.isInteger(samples) && samples >= 1 && samples <= 100);
  const selected = list(opt.schemes ?? [...schemes.keys()].join(','), [...schemes.keys()]);
  const populations = list(opt.populations ?? 'distinct', ['distinct', 'one-key', 'mixed', 'identical']);
  const patterns = list(opt.patterns ?? 'valid', ['valid', 'invalid', 'mixed', 'early']);
  if (opt.variant.length) {
    // Keep the order identical to the leanVM runner, including cold sample zero.
    assert.ok(selected.length === 1 && batches.length === 1 && !opt.profiles);
    assert.deepEqual(populations, ['distinct']);
    assert.deepEqual(patterns, ['valid']);
    assert.ok(samples * (opt.variant.length + 1) <= 100);
  }
  const output = resolve(opt.out), bits = Number(opt.bits ?? 64);
  await mkdir(output);
  let session;
  const rows = [], excluded = [];
  try {
    const sources = {};
    for (const file of ['run.mjs', 'corpus.mjs', '../artifacts.mjs', '../profile.mjs', '../delta-capture.mjs',
      '../../minima-graph/measurement.mjs', '../../minima/measurement.mjs', '../../minima/pic-http.mjs',
      '../../minima-graph/artifacts.mjs', '../../minima-papers/profile.mjs', '../../../tests/pocketic/wire-client.mjs',
      '../../../tests/pocketic/wire-runtime.mjs', '../../../tests/pocketic/package-lock.json']) {
      sources[file] = sha(await readFile(new URL(file, import.meta.url)));
    }
    const runtime = new URL(runtimeSourceUrls[0]);
    const codec = runtime.href.endsWith('.wire.runtime.mjs')
      ? new URL(runtime.href.replace(/runtime\.mjs$/, 'codec.mjs')) : new URL(runtimeSourceUrls[1]);
    for (const url of [runtime, codec]) sources[url.href] = sha(await readFile(url));
    await save(join(output, 'host.json'), {argv, node: process.version, openssl: process.versions.openssl, sources});
    // A fresh scratch build also exposes the original typed update. Leave
    // scratch unconfigured so these comparisons run the ordinary check.
    const artifact = await loadPqArtifact(opt.artifact, bits, opt['scratch-artifact']);
    const transport = gzipSync(artifact.wasm);
    await save(join(output, 'artifact.json'), {...artifact.receipt, wasmBytes: artifact.wasm.length,
      transportSha256: sha(transport), transportBytes: transport.length});
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic']), deltaProfiler: opt.delta});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
    async function call(method, args, data, check, diagnostic = false) {
      const request = encodeWireArgs(artifact.iface, method, args);
      const label = 'r' + String(rows.length).padStart(4, '0');
      let response;
      const measured = await traceDeltaCall(session, {canisterId: id, label, expectedCalls: 1, profile: diagnostic,
        invoke: async () => {
          response = await session.pic.updateCall({canisterId: id, method, arg: request});
          return decodeWireResponse(artifact.iface, method, response);
        }});
      const turn = execution(measured, method);
      assert.ok(['installed_uncompressed_sha256', 'installed_compressed_sha256'].includes(turn.module_hash_kind));
      assert.equal(turn.module_hash, turn.module_hash_kind === 'installed_compressed_sha256'
        ? sha(transport) : artifact.receipt.wasmSha256);
      const reply = measured.value;
      check(reply);
      const row = {label, method, bits, ...data, diagnostic, status: 'PASS',
        body: reply?.body_instructions, checked: reply?.checked, prepared: reply?.prepared_keys,
        verdicts: reply && Array.from(reply.verdicts), instructions: turn.instructions,
        pageInstructions: turn.page_access_instructions, memoryComplete: !turn.detail_truncated &&
          turn.attempt.memory_details_available && turn.dirty_pages_tracked && turn.stable_pages_tracked,
        heapAccessed: regions(turn.accessed_pages), heapDirty: regions(turn.dirty_pages),
        stableAccessed: regions(turn.stable_accessed_pages), stableDirty: regions(turn.stable_dirty_pages),
        heapSize: turn.wasm_memory_size, stableSize: turn.stable_memory_size,
        delta: committedDelta(measured, turn), accounting: turn.executionAccounting, attempt: turn.attempt, tracePath: measured.tracePath,
        hostMillis: measured.hostMillis, cycleDebit: measured.metadata.cycleDebit,
        requestBytes: request.length, requestSha256: sha(request), replyBytes: response.length, replySha256: sha(response)};
      if (diagnostic) {
        row.profile = profile(measured);
        row.source = await symbolize(artifact, measured.tracePath, join(output, label + '-source.json'), 'auto');
        const prior = rows.at(-1);
        assert.equal(row.requestSha256, prior.requestSha256);
        assert.deepEqual(row.verdicts, prior.verdicts);
        row.observerDelta = BigInt(row.instructions) - BigInt(prior.instructions);
      }
      rows.push(row);
      await appendFile(join(output, 'rows.jsonl'), JSON.stringify(row, json) + '\n');
      console.log([label, data.name ?? method, data.population, data.count, data.pattern, data.backend,
        row.instructions].filter(value => value !== undefined).join(' '));
    }
    await call('noop', [], {}, () => {});
    const method = 'fresh_verify_pq';
    for (const name of selected) {
      const scheme = schemes.get(name);
      const backends = opt.backends ? list(opt.backends, scheme.backends) : scheme.backends;
      await call(method, [scheme.id, 0, new Uint8Array(width(scheme) - 1)], {name, pattern: 'truncated'},
        r => {assert.equal(r.admitted, false); assert.equal(r.checked, 0); assert.equal(r.verdicts.length, 0);});
      for (const population of populations) for (const count of batches) {
        const input = {name, population, count};
        if (scheme.id === 3 && !['distinct', 'identical'].includes(population)) {
          excluded.push({...input, reason: 'pruned XMSS fixture has one signature per key'}); continue;
        }
        if (count * width(scheme) >= 2 ** 21) {
          excluded.push({...input, reason: 'records alone exceed Wire limit'}); continue;
        }
        const {records, counts, file} = await corpus(opt.corpora, output, scheme, population, count);
        const cohort = [{records, file}];
        for (const dir of opt.variant) {
          const bytes = await readFile(join(dir, 'corpus.bin'));
          assert.equal(bytes.length, records.length);
          assert.ok(!cohort.some(item => item.records.equals(bytes)), 'duplicate variant');
          assert.deepEqual(validateCorpus(scheme, bytes, population), counts);
          const path = file + '-' + cohort.length;
          await writeFile(join(output, path), bytes, {flag: 'wx'});
          cohort.push({records: bytes, file: path});
        }
        for (const pattern of patterns) {
          if (pattern === 'early' && (scheme.id >= 2 || (scheme.id === 1 && (population !== 'distinct' || count > 100)))) {
            excluded.push({...input, pattern, reason: 'no qualified early mutation'}); continue;
          }
          const cases = cohort.map(({records, file}, variant) => {
            const {bytes, verdicts} = challenge(scheme, records, pattern);
            return {bytes, verdicts, detail: {...input, ...counts, file, pattern,
              variant: cohort.length > 1 ? variant : undefined,
              corpusSha256: sha(records), recordsSha256: sha(bytes)}};
          });
          for (const backend of backends) {
            const check = verdicts => r => {
              assert.equal(r.admitted, true);
              assert.equal(r.checked, count);
              assert.equal(r.prepared_keys, scheme.id === 0 && ['prepared', 'paired'].includes(backend) ? counts.keys : 0);
              assert.deepEqual(Uint8Array.from(r.verdicts), verdicts);
              assert.ok(r.body_instructions > 0);
            };
            const args = bytes => [scheme.id, scheme.backends.indexOf(backend), bytes];
            for (let sample = 0; sample < samples * cases.length; sample++) {
              const {bytes, verdicts, detail} = cases[sample % cases.length];
              await call(method, args(bytes), {...detail, backend, sample}, check(verdicts));
            }
            if (opt.profiles) {
              const {bytes, verdicts, detail} = cases[0];
              await call(method, args(bytes), {...detail, backend}, check(verdicts), true);
            }
          }
        }
      }
    }
    assert.ok(rows.some(row => row.checked > 0), 'No admitted measurements');
    await inspectCanister(session, id, {label: 'finished'});
    await save(join(output, 'results.json'), {status: 'PASS', count: rows.length, excluded});
  } catch (error) {
    await save(join(output, 'failure.json'), {error: error.stack, completed: rows.length, excluded});
    throw error;
  } finally {if (session) await session.shutdown();}
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) await main();
