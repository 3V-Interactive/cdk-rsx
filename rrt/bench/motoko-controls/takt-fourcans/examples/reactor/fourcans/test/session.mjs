import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {mkdtemp, readFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {PocketIc} from '../../../../../ash/node_modules/@dfinity/pic/dist/pocket-ic.js';
import {createPocketIcInstance} from '../../../../../ash/src/pocketic';

// Ordinary runs retain Ash's installed stdio server. A separately built
// profiling binary runs over loopback HTTP, without replacing shared tooling.
export async function session(options, {binary, roundInstructions, nonDtsInstructions} = {}) {
  if (!binary) return createPocketIcInstance(options);
  const directory = await mkdtemp(join(tmpdir(), 'takt-replica-'));
  const portFile = join(directory, 'port');
  const child = spawn(binary, ['--ip-addr', '127.0.0.1', '--port-file', portFile,
    '--log-levels', 'pocket_ic_server=error,tower_http=error,axum::rejection=error'], {
    stdio: ['ignore', 'ignore', 'pipe'],
    env: {...process.env,
      ...(roundInstructions ? {REACTOR_PROFILE_ROUND_INSTRUCTIONS: String(roundInstructions)} : {}),
      ...(nonDtsInstructions ? {REACTOR_PROFILE_NON_DTS_INSTRUCTIONS: String(nonDtsInstructions)} : {})},
  });
  let failure, diagnostics = '', closed = false;
  child.on('error', error => {failure = error});
  child.stderr.on('data', bytes => {diagnostics = (diagnostics + bytes.toString()).slice(-32_768)});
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
        throw new Error(`Profiling PocketIC failed to start: ${failure ?? diagnostics}`);
      }
      try {port = Number(await readFile(portFile, 'utf8'))} catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      if (port) break;
      if (Date.now() >= deadline) throw new Error(`Profiling PocketIC startup timed out: ${diagnostics}`);
      await delay(100);
    }
    const pic = await PocketIc.create(`http://127.0.0.1:${port}`, options);
    return {pic, shutdown, profile: () => pic.client.get('/read/reactor_profile')};
  } catch (error) {await shutdown(); throw error}
}
