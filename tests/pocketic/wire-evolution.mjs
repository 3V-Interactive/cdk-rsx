import assert from 'node:assert/strict';
import {mkdir, open} from 'node:fs/promises';
import {join} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcHashes} from './session.mjs';

const [v1Stem, v2Stem, breakingStem, binary, output] = process.argv.slice(2);
assert.ok(v1Stem && v2Stem && breakingStem && binary && output,
  'Pass the three prepared artifact stems, the PocketIC binary, and a fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC session');
await mkdir(output);
const result = await open(join(output, 'result.json'), 'wx');
const report = {status: 'FAIL', images: [], checks: []};
let session;

try {
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  assert.equal(sha256, pin, 'PocketIC binary must match a supported pin');
  report.pocketIcSha256 = sha256;
  const images = [];
  for (const [stem, features] of [
    [v1Stem, ['wire-evolution']],
    [v2Stem, ['wire-evolution', 'wire-evolution-v2']],
    [breakingStem, ['wire-evolution', 'wire-evolution-breaking', 'wire-evolution-v2']],
  ]) {
    const image = await loadGeneratedArtifact(stem, {requireCompletion: true});
    assert.deepEqual(image.manifest.features.filter(name => name.startsWith('wire-evolution')).sort(), features);
    report.images.push({features, manifestSha256: image.manifestSha256, hashes: image.hashes});
    images.push(image);
  }
  const [v1, v2, breaking] = images;
  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  const sender = Principal.selfAuthenticating(Uint8Array.of(1));
  const arg = image => image.constructor.encode([[1n, 23]]);
  const seed = Array.from({length: 8}, (_, index) => ({player: BigInt(index + 1), score: 100 + index}));
  const put = (canister, image, request) => callGenerated(pic, canister, sender, image.wire.put_score, [request]);
  const get = (canister, player) => callGenerated(pic, canister, sender, v1.wire.get, [player]);

  async function installBaseline() {
    const id = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, sender, wasm: v1.wasm, arg: arg(v1)});
    for (const row of seed) assert.equal(await put(id, v1, row), true);
    return id;
  }

  async function keep(id, image) {
    await pic.upgradeCanister({canisterId: id, sender, wasm: image.wasm, arg: arg(image),
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
    assert.equal((await canisterStatus(pic, id, sender)).moduleHash, image.hashes['.wasm']);
  }

  const firstPage = {first_player: 1n};
  function page(canisterId, image, request = firstPage) {
    const method = image.wire.score_page;
    return pic.queryCall({canisterId, sender, method: method.methodName, arg: method.encodeRequest([request])});
  }
  const decode = (image, frame) => image.wire.score_page.decodeResponse(frame).rows;
  const core = rows => rows.map(({player, score}) => ({player, score}));
  const absentLabels = rows => rows.every(row => row.label === null);
  function assertLabels(rows) {
    for (const row of rows) assert.equal(row.label?.some, `Club scoreboard entry ${row.player}`);
  }

  const compatible = await installBaseline();
  const original = await page(compatible, v1);
  assert.deepEqual(core(decode(v1, original)), seed);
  const originalOnV2 = decode(v2, original);
  assert.deepEqual(core(originalOnV2), seed);
  assert.ok(absentLabels(originalOnV2));
  await keep(compatible, v2);
  const after = await page(compatible, v1);
  assert.deepEqual(after, original);
  const labelled = await page(compatible, v2, {...firstPage, include_labels: {some: true}});
  const labelsOnV2 = decode(v2, labelled);
  assert.deepEqual(core(labelsOnV2), seed);
  assertLabels(labelsOnV2);
  assert.equal(await put(compatible, v1, {player: 2n, score: 200}), true);
  assert.equal(await put(compatible, v2, {player: 2n, score: 201, overwrite: {some: false}}), false);
  assert.equal((await get(compatible, 2n)).some, 200);
  assert.equal(await put(compatible, v2, {player: 9n, score: 202, overwrite: {some: false}}), true);
  assert.equal((await get(compatible, 9n)).some, 202);
  report.checks.push('The original writer and full page survived compatible KEEP. The new caller could opt into labels and protect an existing score.');

  const incompatible = await installBaseline();
  await keep(incompatible, breaking);
  assert.equal((await get(incompatible, 2n)).some, seed[1].score);
  await assert.rejects(put(incompatible, v1, {player: 2n, score: 200}), /invalid or excessive evolving Wire arguments/);
  assert.equal((await get(incompatible, 2n)).some, seed[1].score);
  assert.equal(await put(incompatible, breaking, {player: 0n, score: 209, overwrite: true}), true);
  assert.equal((await get(incompatible, 0n)).some, 209);
  report.checks.push('The breaking image was prepared and admitted by KEEP. Its required tag rejected the original writer. Its generated writer inserted a new score.');

  const expanded = await page(incompatible, v1);
  assert.deepEqual(expanded, labelled);
  assert.deepEqual(core(decode(v2, expanded)), seed);
  assert.throws(() => decode(v1, expanded), /wire limit/);
  const short = await page(incompatible, v1, {first_player: 8n});
  assert.deepEqual(core(decode(v1, short)), seed.slice(-1));
  const legacyCap = v1.descriptor.methods.find(method => method.name === 'score_page').responseBytes;
  assert.ok(original.length <= legacyCap && expanded.length > legacyCap);
  report.replyBytes = {legacyCap, original: original.length, expanded: expanded.length, short: short.length};
  report.checks.push('The old client skipped the optional label in a short reply. The same label exceeded its byte cap across a full page.');
  report.status = 'PASS';
  for (const check of report.checks) console.log(check);
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, result, report);
}
