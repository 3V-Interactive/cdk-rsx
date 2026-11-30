import assert from 'node:assert/strict';
import {mkdir, open} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {canisterStatus, createSession, finishSessionReport, pocketIcHashes, untilTick} from './session.mjs';

const {positionals, values} = parseArgs({allowPositionals: true, options: {
  reindex: {type: 'string'}, recode: {type: 'string'},
}});
const [example, artifact, binary, destination] = positionals;
assert.ok((example === 'ashroot-mixed' || example === 'reactor-peer') && positionals.length === 4
  && artifact && binary && destination,
  'Pass ashroot-mixed or reactor-peer, the artifact stem, the PocketIC binary, and a fresh result directory');
const migrate = values.reindex !== undefined || values.recode !== undefined;
assert.ok(!migrate || (example === 'ashroot-mixed' && values.reindex && values.recode),
  'Ashroot migrations require both --reindex and --recode artifact stems');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC session');
const output = resolve(destination);
await mkdir(output);
const result = await open(join(output, 'result.json'), 'wx');
const report = {status: 'FAIL', example, checks: []};
let session;

async function populateMixedTables(id, call) {
  await call(id, 'seed', 32);
  const before = await call(id, 'snapshot');
  for (const table of ['people', 'cars', 'passes', 'locks']) assert.equal(before[table].length, 32);
  return before;
}

async function mixedTables(pic, id, call, keep) {
  const before = await populateMixedTables(id, call);
  const stable = await pic.getStableMemory(id);
  assert.ok(stable.length > 0);
  await keep(id);
  assert.deepEqual(await call(id, 'snapshot'), before);
  assert.deepEqual(await pic.getStableMemory(id), stable);
  report.checks.push('Populated mixed tables and indexes survived same-image KEEP');

  const remove = (table, key) => call(id, 'remove', table, key, 10_000, 100_000, 4_000_000);
  assert.equal((await remove(0, 1n)).code, 5);
  assert.deepEqual(await call(id, 'snapshot'), before);
  assert.deepEqual(await pic.getStableMemory(id), stable);
  const unlock = await remove(3, 30_001n);
  assert.equal(unlock.code, 0);
  assert.equal(unlock.changed, 1n);
  const cascade = await remove(0, 1n);
  assert.equal(cascade.code, 0);
  assert.equal(cascade.changed, 3n);
  const after = await call(id, 'snapshot');
  for (const table of Object.keys(before).filter(name => name !== 'ages')) {
    assert.equal(after[table].length, 31);
  }
  report.checks.push('Restrict preserved the image and the unlocked diamond cascade removed each dependent row once');
}

async function ashrootMigrations(id, call, upgradeClient, reindex, recode) {
  const before = await populateMixedTables(id, call);
  assert.equal(await call(id, 'version'), 1n);
  const callV2 = await upgradeClient(id, reindex);
  assert.equal(await call(id, 'version'), 2n);

  const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;
  const ages = before.people.map(([id, person]) => [person.a, id]);
  ages.sort(([a, aId], [b, bId]) => compare(a, b) || compare(aId, bId));
  const reindexed = await call(id, 'snapshot');
  assert.deepEqual({...reindexed}, {...before, ages});
  assert.deepEqual(await callV2(id, 'snapshot'), reindexed);

  const added = {a: 30n, b: 2n, score: 140n, name: 33n};
  assert.equal((await callV2(id, 'insert', 0, 33n, added)).code, 0);
  const beforeRecode = await callV2(id, 'snapshot');
  assert.deepEqual(beforeRecode.people.slice(0, -1), before.people);
  const [addedId, addedRow] = beforeRecode.people.at(-1);
  assert.deepEqual([addedId, {...addedRow}], [33n, added]);
  assert.ok(beforeRecode.ages.some(([age, id]) => age === added.a && id === addedId));
  report.checks.push('V2 Reindex preserved the original rows and indexes and maintained the new age index on insert');

  const callV3 = await upgradeClient(id, recode);
  assert.equal(await call(id, 'version'), 3n);
  const recoded = await call(id, 'snapshot');
  const cars = beforeRecode.cars.map(([id, row]) => [id, {...row, a: 1n, b: row.a}]);
  const scores = beforeRecode.scores.map(([score, id]) => [score / 10n, id]);
  scores.sort(([a, aId], [b, bId]) => compare(b, a) || compare(aId, bId));
  assert.deepEqual({...recoded, cars: recoded.cars.map(([id, row]) => [id, {...row}])},
    {...beforeRecode, cars, scores, locks: [], countries: [], lock_passes: [], pass_owners: []});
  assert.deepEqual(await callV2(id, 'snapshot'), recoded);
  assert.deepEqual(await callV3(id, 'snapshot'), recoded);
  report.checks.push('V3 Recode converted car ownership and score indexes and kept the V2 insert readable by all three clients');

  const {code, deleted, nullified} = await callV3(id, 'remove_effects', 0, 1n, 10_000, 100_000, 4_000_000);
  assert.deepEqual([code, deleted, nullified], [0, 1n, 1n]);
  const after = await callV3(id, 'snapshot');
  assert.deepEqual(after.people, recoded.people.slice(1));
  assert.deepEqual({...after.cars[0][1]}, {...recoded.cars[0][1], a: 0n, b: 0n});
  assert.deepEqual(after.cars.slice(1), recoded.cars.slice(1));
  assert.deepEqual(after.car_owners, recoded.car_owners.slice(1));
  assert.deepEqual(after.passes, recoded.passes);
  report.checks.push('V3 SetNull cleared the converted owner, updated its reverse index, and preserved the pass');
}

