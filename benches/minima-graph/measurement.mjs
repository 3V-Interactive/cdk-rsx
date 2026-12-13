import assert from 'node:assert/strict';
import {spawn, spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {once} from 'node:events';
import {mkdir, mkdtemp, open, readFile, rm, writeFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {dirname, join, resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {setTimeout as delay} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {installPinnedBinary} from '../../tests/pocketic/binary.mjs';
import {PicHttp, exactCycles, traceCanister} from '../minima/pic-http.mjs';

const require = createRequire(new URL('../../tests/pocketic/package.json', import.meta.url));
const {PocketIc} = require('@dfinity/pic');
const {IDL} = require('@icp-sdk/core/candid');
const {Principal} = require('@icp-sdk/core/principal');
export {IDL, Principal};
export {PicHttp, exactCycles, traceCanister} from '../minima/pic-http.mjs';
export const PINNED_POCKET_IC_SHA256 = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6';
// Explicit opt-in for runs requiring the scheduler ledger and OS-page counters.
export const DELTA_POCKET_IC_SHA256 = '1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5';
export const INSTRUCTION_PROFILE_LIMITS = Object.freeze({originRanges: 2_097_152, retainedTraceMiB: 512});
export const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const saveJson = (path, value) => writeFile(path, JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});

/** Owns exactly one new auto-port server and one instance. Never uses a viewer. */
export async function createSession({outputDir, binaryPath = '/home/devbox/.local/bin/pocket-ic',
  processingTimeoutMs = 900_000, deltaProfiler = false} = {}) {
  assert.equal(typeof deltaProfiler, 'boolean');
  const binarySha256 = deltaProfiler ? DELTA_POCKET_IC_SHA256 : PINNED_POCKET_IC_SHA256;
  assert.equal(typeof outputDir, 'string');
  const output = resolve(outputDir);
  await mkdir(output, {recursive: true});
  const owned = join(output, 'session');
  await mkdir(owned); // Refuse accidental reuse, preserving every prior receipt.
  const binary = join(owned, 'pocket-ic');
  const binaryStorage = await installPinnedBinary({source: binaryPath, target: binary,
    expectedHash: binarySha256});
  const version = spawnSync(binary, ['--version'], {encoding: 'utf8'});
  assert.equal(version.status, 0, version.stderr);
  const catalog = spawnSync(binary, ['explain', '--compact'], {encoding: 'utf8', maxBuffer: 16 * 1024 * 1024});
  assert.equal(catalog.status, 0, catalog.stderr);
  await writeFile(join(owned, 'computation-catalog.json'), catalog.stdout, {flag: 'wx'});
  // PocketIC puts a NamedTempFile HTTPS-adapter Unix socket in TMPDIR. Linux
  // accepts at most 107 pathname bytes; arbitrary result directories are too long.
  const requestedTemporaryRoot = process.env.CDK_RSX_BENCH_TMPDIR ?? null;
  const temporaryRoot = requestedTemporaryRoot === null
    ? resolve(dirname(fileURLToPath(import.meta.url)), '../../playground')
    : resolve(requestedTemporaryRoot);
  await mkdir(temporaryRoot, {recursive: true});
  const temporaryDirectory = await mkdtemp(join(temporaryRoot, '.pic-'));
  assert.ok(Buffer.byteLength(temporaryDirectory) + 11 <= 107,
    'Measurement checkout path is too long for PocketIC temporary Unix sockets');
  const env = {...process.env, TMPDIR: temporaryDirectory, TMP: temporaryDirectory, TEMP: temporaryDirectory};
  delete env.POCKET_IC_MEMORY_ACCESS_VIEWER_PORT;
  delete env.POCKET_IC_MEMORY_ACCESS_VIEWER_URL;
  const portFile = join(owned, 'port');
  const args = ['--instruction-profile-max-origin-ranges', String(INSTRUCTION_PROFILE_LIMITS.originRanges),
    '--memory-access-trace-limit-mib', String(INSTRUCTION_PROFILE_LIMITS.retainedTraceMiB),
    '--ip-addr', '127.0.0.1', '--port-file', portFile, '--ttl', '3600',
    '--log-levels', 'pocket_ic_server=error,tower_http=error,axum::rejection=error'];
  const logFile = await open(join(owned, 'server.log'), 'wx');
  let logWrites = Promise.resolve();
  const child = spawn(binary, args, {env, stdio: ['ignore', 'pipe', 'pipe']});
  let log = '', launchError;
  const recordLog = bytes => {
    log = (log + bytes).slice(-65_536);
    logWrites = logWrites.then(() => logFile.write(bytes));
  };
  child.stdout.on('data', recordLog);
  child.stderr.on('data', recordLog);
  child.on('error', error => {launchError = error});
  let pic, closed = false;
  async function shutdown() {
    if (closed) return;
    closed = true;
    let teardownError;
    if (pic) {
      try {await pic.tearDown()} catch (error) {teardownError = String(error)}
    }
    if (child.exitCode === null && child.signalCode === null && child.pid) {
      const exited = once(child, 'exit');
      child.kill('SIGTERM');
      const force = setTimeout(() => child.kill('SIGKILL'), 2_000);
      try {await exited} finally {clearTimeout(force)}
    }
    await logWrites;
    await logFile.close();
    // Captures, inputs and receipts are stored in output, not temporary state.
    await rm(temporaryDirectory, {recursive: true, force: true});
    await saveJson(join(owned, 'shutdown.json'), {time: new Date().toISOString(), teardownError,
      serverPid: child.pid, temporaryDirectory, temporaryDirectoryRemoved: true,
      exitCode: child.exitCode, signal: child.signalCode});
  }
  try {
    let port;
    const deadline = Date.now() + 60_000;
    while (!port) {
      if (launchError) throw launchError;
      assert.equal(child.exitCode, null, log);
      try {port = Number(await readFile(portFile, 'utf8'))} catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      assert.ok(Date.now() < deadline, 'Owned PocketIC startup timed out');
      if (!port) await delay(50);
    }
    const serverUrl = `http://127.0.0.1:${port}`;
    const settings = {application: [{state: {type: 'new'},
      enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false}], processingTimeoutMs};
    pic = await PocketIc.create(serverUrl, settings);
    // The pinned JS implementation exposes these properties, although its .d.ts
    // marks them private. No supported typed custom-trace methods exist.
    assert.match(pic.client.instancePath, /^\/instances\/\d+$/);
    const instanceId = Number(pic.client.instancePath.split('/').at(-1));
    const http = new PicHttp(serverUrl, instanceId, processingTimeoutMs);
    // Prevent pic-js from resubmitting an already accepted tick/ingress operation
    // after a result-read error. The public actor API still does Candid wrappers.
    pic.client.post = http.post.bind(http);
    pic.client.get = http.get.bind(http);
    const packagePath = require.resolve('@dfinity/pic/package.json');
    const packageInfo = require('@dfinity/pic/package.json');
    assert.equal(packageInfo.version, '0.16.1');
    const receipt = {started: new Date().toISOString(), serverUrl, instanceId, serverPid: child.pid,
      binaryPath: binary, originalBinaryPath: resolve(binaryPath), binaryStorage,
      binarySha256, binaryVersion: version.stdout.trim(),
      catalogSha256: sha(catalog.stdout), temporaryDirectory, requestedTemporaryRoot, temporaryRoot, settings, node: process.version,
      serverArguments: args, instructionProfileLimits: INSTRUCTION_PROFILE_LIMITS,
      picPackage: {path: packagePath, version: packageInfo.version, sha256: sha(await readFile(packagePath))},
      topology: await pic.getTopology(),
      scope: 'Owned server and instance. No viewer. Private pic-js HTTP methods replaced by single-submission polling.'};
    await saveJson(join(owned, 'receipt.json'), receipt);
    return {pic, serverUrl, instanceId, http, settings, receipt, outputDir: output, shutdown, captureBusy: false};
  } catch (error) {await shutdown(); throw error}
}

// Reuse the existing exact trace ledger, while this experiment owns its binary pin.
export {traceCall, inspectCanister} from '../minima/measurement.mjs';
