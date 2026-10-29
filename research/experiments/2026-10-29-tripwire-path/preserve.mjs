// Read-only verification and exact evidence copying; never builds or runs guests.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {copyFile, mkdir, readFile, readdir, stat, writeFile} from 'node:fs/promises';
import {basename, dirname, join, relative, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gunzipSync} from 'node:zlib';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');
const source = resolve(process.argv[2] ?? '/dev/shm/tripwire-path-20261029');
const evidence = resolve(process.argv[3] ?? join(here, 'evidence'));
const stage = resolve(process.argv[4] ?? join(here, '.packet-stage'));
const serverHash = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6';
const sdk = {
  run1: '392ad8626d4167fec3d5c0eef7b8b658300174a1',
  uninit1: '78fa70be4f30663a993804c944f2c03675e966b9',
  storage1: 'fe0bd48d72c939c81a5babd545b6d72027561d87',
};
const json = value => JSON.stringify(value, null, 2) + '\n';
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const load = async path => JSON.parse(await readFile(path, 'utf8'));
const copy = async (from, to) => {await mkdir(dirname(to), {recursive: true}); await copyFile(from, to);};
async function hashFile(path) {
  const hash = createHash('sha256');
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest('hex');
}
async function files(path, prefix = '') {
  const result = [];
  for (const entry of await readdir(path, {withFileTypes: true})) {
    const name = join(prefix, entry.name);
    if (entry.isDirectory()) result.push(...await files(join(path, entry.name), name));
    else {assert.ok(entry.isFile(), `nonregular evidence ${name}`); result.push(name);}
  }
  return result.sort();
}
async function verified(path, record) {
  const bytes = await readFile(path);
  assert.equal(bytes.length, record.bytes, path);
  assert.equal(sha(bytes), record.sha256, path);
  return bytes;
}
function decimal(total, count) {
  const scale = 1000000n;
  assert.equal(total * scale % BigInt(count), 0n);
  const value = total * scale / BigInt(count);
  return `${value / scale}.${String(value % scale).padStart(6, '0')}`.replace(/\.?0+$/, '');
}
function summarize(rows, key) {
  const values = rows.map(row => BigInt(row[key]));
  const total = values.reduce((sum, value) => sum + value, 0n);
  return {samples: rows.length, total: String(total), min: String(values.reduce((a, b) => a < b ? a : b)),
    max: String(values.reduce((a, b) => a > b ? a : b)), mean: decimal(total, rows.length),
    meanNumerator: String(total), meanDenominator: rows.length};
}
function validateSummary(expected, rows, key) {
  const actual = summarize(rows, key);
  for (const field of ['samples', 'total', 'min', 'max', 'meanNumerator', 'meanDenominator']) {
    assert.equal(expected[field], actual[field], `${key}.${field}`);
  }
  assert.equal(Number(expected.mean), Number(actual.mean));
  return actual;
}

await mkdir(evidence, {recursive: true});
await mkdir(stage); // Refuse to overwrite an earlier preservation attempt.
const audit = {format: 'tripwire-path-preservation-v1', source, stage, sdk,
  scope: 'Exact source/archive, output, host-pin and trace byte checks. Runtime semantic audits are preserved separately.',
  artifacts: [], hostPins: {}, runs: {}, excludedServerExecutables: []};

for (const name of ['wire', 'tripwire', 'uninit-wire', 'uninit-tripwire', 'storage-wire', 'storage-tripwire']) {
  const directory = join(source, 'artifacts', name);
  const stem = name.startsWith('storage-') ? 'upload' : 'inputpath';
  const manifest = await load(join(directory, `${stem}.manifest.json`));
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  for (const output of manifest.outputs) {
    assert.equal(dirname(output.path), directory);
    await verified(output.path, output);
  }
  const archive = JSON.parse(gunzipSync(await readFile(join(directory, `${stem}.source-archive.json.gz`))));
  const records = new Map(archive.files.map(record => [record.path, record]));
  assert.equal(records.size, manifest.sources.length);
  for (const input of manifest.sources) {
    const record = records.get(relative(archive.recorded_build_root, input.path));
    assert.ok(record, input.path);
    const bytes = Buffer.from(record.contents_base64, 'base64');
    assert.equal(record.bytes, input.bytes);
    assert.equal(bytes.length, input.bytes);
    assert.equal(record.sha256, input.sha256);
    assert.equal(sha(bytes), input.sha256);
  }
  for (const file of await files(directory)) await copy(join(directory, file), join(stage, 'artifacts', name, file));
  audit.artifacts.push({name, sdkRevision: sdk[name.startsWith('storage-') ? 'storage1' : name.startsWith('uninit-') ? 'uninit1' : 'run1'],
    sourceRecordsVerified: manifest.sources.length, outputRecordsVerified: manifest.outputs.length,
    manifest: {bytes: (await stat(join(directory, `${stem}.manifest.json`))).size, sha256: await hashFile(join(directory, `${stem}.manifest.json`))},
    sourceArchiveSha256: await hashFile(join(directory, `${stem}.source-archive.json.gz`)),
    factoryReceiptCommit: manifest.commit, canonicalBuild: manifest.canonicalBuild});
}

