#!/usr/bin/env node
// Run from the repository root with tools/env.sh and a private Cargo target.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdir, open, writeFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {join, resolve} from 'node:path';
import {callGenerated, loadGeneratedArtifact} from '../../tests/pocketic/generated-artifact.mjs';
import {canisterStatus, createSession, pocketIcHashes, untilTick} from '../../tests/pocketic/session.mjs';

const require = createRequire(new URL('../../tests/pocketic/package.json', import.meta.url));
const {Principal} = require('@icp-sdk/core/principal');
const [destination, binary, target = 'wasm64-unknown-unknown'] = process.argv.slice(2);
assert.ok(destination && binary, 'Pass a fresh output directory and a local PocketIC executable');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use an isolated local server');
const output = resolve(destination);
await mkdir(output);
const report = {status: 'FAIL', target, images: {}, checks: []};
const save = (name, value) => writeFile(join(output, name),
  JSON.stringify(value, (_, v) => typeof v === 'bigint' ? String(v) : v, 2) + '\n', {flag: 'wx'});
const sender = Principal.selfAuthenticating(Uint8Array.of(17, 91));
const page = 65536, count = 512, width = 24;
const imageStem = label => join(output, label, 'affinity');
const manifest = label => imageStem(label) + '.manifest.json';

async function build(label, feature) {
  console.log('Preparing', label, target);
  const log = await open(join(output, label + '.log'), 'wx');
  try {
    execFileSync('python3', ['cdk-rsx/tools/build-app.py', '--manifest-path',
      'benches/allocator-affinity/Cargo.toml', '--name', 'affinity', '--out-dir', join(output, label),
      '--wasm-target', target, '--features', feature, '--debug-artifacts', ...(label === 'v1' ? ['--archive-sources'] : []),
      '--offline', '--locked'], {stdio: ['ignore', log.fd, log.fd]});
  } finally { await log.close(); }
  const image = await loadGeneratedArtifact(imageStem(label), {target, requireCompletion: true});
  assert.ok(image.manifest.features.includes(feature));
  report.images[label] = {feature, hashes: image.hashes, manifestSha256: image.manifestSha256};
  if (label !== 'v1') {
    const preflight = JSON.parse(execFileSync('cdk-rsx', ['upgrade', 'preflight',
      '--baseline', manifest('v1'), '--candidate', manifest(label)], {encoding: 'utf8'}));
    assert.equal(preflight.status, 'compiler-policy-match');
    await save(label + '-preflight.json', preflight);
  }
  return image;
}

