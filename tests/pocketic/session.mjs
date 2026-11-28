import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {mkdtemp, readFile, rm, mkdir} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
import {join, resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {PocketIc} from '@dfinity/pic';
import {installSingleSubmissionTick} from './strict-tick.mjs';

// Host allowance only: replica time, instruction budgets and work stay fixed.
export const DEFAULT_PROCESSING_TIMEOUT_MS = 300_000;

export function instanceOptions(subnets = 8, processingTimeoutMs = DEFAULT_PROCESSING_TIMEOUT_MS) {
  return {application: Array.from({length: subnets}, () => ({state: {type: 'new'},
    enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false})), processingTimeoutMs};
}

export async function createSession({binary, subnets = 8, processingTimeoutMs = DEFAULT_PROCESSING_TIMEOUT_MS,
  stateDirectory = new URL('../tmp/pocketic-state/', import.meta.url), observeTick} = {}) {
  if (!binary) throw new Error('A PocketIC binary is required; pass --pocket-ic or POCKET_IC_BIN');
  const serverUrl = process.env.RRT_PIC_SERVER_URL;
  if (serverUrl) {
    const pic = await PocketIc.create(serverUrl, instanceOptions(subnets, processingTimeoutMs));
    // The caller owns this server (and its viewer). Delete only our instance;
    // the server retains its bounded trace for inspection after the run.
    return configureSession(pic, () => pic.tearDown(), () => '', observeTick);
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
  const child = spawn(binary, ['--ip-addr', '127.0.0.1', '--port-file', portFile,
    '--log-levels', 'pocket_ic_server=error,tower_http=error,axum::rejection=error'], {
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