const result = {};
for (const run of ['run1', 'uninit1', 'storage1']) {
  const directory = join(source, 'results', run);
  const rows = await load(join(directory, 'result.json'));
  result[run] = rows;
  assert.equal(rows.status, 'PASS');
  assert.equal(rows.serverSha256, serverHash);
  assert.equal(rows.rows.length, run === 'storage1' ? 180 : 384);
  const ndjson = (await readFile(join(directory, 'rows.ndjson'), 'utf8')).trim().split('\n').map(line => JSON.parse(line));
  assert.deepEqual(ndjson, rows.rows);
  for (const row of rows.rows) {
    const receipt = await load(row.traceReceiptPath);
    const compressed = await readFile(row.tracePath);
    const raw = gunzipSync(compressed);
    assert.equal(raw.length, receipt.rawBytes);
    assert.equal(compressed.length, receipt.gzipBytes);
    assert.equal(sha(raw), receipt.rawSha256);
    assert.equal(sha(compressed), receipt.gzipSha256);
    assert.equal(receipt.rawSha256, row.rawTrace.sha256);
    assert.equal(receipt.rawBytes, row.rawTrace.bytes);
    assert.equal(receipt.summary.truncated, false);
    assert.equal(receipt.summary.memoryDetailsComplete, true);
    assert.equal(receipt.summary.instructionTotalsComplete, true);
    assert.equal(receipt.summary.groups.replicated.instructions, row.instructions);
    assert.equal(receipt.cycleDebit, row.cycleDebit);
  }
  const summaries = [];
  for (const cohort of rows.cohorts) {
    const selected = rows.rows.filter(row => run === 'storage1'
      ? row.engine === cohort.engine && row.size === cohort.size && row.codec === cohort.codec && row.phase === 'replacement'
      : row.profile === cohort.profile && row.bodyBytes === cohort.bodyBytes && row.codec === cohort.codec);
    assert.equal(selected.length, 8);
    const sourceSummary = run === 'storage1' ? cohort.replacements : cohort;
    const keys = run === 'storage1'
      ? ['instructions', 'heapPageFees', 'committedAccessPageFees', 'committedDirtyPageFees', 'requestBytes', 'replyBytes']
      : ['instructions', 'heapPageFees', 'accessPageFees', 'dirtyPageFees', 'accessedHeapRegions', 'dirtyHeapRegions', 'requestBytes', 'replyBytes'];
    const checked = Object.fromEntries(keys.map(key => [key, validateSummary(sourceSummary[key], selected, key)]));
    summaries.push({...Object.fromEntries(Object.entries(cohort).filter(([key]) => ['profile', 'bodyBytes', 'codec', 'engine', 'size'].includes(key))),
      ...checked, first: run === 'storage1' ? cohort.firstInsert : cohort.firstRecorded});
  }
  for (const file of await files(directory)) {
    if (file === 'session/pocket-ic') continue;
    await copy(join(directory, file), join(stage, 'results', run, file));
    if (!file.includes('/')) await copy(join(directory, file), join(evidence, 'results', run, file));
  }
  const binary = join(directory, 'session/pocket-ic');
  assert.equal(await hashFile(binary), serverHash);
  const shutdown = await load(join(directory, 'session/shutdown.json'));
  assert.equal(shutdown.temporaryDirectoryRemoved, true);
  assert.equal(shutdown.exitCode, 0);
  audit.excludedServerExecutables.push({run, originalPath: binary, bytes: (await stat(binary)).size, sha256: serverHash, shutdown});
  const pins = await load(join(directory, 'sources.json'));
  const copiedPins = [];
  for (const pin of Object.values(pins)) {
    const location = relative(root, pin.path);
    assert.ok(!location.startsWith('..') && !location.startsWith('/'), pin.path);
    const baseline = join(source, 'baseline-host', location);
    const candidates = run === 'run1' ? [baseline] : [pin.path, baseline];
    let actual;
    for (const candidate of candidates) {
      try {const bytes = await readFile(candidate); if (bytes.length === pin.bytes && sha(bytes) === pin.sha256) {actual = candidate; break;}}
      catch (error) {if (error.code !== 'ENOENT') throw error;}
    }
    assert.ok(actual, `no exact preserved host source for ${run}: ${pin.path}`);
    await copy(actual, join(stage, 'actual-host', run, location));
    copiedPins.push({...pin, copiedFrom: actual, packetPath: join('actual-host', run, location)});
  }
  audit.hostPins[run] = copiedPins;
  audit.runs[run] = {sdkRevision: sdk[run], rows: rows.rows.length, cohorts: summaries,
    resultSha256: await hashFile(join(directory, 'result.json')), actualHostPins: copiedPins.length};
  console.log(`Preserved ${run}: ${rows.rows.length} trace receipts, ${copiedPins.length} exact host pins`);
}