const initial = (rows, columns) => BigInt(rows * columns * (37 * (rows - 1) + 13 * (columns - 1) + 22) / 2);
const seeded = (rows, columns) => {
  const total = initial(rows, columns);
  return {hot: total, cold: total, cache_hot: total, cache_cold: total, revision: 0n, rows: BigInt(rows)};
};
let session;
try {
  const hashes = await pocketIcHashes(binary);
  assert.equal(hashes.sha256, hashes.pin);
  report.pocketIcSha256 = hashes.sha256;
  const v1 = await build('v1', 'scratch-lifecycle');
  session = await createSession({binary, subnets: 2, stateDirectory: '/tmp', idleTtlSeconds: 1800});
  const {pic} = session;
  const arg = image => image.constructor.encode([null]);
  async function checkModule(id, image) {
    assert.equal((await canisterStatus(pic, id, sender)).moduleHash, image.hashes['.wasm']);
  }
  async function install({id: targetSubnetId}) {
    const canisterId = await pic.createCanister({sender, controllers: [sender], targetSubnetId,
      cycles: 1_000_000_000_000_000n});
    await pic.installCode({sender, canisterId, wasm: v1.wasm, arg: arg(v1)});
    await checkModule(canisterId, v1);
    return canisterId;
  }
  const [local, remote] = await pic.getApplicationSubnets();
  const id = await install(local);
  const peer = await install(remote);
  const client = image => (name, ...args) => callGenerated(pic, id, sender, image.wire[name], args);
  const old = client(v1);
  const snapshot = async () => ({...await old('snapshot')});
  const status = async () => ({...await old('scratch_status')});
  const observe = async () => ({state: await snapshot(), scratch: await status(),
    pages: await old('pages'), layout: await old('layout')});
  const keep = image => pic.upgradeCanister({canisterId: id, sender, wasm: image.wasm, arg: arg(image),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  async function pause(paused) {
    const dispatch = await old('set_dispatch_paused', paused);
    assert.deepEqual({...dispatch}, {paused, pending_call_callbacks: 0n, pending_timer_callbacks: 0});
    assert.equal((await status()).paused, paused);
  }
  async function populate(rows, columns) {
    await old('seed', rows, columns, 0, 255);
    await old('refill_cache', rows, columns);
    assert.deepEqual(await snapshot(), seeded(rows, columns));
    assert.equal((await old('layout')).length, 4 * rows + 2);
  }
  async function write() {
    const before = await snapshot();
    const cold = Array.from({length: 32}, (_, i) => (17 + 97 * i) % count)
      .reduce((sum, index) => sum + width * (37 * index + 11 + 13 * (width - 1) / 2), 0);
    const pressure = [17, 73, 200, 1300, 4096, 17000, 65536]
      .reduce((sum, n) => sum + 49 * Math.floor(n / 2), 0);
    assert.equal(await old('mixed', 17, 32, true), BigInt(2 * cold + pressure));
    assert.deepEqual(await snapshot(), {...before, hot: before.hot + 32n,
      cache_hot: before.cache_hot + 32n, revision: before.revision + 1n});
  }

  async function exercise(image, cap) {
    const current = client(image);
    assert.deepEqual(await status(), {cap, address: 0n, grants: 0, phase: 0,
      callbacks: 0, timers: 0, paused: false});
    const before = await observe();
    const run = async (len, pattern, action, expected) =>
      assert.deepEqual({...await current('scratch_run', len, pattern, action)}, expected);
    await run(0, 1, 0, {ok: 0n});
    assert.deepEqual(await old('pages'), before.pages);
    const empty = await status();
    const request = image.descriptor.methods.find(row => row.name === 'scratch_run');
    await assert.rejects(pic.updateCall({canisterId: id, sender, method: request.name,
      arg: new Uint8Array(request.requestBytes + 1)}), /raw request exceeds endpoint byte allowance/);
    for (const len of [cap + 1, 0xffff_ffff]) await run(len, 255, 1, {err: 1});
    assert.deepEqual(await status(), empty);
    await run(cap, 255, 0, {ok: BigInt(cap * 255)});
    const cold = await observe();
    assert.equal(cold.pages[0] - before.pages[0], BigInt(Math.ceil(cap / page)));
    assert.ok(cold.scratch.address > 0n && cold.scratch.address % BigInt(page) === 0n);
    await run(cap - 1, 111, 1, {err: 2});
    await run(7, 3, 0, {ok: 21n});
    await run(0, 4, 0, {ok: 0n});
    await run(cap, 29, 0, {ok: BigInt(cap * 29)});
    const warm = await observe();
    assert.deepEqual(warm.pages, cold.pages);
    assert.equal(warm.scratch.address, cold.scratch.address);
    assert.deepEqual(warm.state, before.state);
    assert.deepEqual(warm.layout, before.layout);
    await assert.rejects(current('scratch_run', cap, 187, 2), /scratch rollback during loan/);
    assert.deepEqual(await observe(), warm);
    await run(cap, 71, 0, {ok: BigInt(cap * 71)});
    const handoff = await current('scratch_reuse');
    assert.equal(new Set(handoff).size, 1, 'same run must transfer Nyxus → scratch → Nyxus');
    assert.notEqual(handoff[0], cold.scratch.address);
    assert.deepEqual(await snapshot(), before.state);
    assert.deepEqual(await old('layout'), before.layout);

    const method = image.wire.scratch_suspend;
    const nonce = 0xfedcba9876543210n;
    const suspended = await pic.client.submitCall({canisterId: id, sender, method: method.methodName,
      payload: method.encodeRequest([peer.toUint8Array(), nonce])});
    await untilTick(pic, 'owned reply and retry bytes are suspended', async () => (await status()).phase === 2);
    await write();
    await run(cap, 103, 0, {ok: BigInt(cap * 103)});
    await current('scratch_timer');
    await pic.advanceTime(2001);
    await untilTick(pic, 'scratch timer', async () => (await status()).timers === 1);
    const pending = await status();
    assert.equal(pending.phase, 2);
    assert.equal(pending.callbacks, 0);
    await current('scratch_resume');
    const exchange = method.decodeResponse((await pic.client.awaitCall(suspended)).body);
    assert.ok(exchange.retries >= 1 && exchange.retries <= 64);
    const echo = v1.wire.scratch_echo;
    assert.deepEqual(Uint8Array.from(exchange.retry), echo.encodeRequest([nonce]));
    const rotated = BigInt.asUintN(64, nonce << 17n | nonce >> 47n);
    assert.equal(echo.decodeResponse(Uint8Array.from(exchange.reply)), rotated);
    // Both sides of echo use the same one-u64 Wire tuple.
    assert.deepEqual(Uint8Array.from(exchange.reply), echo.encodeRequest([rotated]));
    assert.deepEqual(await status(), {...pending, phase: 0, grants: pending.grants + 1, callbacks: 1});
    assert.equal(pending.address, cold.scratch.address);
    await run(cap, 47, 0, {ok: BigInt(cap * 47)});
    report.checks.push({cap, coldPages: cold.pages, warmPages: warm.pages,
      address: cold.scratch.address, handoff, exchange, end: await status(), snapshot: await snapshot()});
    console.log('Passed synchronous, ownership, callback and timer checks at cap', cap);
  }

  await populate(2048, 256);
  await populate(count, width);
  await exercise(v1, 2 * page + 7);
  await pause(true);
  await pause(false);
  await save('populated-v1.json', {image: report.images.v1, retained: await snapshot(), scratch: await status()});

  // Keep the installed image and all original build outputs live. Select the
  // successor configurations only after the supported V1 has been exercised.
  const rejected = await build('reject', 'scratch-reject');
  const v2 = await build('v2', 'scratch-v2');
  for (const candidate of [rejected, v2]) {
    assert.deepEqual(candidate.manifest.sources, v1.manifest.sources, 'frozen build inputs');
    assert.equal(candidate.hashes['.wire.json'], v1.hashes['.wire.json']);
    assert.notEqual(candidate.hashes['.wasm'], v1.hashes['.wasm']);
  }
  await pause(true);
  const saved = await observe();
  await assert.rejects(keep(rejected), /scratch rejection after rebind/);
  await checkModule(id, v1);
  assert.deepEqual(await observe(), saved);
  await pause(false);
  await write();
  assert.equal((await old('scratch_run', saved.scratch.cap, 3, 0)).ok, BigInt(saved.scratch.cap * 3));
  report.rolledBack = saved.state;

  await pause(true);
  const retained = await observe();
  await keep(v2);
  await checkModule(id, v2);
  const reopened = await observe();
  assert.deepEqual(reopened.state, {...retained.state, cache_hot: 0n, cache_cold: 0n});
  assert.deepEqual(reopened.layout, [...retained.layout.slice(0, 1 + 2 * count), 0n]);
  assert.equal(reopened.scratch.paused, false);
  assert.equal(reopened.scratch.grants, 0);
  assert.equal(await old('priority'), 128);
  assert.deepEqual({...await client(v2)('snapshot')}, reopened.state);
  await old('refill_cache', count, width);
  assert.deepEqual(await snapshot(), {...retained.state, cache_hot: initial(count, width), cache_cold: initial(count, width)});
  await exercise(v2, 3 * page + 7);
  assert.equal((await old('scratch_run', 3 * page + 7, 5, 0)).ok, BigInt((3 * page + 7) * 5));
  await pause(true);
  await pause(false);
  for (const [label, expected] of Object.entries(report.images)) {
    const image = await loadGeneratedArtifact(imageStem(label), {target, requireCompletion: true});
    assert.equal(image.manifestSha256, expected.manifestSha256);
  }
  report.reopened = reopened.state;
  report.status = 'PASS';
  console.log('PASS rejected restore, populated KEEP and original-client writes', target);
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await session?.shutdown();
  await save('result.json', report);
}