async function reactorPeer(pic, sender, peer, call, keep) {
  await call(sender, 'add_peer', peer.toUint8Array());
  await call(peer, 'add_peer', sender.toUint8Array());
  const first = [11, 12, 13];
  const second = [21, 22];
  async function deliver(payload, count, expected) {
    await call(sender, 'send', payload);
    await untilTick(pic, `peer acknowledges and handles delivery ${count}`, async () => {
      const source = await call(sender, 'state');
      const target = await call(peer, 'state');
      return source.outgoing === 0n && source.active === 0 && source.permits === 0 && target.deliveries === count;
    });
    assert.equal((await call(sender, 'state')).decoded_acks, count);
    assert.deepEqual((await call(peer, 'state')).delivered, expected);
  }
  await deliver(first, 1n, first);
  report.checks.push('The peer handled the exact notification and the caller decoded its ACK and retired its permit');
  await keep(sender);
  await deliver(second, 2n, [...first, ...second]);
  report.checks.push('The drained sender restored its peer and delivered fresh work after KEEP');
}

async function loadImage(stem, features) {
  const image = await loadGeneratedArtifact(stem);
  assert.deepEqual(image.manifest.features.filter(feature => feature !== 'default').sort(), features);
  return image;
}

function artifactIdentity({manifest, manifestSha256, filesChecked}) {
  return {commit: manifest.commit, wasmSha256: manifest.wasmSha256, manifestSha256, filesChecked};
}

try {
  const {pin, sha256} = await pocketIcHashes(binary, {consumer: true});
  assert.equal(sha256, pin, 'PocketIC binary must match a supported pin');
  report.pocketIcSha256 = sha256;
  const image = await loadImage(artifact, example === 'ashroot-mixed' ? ['mixed'] : []);
  report.artifact = artifactIdentity(image);
  const reindex = migrate && await loadImage(values.reindex, ['mixed', 'v2']);
  const recode = migrate && await loadImage(values.recode, ['mixed', 'v2', 'v3']);
  if (migrate) report.successors = {reindex: artifactIdentity(reindex), recode: artifactIdentity(recode)};
  const arg = image.constructor.encode([null]);
  session = await createSession({binary, subnets: 1, stateDirectory: output});
  const {pic} = session;
  const sender = Principal.selfAuthenticating(Uint8Array.of(1));
  const callFor = ({wire}) => (id, name, ...args) => callGenerated(pic, id, sender, wire[name], args);
  const call = callFor(image);
  async function install() {
    const id = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, sender, wasm: image.wasm, arg});
    return id;
  }
  const keep = (id, next = image) => pic.upgradeCanister({canisterId: id, sender, wasm: next.wasm,
    arg: next.constructor.encode([null]),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  const upgradeClient = async (id, next) => {
    await keep(id, next);
    assert.equal((await canisterStatus(pic, id, sender)).moduleHash, next.manifest.wasmSha256);
    return callFor(next);
  };
  const id = await install();
  if (migrate) await ashrootMigrations(id, call, upgradeClient, reindex, recode);
  else if (example === 'ashroot-mixed') await mixedTables(pic, id, call, keep);
  else await reactorPeer(pic, id, await install(), call, keep);
  report.status = 'PASS';
  for (const check of report.checks) console.log(check);
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  await finishSessionReport(session, result, report);
}