const wireRows = result.run1.rows.filter(row => row.codec === 'wire');
const sameFields = ['instructions', 'heapPageFees', 'accessPageFees', 'dirtyPageFees', 'accessedHeapRegions', 'dirtyHeapRegions', 'cycleDebit', 'requestBytes', 'replyBytes', 'request', 'reply', 'expected'];
for (const row of wireRows) {
  const other = result.uninit1.rows.find(candidate => candidate.codec === 'wire' && candidate.profile === row.profile && candidate.bodyBytes === row.bodyBytes && candidate.repetition === row.repetition);
  for (const field of sameFields) assert.deepEqual(other[field], row[field]);
}
for (const kind of ['rawWasm', 'preparedWasm']) assert.deepEqual(result.run1.artifacts.wire[kind], result.uninit1.artifacts.wire[kind]);
for (const row of result.run1.rows.filter(row => row.codec === 'tripwire' && row.profile !== 'compute')) {
  const other = result.uninit1.rows.find(candidate => candidate.codec === row.codec && candidate.profile === row.profile && candidate.bodyBytes === row.bodyBytes && candidate.repetition === row.repetition);
  for (const field of sameFields) assert.deepEqual(other[field], row[field]);
}
audit.controlProof = {wireIdenticalSamples: wireRows.length, fields: sameFields, rawAndPreparedWireImagesByteIdentical: true,
  unchangedTripwireRejectAndPrefixSamples: 128};

for (const family of ['tripwire-path-20261029', 'tripwire-storage-20261029']) {
  const directory = join(root, 'playground', family);
  for (const file of await files(directory)) {
    if (file.endsWith('.log')) await copy(join(directory, file), join(stage, 'logs', family, file));
  }
}
await mkdir(join(stage, 'review'), {recursive: true});
for (const [family, file] of [['tripwire-path-20261029', 'runtime-review.md'], ['tripwire-storage-20261029', 'ic-review.md'], ['tripwire-storage-20261029', 'code-review.md'], ['tripwire-storage-20261029', 'nyxus-design.md'], ['tripwire-storage-20261029', 'stable-design.md']]) {
  await copy(join(root, 'playground', family, file), join(stage, 'review', file));
  await copy(join(root, 'playground', family, file), join(here, 'review', file));
}
await copy(join(source, 'layout.json'), join(stage, 'layouts', 'compute.json'));
await copy(join(source, 'storage-layout.json'), join(stage, 'layouts', 'storage.json'));
await writeFile(join(evidence, 'preservation.json'), json(audit));
await copy(join(evidence, 'preservation.json'), join(stage, 'preservation.json'));
console.log(`Stage ready at ${stage}; preserve the completed storage runtime audit before packing.`);
