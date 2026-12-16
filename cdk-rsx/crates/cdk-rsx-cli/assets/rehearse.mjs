// The CLI prepends strict-tick.mjs, including its assert and delay imports.
import {spawn} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {mkdir, mkdtemp, open, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {basename, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {PocketIc} from '@dfinity/pic';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';

const input = JSON.parse(await readFile(process.argv[1], 'utf8'));
const fresh = input.steps === null;
const report = {status: 'FAIL', scenario: input.scenario, pocketIc: input.binary,
  ...(fresh ? {artifact: input.baseline.manifest, assertionsPassed: false}
    : {baseline: input.baseline.manifest, stages: []})};
const result = await open(input.output, 'wx');
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const keep = {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]};
const statusRequest = IDL.Record({canister_id: IDL.Principal});
const statusResponse = IDL.Record({module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))});
let directory, pocketIcDirectory, child, closed;

async function check(record) {
  const hash = createHash('sha256');
  let length = 0;
  for await (const chunk of createReadStream(record.path)) {
    hash.update(chunk);
    length += chunk.length;
  }
  assert.ok(length === record.bytes && hash.digest('hex') === record.sha256,
    `rehearsal input changed: ${record.path}`);
}

async function loadImage(path, source) {
  await mkdir(path);
  const values = {};
  for (const [suffix, record] of Object.entries(source.files)) {
    const bytes = await readFile(record.path);
    assert.ok(bytes.length === record.bytes && sha256(bytes) === record.sha256,
      `verified build output changed: ${record.path}`);
    const copy = join(path, basename(record.path));
    await writeFile(copy, bytes, {flag: 'wx'});
    values[suffix] = {bytes, url: pathToFileURL(copy)};
  }
  const descriptor = JSON.parse(values['wire.json'].bytes);
  const init = descriptor.constructor;
  const {createPayloadCodec} = await import(values['wire.runtime.mjs'].url);
  const constructor = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth, allocation: init.requestAllocation}, descriptor.types);
  return {descriptor, constructor, createPayloadCodec, wire: await import(values['wire.ts'].url), wasm: values.wasm.bytes,
    wasmSha256: source.files.wasm.sha256};
}

async function makePocketIcDirectory(fallback) {
  if (process.platform === 'win32') return fallback;
  // PocketIC binds nested Unix sockets. Keep that state short even if the
  // caller puts the artifact copies under a deeply nested TMPDIR.
  try {
    return await mkdtemp('/tmp/rsx-pic-');
  } catch (error) {
    if (['ENOENT', 'EACCES', 'EPERM', 'EROFS'].includes(error.code)) return fallback;
    throw error;
  }
}

async function startPocketIc(binary, stateDirectory) {
  const portFile = join(stateDirectory, 'port');
  const env = {...process.env, TMPDIR: stateDirectory, TMP: stateDirectory, TEMP: stateDirectory};
  delete env.LD_LIBRARY_PATH;
  if (process.env.POCKET_IC_LIBRARY_PATH !== undefined) {
    env.LD_LIBRARY_PATH = process.env.POCKET_IC_LIBRARY_PATH;
  }
  child = spawn(binary, ['--ip-addr', '127.0.0.1', '--port-file', portFile], {
    env, stdio: ['ignore', 'ignore', 'inherit'],
  });
  let failure;
  child.on('error', error => { failure = error; });
  closed = new Promise(done => child.once('close', done));
  const deadline = Date.now() + 90_000;
  for (;;) {
    if (failure) throw failure;
    if (child.exitCode !== null || child.signalCode !== null) {
      const hint = process.platform === 'linux' && process.env.POCKET_IC_LIBRARY_PATH === undefined
        ? ' (if PocketIC failed to load shared libraries, set POCKET_IC_LIBRARY_PATH)'
        : '';
      assert.fail(`PocketIC stopped before reporting its port${hint}`);
    }
    const portText = await readFile(portFile, 'utf8').catch(error => {
      if (error.code !== 'ENOENT') throw error;
      return '';
    });
    const port = Number(portText);
    if (port > 0) {
      return PocketIc.create(`http://127.0.0.1:${port}`, {
        application: [{state: {type: 'new'}, enableDeterministicTimeSlicing: true,
          enableBenchmarkingInstructionLimits: false}], processingTimeoutMs: 300_000,
      });
    }
    assert.ok(Date.now() < deadline, 'timed out waiting for PocketIC to start');
    await delay(50);
  }
}

async function moduleHash(pic, canisterId, sender) {
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), effectivePrincipal: {canisterId}, sender,
    method: 'canister_status', payload: new Uint8Array(IDL.encode([statusRequest], [{canister_id: canisterId}])),
  });
  const [{module_hash: [hash]}] = IDL.decode([statusResponse], reply.body);
  return Buffer.from(hash).toString('hex');
}

