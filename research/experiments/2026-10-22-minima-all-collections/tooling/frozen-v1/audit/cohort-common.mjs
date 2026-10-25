import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {access, readFile, readdir, writeFile} from 'node:fs/promises';
import {basename, dirname, join, resolve} from 'node:path';
import {gunzipSync} from 'node:zlib';
import {summarizeTrace, json, exactCycles, PINNED_POCKET_IC_SHA256} from '../../worktrees/base/bench/minima/measurement.mjs';
import {executionRows, stats} from '../../worktrees/base/bench/minima/run.mjs';

export {assert, readFile, readdir, writeFile, basename, dirname, join, resolve, json, stats};
export const HASH = bytes => createHash('sha256').update(bytes).digest('hex');
export const load = async path => JSON.parse(await readFile(path, 'utf8'));
export const normal = value => JSON.parse(JSON.stringify(value, json));
export const equal = (actual, wanted, label) => assert.deepEqual(normal(actual), normal(wanted), label);
export const exists = async path => {try {await access(path); return true;} catch {return false;}};
export const save = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n');

export async function verifySources(provenance) {
  const checked = [];
  for (const [name, record] of Object.entries(provenance)) {
    const path = record.path ?? name;
    assert.notEqual(basename(path), 'game_of_compute_and_memory.md');
    const bytes = await readFile(path);
    assert.equal(bytes.length, record.bytes, path);
    assert.equal(HASH(bytes), record.sha256, path);
    checked.push({path, bytes: bytes.length, sha256: record.sha256});
  }
  return checked;
}

export async function artifact(receipt) {
  const manifestBytes = await readFile(receipt.manifestPath), manifest = JSON.parse(manifestBytes);
  assert.equal(HASH(manifestBytes), receipt.manifestSha256);
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  equal(manifest.features, receipt.features);
  const records = new Map();
  function collect(value) {
    if (!value || typeof value !== 'object') return;
    if (typeof value.path === 'string') assert.notEqual(basename(value.path), 'game_of_compute_and_memory.md');
    if (typeof value.path === 'string' && typeof value.sha256 === 'string') {
      if (records.has(value.path)) equal(records.get(value.path), value);
      records.set(value.path, value);
    }
    for (const child of Object.values(value)) if (child && typeof child === 'object') collect(child);
  }
  collect(manifest);
  const sourceRecord = manifest.outputs.find(x => x.path.endsWith('.source-archive.json.gz'));
  assert.ok(sourceRecord);
  const archiveBytes = await readFile(sourceRecord.path);
  assert.equal(HASH(archiveBytes), sourceRecord.sha256); assert.equal(archiveBytes.length, sourceRecord.bytes);
  const archive = JSON.parse(gunzipSync(archiveBytes));
  assert.equal(archive.format, 'cdk-rsx-exact-source-v1');
  const project = resolve(dirname(manifest.canonicalBuild.manifest_path), '../..');
  const frozen = new Map(), projectHashes = {};
  for (const entry of archive.files) {
    assert.notEqual(basename(entry.path), 'game_of_compute_and_memory.md');
    const bytes = Buffer.from(entry.contents_base64, 'base64');
    assert.equal(HASH(bytes), entry.sha256); assert.equal(bytes.length, entry.bytes);
    const path = resolve(archive.recorded_build_root, entry.path);
    assert.equal(frozen.has(path), false); frozen.set(path, {sha256: entry.sha256, bytes: entry.bytes});
    if (path.startsWith(project + '/')) {
      const local = path.slice(project.length + 1);
      if (!local.includes('/.rustup/') && !local.includes('/.cargo-home/') && !local.includes('/node_modules/'))
        projectHashes[local] = entry.sha256;
    }
  }
  let archivedInputs = 0;
  for (const record of records.values()) {
    let actual = frozen.get(record.path);
    if (actual) archivedInputs++;
    else {const bytes = await readFile(record.path); actual = {sha256: HASH(bytes), bytes: bytes.length};}
    assert.equal(actual.sha256, record.sha256, record.path); assert.equal(actual.bytes, record.bytes, record.path);
  }
  const wasm = await readFile(receipt.wasmPath), wire = await readFile(receipt.interfacePath);
  assert.equal(HASH(wasm), receipt.wasmSha256); assert.equal(HASH(wasm), manifest.wasmSha256);
  assert.equal(HASH(wire), receipt.interfaceSha256);
  assert.equal(manifest.commit, receipt.commit);
  return {receipt, sourceArchiveSha256: HASH(archiveBytes), recordsChecked: records.size, archivedInputs,
    projectHashes, compiler: manifest.compiler};
}

export function installedHash(memory) {
  const hash = memory.status.module_hash[0];
  return Buffer.from(Array.isArray(hash) ? hash : Object.values(hash)).toString('hex');
}

