import {spawn} from 'node:child_process';
import {createHash} from 'node:crypto';
import {once} from 'node:events';
import {createReadStream} from 'node:fs';
import {mkdtemp, readFile, rm, mkdir} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
import {join, resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {PocketIc} from '@dfinity/pic';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {installSingleSubmissionTick} from './strict-tick.mjs';

// Host allowance only: replica time, instruction budgets and work stay fixed.
export const DEFAULT_PROCESSING_TIMEOUT_MS = 300_000;

export async function pocketIcHashes(binary, {consumer = false} = {}) {
  const benchmark = await readFile(new URL('../../benches/ci/config.json', import.meta.url)).catch(error => {
    if (!consumer || error.code !== 'ENOENT') throw error;
    return null;
  });
  const benchmarkPin = benchmark && JSON.parse(benchmark).pocketIcSha256;
  const digest = createHash('sha256');
  for await (const bytes of createReadStream(binary)) digest.update(bytes);
  const sha256 = digest.digest('hex');
  if (consumer && sha256 !== benchmarkPin) {
    const {pocketIcSha256: pin} = JSON.parse(await readFile(new URL('./consumer-pocketic.json', import.meta.url)));
    return {pin, sha256};
  }
  return {pin: benchmarkPin, sha256};
}

export async function finishSessionReport(session, resultFile, report) {
  try {
    await session?.shutdown();
  } catch (error) {
    report.status = 'FAIL';
    report.cleanupError = String(error);
    throw error;
  } finally {
    try { await resultFile.writeFile(JSON.stringify(report, null, 2) + '\n'); }
    finally { await resultFile.close(); }
  }
}

const statusRequest = IDL.Record({canister_id: IDL.Principal});
const statusResponse = IDL.Record({status: IDL.Variant({running: IDL.Null, stopping: IDL.Null, stopped: IDL.Null}),
  module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});

export async function canisterStatus(pic, canisterId, sender) {
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), effectivePrincipal: {canisterId}, sender,
    method: 'canister_status', payload: new Uint8Array(IDL.encode([statusRequest], [{canister_id: canisterId}])),
  });
  const [{status, module_hash: [module]}] = IDL.decode([statusResponse], reply.body);
  return {status, moduleHash: Buffer.from(module).toString('hex')};
}

export async function untilTick(pic, label, read) {
  for (let round = 0; round < 100; round++) {
    const value = await read();
    if (value) return value;
    await pic.tick();
  }
  throw new Error(`Did not settle: ${label}`);
}

export function instanceOptions(subnets = 8, processingTimeoutMs = DEFAULT_PROCESSING_TIMEOUT_MS) {
  return {application: Array.from({length: subnets}, () => ({state: {type: 'new'},
    enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false})), processingTimeoutMs};
}

export async function createSession({binary, subnets = 8, processingTimeoutMs = DEFAULT_PROCESSING_TIMEOUT_MS, idleTtlSeconds,
  stateDirectory = new URL('../tmp/pocketic-state/', import.meta.url), observeTick} = {}) {
  if (!binary) throw new Error('A PocketIC binary is required; pass --pocket-ic or POCKET_IC_BIN');
  const serverUrl = process.env.RRT_PIC_SERVER_URL;
  if (serverUrl) {
    if (idleTtlSeconds !== undefined) throw new Error('idleTtlSeconds applies to a locally launched PocketIC binary');
    const pic = await PocketIc.create(serverUrl, instanceOptions(subnets, processingTimeoutMs));
    // The caller owns this server (and its viewer). Delete only our instance;
    // the server retains its bounded trace for inspection after the run.
    return configureSession(pic, () => pic.tearDown(), () => '', observeTick);
  }
  if (idleTtlSeconds !== undefined && (!Number.isSafeInteger(idleTtlSeconds) || idleTtlSeconds <= 0)) {
    throw new Error('idleTtlSeconds must be a positive integer');
  }
  const stateRoot = process.env.RRT_PIC_STATE_DIR
    ? resolve(process.env.RRT_PIC_STATE_DIR)
    : stateDirectory instanceof URL ? fileURLToPath(stateDirectory) : resolve(stateDirectory);
  await mkdir(stateRoot, {recursive: true});
  const directory = await mkdtemp(join(stateRoot, 'pic-'));
  const portFile = join(directory, 'port');
  // Use the executable's qualified loader/RPATH, as the benchmark adapter does.
  // An ambient development-shell library path can replace its pinned libc.
  const serverEnvironment = {...process.env, TMPDIR: directory, TMP: directory, TEMP: directory};
  delete serverEnvironment.LD_LIBRARY_PATH;
  const args = ['--ip-addr', '127.0.0.1', '--port-file', portFile,
    '--log-levels', 'pocket_ic_server=error,tower_http=error,axum::rejection=error'];
  if (idleTtlSeconds !== undefined) args.push('--ttl', String(idleTtlSeconds));
  const child = spawn(binary, args, {
    stdio: ['ignore', 'ignore', 'pipe'], env: serverEnvironment,
  });
  let failure, diagnostics = '', closed = false;
  child.on('error', error => {failure = error});
  child.stderr.on('data', bytes => {diagnostics = (diagnostics + bytes.toString()).slice(-65_536)});
  async function shutdown() {
    if (closed) return;
    closed = true;
    if (child.exitCode === null && child.signalCode === null && child.pid) {
      const exited = once(child, 'exit');
      child.kill('SIGTERM');
      const force = setTimeout(() => child.kill('SIGKILL'), 2_000);
      try {await exited} finally {clearTimeout(force)}
    }
    await rm(directory, {recursive: true, force: true});
  }
  try {
    let port;
    const deadline = Date.now() + 90_000;
    while (!port) {
      if (failure || child.exitCode !== null || child.signalCode !== null) {
        throw new Error(`PocketIC failed to start: ${failure ?? diagnostics}`);
      }
      try {port = Number(await readFile(portFile, 'utf8'))} catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      if (port) break;
      if (Date.now() >= deadline) throw new Error(`PocketIC startup timed out: ${diagnostics}`);
      await delay(100);
    }
    const pic = await PocketIc.create(`http://127.0.0.1:${port}`, instanceOptions(subnets, processingTimeoutMs))
      .catch(cause => {
        const stderr = diagnostics.trimEnd();
        const message = `PocketIC instance creation failed (state directory: ${directory}): ${cause}`;
        throw new Error(stderr ? `${message}\n${stderr}` : message, {cause});
      });
    return configureSession(pic, shutdown, () => diagnostics, observeTick);
  } catch (error) {await shutdown(); throw error}
}

function configureSession(pic, shutdown, diagnostics, observeTick) {
  installSingleSubmissionTick(pic, observeTick);
  const getTime = pic.getTime.bind(pic);
  pic.getTime = async () => {
    const raw = await getTime(), millis = Math.round(raw);
    assert.ok(Math.abs(raw - millis) < 0.001, 'Unexpected nonintegral benchmark clock');
    return millis;
  };
  // Unsupported scheduler profiling stays absent; heap tracing is independent.
  let profileSupported = true;
  const profile = async () => {
    if (!profileSupported) return null;
    const response = await pic.client.serverClient.request({method: 'GET', path: `${pic.client.instancePath}/read/reactor_profile`});
    if (response.status === 404) {profileSupported = false; return null}
    if (!response.ok) throw new Error(`PocketIC profiling returned HTTP ${response.status}`);
    return response.json();
  };
  return {pic, shutdown, profile, diagnostics};
}
