// Actual KEEP qualification for the explicit future-reader-only inbox profile.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative} from 'node:path';
import {pathToFileURL} from 'node:url';
const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => { const value = option(name); assert.ok(value, `Missing --${name}`); return resolve(value); };
const source = required('source-root'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'));
const load = path => import(pathToFileURL(join(source, path)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';
const artifacts = {}, checks = [], rejections = [], snapshots = {};
await mkdir(output, {recursive: false});
for (const name of ['v1', 'v2']) {
  const stem = required(name), {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  artifacts[name] = {manifest, filesChecked, wasm: await readFile(stem + '.wasm'),
    iface: JSON.parse(await readFile(stem + '.wire.json', 'utf8'))};
}
const client = JSON.parse(await readFile(join(source, 'tests/pocketic/node_modules/@dfinity/pic/package.json'), 'utf8'));
assert.equal(client.version, '0.16.1');
const session = await createSession({stateDirectory: join(source, 'tests/tmp/pocketic-state'), binary, subnets: 1});
const {pic} = session;
const pass = name => { checks.push(name); console.log(name); };
const actor = (id, artifact) => createWireActor({pic, canisterId: id, interface: artifact.iface});
async function until(name, test) {
  for (let round = 0; round < 200; round++) { if (await test()) return; await pic.tick(); }
  throw new Error(`did not settle: ${name}`);
}
async function keep(id, artifact) {
  for (let round = 0; round < 16; round++) await pic.tick();
  return pic.upgradeCanister({canisterId: id, wasm: gzipSync(artifact.wasm),
    arg: encodeWireInit(artifact.iface, []),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
}
async function rejects(name, pattern, action) {
  await assert.rejects(action, error => {
    const message = String(error); rejections.push({name, message}); return pattern.test(message);
  });
}
function physicallyIdle(state) {
  return state.outgoing === 0n && state.active_calls === 0 && state.callback_units === 0 && state.permits === 0;
}
try {
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(artifacts.v1.wasm), arg: encodeWireInit(artifacts.v1.iface, [])});
  let app = actor(id, artifacts.v1);
  const body = [0, 255, 128, 1, 0, 13, 10, 254], operation = [255, 0, 7, 128];
  await app.queue_future(body, operation);
  await until('generation-two inbox retained after its physical delivery exits', async () => {
    const state = await app.state(); return state.incoming === 1n && physicallyIdle(state);
  });
  const stored = snapshots.stored = await app.state();
  assert.equal(stored.reader, 1); assert.equal(stored.accepted, 1n);
  assert.deepEqual(stored.sequences, [1n]); assert.deepEqual(stored.waiting, [{some: 2}]);
  assert.equal(stored.deliveries, 0n); assert.equal(stored.processed, 0n);
  assert.equal(stored.strict_drain, false); assert.equal(stored.reader_upgrade_ready, true);
  for (let round = 0; round < 20; round++) await pic.tick();
  assert.deepEqual(await app.state(), stored);
  pass('reader one acknowledges and retains the future frame without decoding or polling it');

  assert.equal(await app.replay_packet(), 1n);
  const replayed = snapshots.replayedBeforeUpgrade = await app.state();
  assert.equal(replayed.accepted, 1n); assert.equal(replayed.duplicates, 1n);
  assert.equal(replayed.incoming, 1n); assert.equal(replayed.deliveries, 0n);
  pass('an exact physical retry returns the stored sequence prefix without duplicate admission');

  await app.controls(true);
  const beforeTrap = snapshots.beforeRestoreTrap = await app.state();
  await rejects('restoration rollback', /intentional reader restore rollback/, () => keep(id, artifacts.v2));
  assert.deepEqual(await app.state(), beforeTrap);
  await app.controls(false);
  pass('a trap after reader promotion rolls back retained writes and restores the old controller');

  await keep(id, artifacts.v1); app = actor(id, artifacts.v1);
  assert.deepEqual(await app.state(), replayed);
  pass('same-reader KEEP retains the unsupported original frame and sequence without scheduling it');

  await keep(id, artifacts.v2); app = actor(id, artifacts.v2);
  await until('upgraded reader handles original frame', async () => (await app.state()).deliveries === 1n);
  const completed = snapshots.completed = await app.state();
  assert.equal(completed.reader, 2); assert.equal(completed.promoted, 1n);
  assert.equal(completed.incoming, 0n); assert.equal(completed.processed, 1n);
  assert.equal(completed.accepted, 1n); assert.equal(completed.duplicates, 1n);
  assert.deepEqual(Array.from(completed.body), body); assert.deepEqual(Array.from(completed.operation), operation);
  assert.equal(completed.strict_drain, true); assert.ok(physicallyIdle(completed));
  pass('new-reader KEEP promotes the original exact bytes and operation and processes them once');

  assert.equal(await app.replay_packet(), 1n);
  const afterReplay = snapshots.replayedAfterProcessing = await app.state();
  assert.equal(afterReplay.duplicates, 2n); assert.equal(afterReplay.deliveries, 1n);
  assert.equal(afterReplay.processed, 1n); assert.deepEqual(Array.from(afterReplay.body), body);
  await keep(id, artifacts.v2); app = actor(id, artifacts.v2);
  const rebound = snapshots.sameReaderRebound = await app.state();
  assert.deepEqual(rebound, {...afterReplay, promoted: 0n});
  pass('replay and same-reader reconstruction preserve the accepted cursor and never reprocess the frame');

  await rejects('reader downgrade', /Reactor reader version cannot decrease/, () => keep(id, artifacts.v1));
  assert.deepEqual(await app.state(), rebound);
  pass('reader downgrade rejects and rolls back to the admitted reader-two image');

  await writeFile(join(output, 'result.json'), json({status: 'PASS', checks, rejections, snapshots,
    server: {path: binary, sha256: sha(await readFile(binary))}, ownedInstance: pic.client.instancePath,
    clientVersion: client.version, preUpgradeIdleRounds: 16,
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, artifact]) => [name,
      {commit: artifact.manifest.commit, wasm_sha256: sha(artifact.wasm), files_checked: artifact.filesChecked}])),
    runner_sha256: sha(await readFile(new URL(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({status: 'FAIL', checks, rejections, snapshots, error: String(error)}));
  throw error;
} finally { await session.shutdown(); }