try {
  assert.ok(Number(process.versions.node.split('.')[0]) >= 24, 'Node.js 24 or newer is required');
  await check(input.binary);
  await check(input.scenario);
  const scenario = await import(pathToFileURL(input.scenario.path));
  const verify = input.expectedRejection ? scenario.rollback : scenario.verify;
  assert.equal(typeof scenario.seed, 'function', 'scenario must export seed(context)');
  if (!fresh) {
    assert.equal(typeof verify, 'function', input.expectedRejection
      ? 'a rejection scenario must export rollback(context)' : 'scenario must export verify(context)');
  }
  directory = await mkdtemp(join(tmpdir(), fresh ? 'rsx-test-' : 'rsx-keep-'));
  const baseline = await loadImage(join(directory, 'baseline'), input.baseline);
  const candidates = await Promise.all((input.steps ?? []).map(({image}, index) => loadImage(join(directory, `candidate-${index}`), image)));
  pocketIcDirectory = await makePocketIcDirectory(directory);
  const pic = await startPocketIc(input.binary.path, pocketIcDirectory);
  // Cold installs can return 202 before a tick completes with JSON null.
  // Accept that result without resubmitting the tick or repeating the wait.
  const ticks = {submitted: 0, asynchronous: 0, completed: 0};
  report.ticks = ticks;
  installSingleSubmissionTick(pic, event => {
    if (event.kind === 'tick-post') ++ticks.submitted;
    if (event.kind === 'tick-accepted' && event.status === 202) ++ticks.asynchronous;
    if (event.kind === 'tick-result') ++ticks.completed;
  });
  const sender = Principal.selfAuthenticating(Uint8Array.of(1));
  const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  const callAs = (actor, image, name, ...args) => {
    const method = image.wire[name];
    assert.ok(method?.encodeRequest, `generated client does not export method ${name}`);
    const request = {canisterId, sender: actor, method: method.methodName, arg: method.encodeRequest(args)};
    const response = method.mode === 'update' ? pic.updateCall(request) : pic.queryCall(request);
    return response.then(bytes => method.decodeResponse(bytes));
  };
  const shared = {pic, canisterId, sender, baseline, callAs, call: (...args) => callAs(sender, ...args),
    expectedRejection: input.expectedRejection};
  const arg = async (image, step) => image.constructor.encode(scenario.args
    ? await scenario.args({...shared, image, step}) : [null]);
  await pic.installCode({canisterId, sender, wasm: baseline.wasm, arg: await arg(baseline, 0)});
  const installedHash = await moduleHash(pic, canisterId, sender);
  assert.equal(installedHash, baseline.wasmSha256);
  if (fresh) report.installedWasmSha256 = installedHash;
  const state = await scenario.seed(shared);
  if (fresh) report.assertionsPassed = true;
  let previous = baseline;
  for (const [index, candidate] of candidates.entries()) {
    const stage = {step: index + 1, candidate: input.steps[index].image.manifest, preflight: input.steps[index].preflight};
    report.stages.push(stage);
    const install = {canisterId, sender, wasm: candidate.wasm, arg: await arg(candidate, stage.step), upgradeModeOptions: keep};
    const context = {...shared, phase: input.expectedRejection ? 'rollback' : 'verify', step: stage.step,
      state, previous, current: input.expectedRejection ? previous : candidate, candidate};
    if (input.expectedRejection) {
      const stable = sha256(Buffer.from(await pic.getStableMemory(canisterId)));
      await assert.rejects(pic.upgradeCanister(install), error => {
        stage.rejection = String(error);
        return stage.rejection.includes(input.expectedRejection);
      });
      assert.equal(await moduleHash(pic, canisterId, sender), previous.wasmSha256, 'rejected KEEP replaced the module');
      assert.equal(sha256(Buffer.from(await pic.getStableMemory(canisterId))), stable, 'rejected KEEP changed stable memory');
      stage.stableUnchanged = true;
    } else {
      await pic.upgradeCanister(install);
      assert.equal(await moduleHash(pic, canisterId, sender), candidate.wasmSha256);
    }
    const check = await verify(context);
    if (typeof check === 'string') stage.check = check;
    stage.verified = true;
    previous = candidate;
  }
} catch (error) {
  report.error = String(error?.stack ?? error);
  throw error;
} finally {
  try {
    if (child) {
      if (child.pid && child.exitCode === null && child.signalCode === null) child.kill();
      const force = setTimeout(() => child.kill('SIGKILL'), 2_000);
      try { await closed; } finally { clearTimeout(force); }
    }
    const scratch = new Set([directory, pocketIcDirectory].filter(Boolean));
    await Promise.all([...scratch].map(path => rm(path, {recursive: true, force: true})));
    if (!('error' in report)) report.status = 'PASS';
  } catch (error) {
    report.cleanupError = String(error?.stack ?? error);
    if (!('error' in report)) throw error;
  } finally {
    try { await result.writeFile(JSON.stringify(report, null, 2) + '\n'); } finally { await result.close(); }
  }
}
console.log(`Local ${fresh ? 'fresh-install test' : 'KEEP rehearsal'} passed. Report: ${input.output}`);