export class Context {
  constructor(directory, expectedFailure = null) {
    this.directory = resolve(directory); this.expectedFailure = expectedFailure;
    this.ids = new Set(); this.logical = new Set(); this.traces = [];
  }
  async start() {
    if (this.expectedFailure) {
      const failure = await load(join(this.directory, 'failure.json'));
      assert.match(failure.error, this.expectedFailure);
    } else assert.equal(await exists(join(this.directory, 'failure.json')), false);
    const session = await load(join(this.directory, 'session/receipt.json'));
    const shutdown = await load(join(this.directory, 'session/shutdown.json'));
    assert.equal(session.binarySha256, PINNED_POCKET_IC_SHA256);
    assert.equal(HASH(await readFile(session.binaryPath)), session.binarySha256);
    assert.equal(HASH(await readFile(join(this.directory, 'session/computation-catalog.json'))), session.catalogSha256);
    assert.equal(session.picPackage.version, '0.16.1');
    assert.equal(HASH(await readFile(session.picPackage.path)), session.picPackage.sha256);
    assert.equal(shutdown.serverPid, session.serverPid); assert.equal(shutdown.teardownError ?? null, null);
    assert.equal(shutdown.temporaryDirectoryRemoved, true); assert.equal(await exists(shutdown.temporaryDirectory), false);
    assert.equal(shutdown.exitCode, 0); assert.equal(shutdown.signal, null);
    const pid = `/proc/${shutdown.serverPid}/cmdline`;
    if (await exists(pid)) assert.equal((await readFile(pid)).toString().includes(session.binaryPath), false);
    this.cleanup = {status: 'PASS', serverPid: shutdown.serverPid, temporaryDirectoryRemoved: true,
      originalPidAbsentOrReused: true, exitCode: shutdown.exitCode};
  }
  async trace(label, calls, method, wasmSha256, profile = false) {
    const path = join(this.directory, 'traces', label, 'trace.json.gz');
    const compressed = await readFile(path), raw = gunzipSync(compressed), data = JSON.parse(raw);
    const receipt = await load(join(dirname(path), 'receipt.json'));
    assert.equal(HASH(compressed), receipt.gzipSha256); assert.equal(compressed.length, receipt.gzipBytes);
    assert.equal(HASH(raw), receipt.rawSha256); assert.equal(raw.length, receipt.rawBytes);
    assert.equal(receipt.label, label); assert.equal(receipt.expectedCalls, calls); assert.equal(receipt.profile, profile);
    assert.equal(receipt.callError, null);
    assert.equal(BigInt(receipt.beforeCycles), exactCycles(await readFile(join(dirname(path), 'cycles-before.json'), 'utf8')));
    assert.equal(BigInt(receipt.afterCycles), exactCycles(await readFile(join(dirname(path), 'cycles-after.json'), 'utf8')));
    assert.equal(BigInt(receipt.cycleDebit), BigInt(receipt.beforeCycles) - BigInt(receipt.afterCycles));
    assert.equal(data.server_binary_hash, PINNED_POCKET_IC_SHA256); assert.equal(data.executions.length, calls);
    const summary = summarizeTrace(data, {expectedCalls: calls}); equal(summary, receipt.summary, label);
    const executions = executionRows({summary}, method, calls);
    for (const entry of data.executions) {
      assert.equal(entry.detail_truncated, false); assert.equal(entry.attempt.slice_details_truncated, false);
      assert.equal(entry.module_hash, wasmSha256); assert.equal(entry.module_hash_kind, 'installed_uncompressed_sha256');
      assert.equal(entry.outcome, 'reply'); assert.equal(entry.api_type, 'update');
      assert.equal(BigInt(entry.attempt.total_round_instructions), BigInt(entry.instructions));
      const id = `${data.server_generation}:${entry.sequence_number}`;
      const logical = `${data.server_generation}:${entry.disposition.logical_execution_id}`;
      assert.equal(this.ids.has(id), false); assert.equal(this.logical.has(logical), false);
      this.ids.add(id); this.logical.add(logical);
    }
    this.traces.push({label, path, calls, rawSha256: HASH(raw), gzipSha256: HASH(compressed),
      moduleHash: wasmSha256, instructions: summary.groups.replicated.instructions,
      heapFees: summary.groups.replicated.pageAccessInstructions});
    return {summary, executions, trace: data, tracePath: path};
  }
  async finish(calls, traceCount) {
    assert.equal(this.ids.size, calls); assert.equal(this.traces.length, traceCount);
    const directories = (await readdir(join(this.directory, 'traces'), {withFileTypes: true}))
      .filter(entry => entry.isDirectory()).map(entry => entry.name).sort();
    equal(this.traces.map(trace => trace.label).sort(), directories, 'Every retained raw trace audited');
    return {completeCommittedExecutions: this.ids.size, traceCount: this.traces.length, cleanup: this.cleanup, traces: this.traces};
  }
}

export function rowStatistics(row, measurement, heapName, body = null) {
  for (const [saved, observed] of [['instructions', 'instructions'], [heapName, 'pageAccessInstructions'],
    ['accessedHeapRegions', 'accessedPages'], ['dirtyHeapRegions', 'dirtyPages']])
    equal(row[saved], stats(measurement.executions.map(entry => entry[observed])), `${row.label}/${saved}`);
  if (body) equal(row.bodyCounter0, stats(body), `${row.label}/bodyCounter0`);
}
