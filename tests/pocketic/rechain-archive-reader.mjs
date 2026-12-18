import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {blockHeaderSchema, hashV3Block, wireHeaderEncoder} from './rechain-verification.mjs';
import {createSession, pocketIcSha256} from './session.mjs';

const [artifact, binary, output] = process.argv.slice(2);
assert.ok(artifact && binary && output, 'Pass the artifact stem, PocketIC binary, and fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'This regression uses its own PocketIC server');
const binarySha256 = await pocketIcSha256(binary);

const {manifest, filesChecked, wasm, wire, descriptor, createPayloadCodec, constructor: init} =
  await loadGeneratedArtifact(artifact);
const encodeHeader = wireHeaderEncoder(blockHeaderSchema(descriptor), descriptor.types, createPayloadCodec);
const operator = Principal.selfAuthenticating(Uint8Array.of(1, 6));
const records = [11n, 47n, 139n, 1009n, 909n];
const checks = [];
const snapshots = {};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';

await mkdir(output);
const session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
const {pic} = session;
const pass = name => { checks.push(name); console.log(name); };

const call = (canisterId, spec, ...args) => callGenerated(pic, canisterId, operator, spec, args);

function ok(result) {
  assert.ok(Object.hasOwn(result, 'ok'), json(result));
  return result.ok;
}

try {
  const ids = [];
  for (let role = 0; role < 3; role++) {
    ids.push(await pic.createCanister({sender: operator, controllers: [operator], cycles: 100_000_000_000_000n}));
  }
  const [source, archive, indexer] = ids;
  const constructor = role => init.encode([[role, source.toUint8Array(), archive.toUint8Array()]]);
  for (const role of [1, 0, 2]) {
    await pic.installCode({canisterId: ids[role], sender: operator, wasm, arg: constructor(role)});
  }

  for (const [index, record] of records.entries()) {
    assert.equal(ok(await call(source, wire.publish, record)), BigInt(index));
  }
  assert.deepEqual(ok(await call(source, wire.move_prefix, 3n)), {some: [0n, 3]});
  const served = ok(await call(source, wire.get_blocks, [{start: 0n, length: 4n}], null));
  assert.deepEqual(served.blocks.map(({id}) => id), [3n]);
  assert.equal(served.archived_blocks.length, 1);
  const [redirect] = served.archived_blocks;
  assert.deepEqual(Buffer.from(redirect.callback.principal), Buffer.from(archive.toUint8Array()));
  assert.equal(redirect.callback.method, 'get_blocks');
  assert.deepEqual(redirect.args.map(range => ({...range})), [{start: 0n, length: 3n}]);
  pass('The Rechain source archives three records and advertises their real peer redirect.');

  const sourceLimits = (await call(source, wire.get_read_limits)).some;
  const archiveLimits = (await call(archive, wire.get_read_limits)).some;
  assert.equal(sourceLimits.max_block_request_ranges, 1_001);
  assert.equal(archiveLimits.max_block_request_ranges, 1);
  assert.equal(await call(indexer, wire.get_read_limits), null);
  const liveRange = {start: 0n, length: 4n};
  const emptyRange = {start: 0n, length: 0n};
  const atSourceCap = [liveRange, ...Array(sourceLimits.max_block_request_ranges - 1).fill(emptyRange)];
  assert.deepEqual(ok(await call(source, wire.get_blocks, atSourceCap, null)), served);
  const overSourceCap = await call(source, wire.get_blocks, [...atSourceCap, emptyRange], null);
  assert.equal(overSourceCap.err.tag, 'ReadRejected');
  assert.equal(overSourceCap.err.value, 'too many block ranges requested (max 1001)');
  const archived = ok(await call(archive, wire.get_blocks, redirect.args, null));
  assert.deepEqual(archived.blocks.map(({id}) => id), [0n, 1n, 2n]);
  const overArchiveCap = await call(archive, wire.get_blocks, [...redirect.args, emptyRange], null);
  assert.equal(overArchiveCap.err.tag, 'ReadRejected');
  assert.equal(overArchiveCap.err.value, 'too many block ranges requested (max 1)');
  assert.deepEqual(ok(await call(source, wire.get_blocks, [liveRange], null)), served);
  assert.deepEqual(ok(await call(archive, wire.get_blocks, redirect.args, null)), archived);
  pass('Generated clients discover and verify different range caps for the populated source and archive.');

  assert.deepEqual({...ok(await call(indexer, wire.scan, 1))}, {
    first_block: 0n, supplied: 4, accepted: 1, next_block: 1n, source_calls: 1, archive_calls: 1,
  });
  const before = snapshots.prefix = ok(await call(indexer, wire.snapshot));
  assert.equal(before.next_block, 1n);
  assert.equal(before.active_permits, 0);
  assert.equal(before.last_hash?.some.length, 32);
  assert.deepEqual(before.rows, records.slice(0, 1));
  await pic.upgradeCanister({
    canisterId: indexer, sender: operator, wasm, arg: constructor(2),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
  });
  assert.deepEqual(ok(await call(indexer, wire.snapshot)), before);
  pass('A drained same-image KEEP preserves the partially accepted checkpoint and projection.');

  ok(await call(archive, wire.corrupt_archive, true));
  const rejected = await call(indexer, wire.scan, 4);
  assert.match(rejected.err, /^Reader rejected response: InvalidRecord/);
  assert.deepEqual(ok(await call(indexer, wire.snapshot)), before);
  ok(await call(archive, wire.corrupt_archive, false));
  pass('A corrupted archive response leaves the checkpoint and projected rows unchanged.');

  assert.deepEqual({...ok(await call(indexer, wire.scan, 4))}, {
    first_block: 1n, supplied: 2, accepted: 2, next_block: 3n, source_calls: 0, archive_calls: 1,
  });
  assert.deepEqual({...ok(await call(indexer, wire.scan, 4))}, {
    first_block: 3n, supplied: 2, accepted: 2, next_block: 5n, source_calls: 1, archive_calls: 0,
  });
  const final = snapshots.resumed = ok(await call(indexer, wire.snapshot));
  assert.equal(final.active_permits, 0);
  assert.equal(final.next_block, 5n);
  assert.notDeepEqual(final.last_hash, before.last_hash);
  assert.deepEqual(final.rows, records);
  assert.equal(ok(await call(indexer, wire.scan, 4)).accepted, 0);
  assert.deepEqual(ok(await call(indexer, wire.snapshot)), final);
  pass('Resume uses the saved archive route, then reads the live tail and projects every record exactly once.');

  // The host computes the expected business rows from the submitted transfers
  // and hashes each acknowledged boundary independently of the Reader cursor.
  const live = ok(await call(source, wire.get_blocks, [{start: 3n, length: 2n}], null));
  assert.deepEqual(live.blocks.map(({id}) => id), [3n, 4n]);
  const blocks = [...archived.blocks, ...live.blocks];
  const expectedEntries = n => records.slice(0, n).map((value, i) => [BigInt(i), 1, value]);
  function checkProjection({rows, entries}, n) {
    assert.deepEqual(entries, expectedEntries(n), 'projection differs from the acknowledged prefix');
    assert.deepEqual(rows, records.slice(0, n));
  }
  async function readPrefix(id, n) {
    const state = ok(await call(id, wire.snapshot));
    assert.equal(state.next_block, BigInt(n));
    assert.equal(state.active_permits, 0);
    assert.deepEqual(Uint8Array.from(state.last_hash.some), hashV3Block(blocks[n - 1].block, encodeHeader));
    return {...state, entries: ok(await call(id, wire.projection_entries))};
  }
  async function startIndexer() {
    const id = await pic.createCanister({sender: operator, controllers: [operator], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId: id, sender: operator, wasm, arg: constructor(2)});
    assert.equal(ok(await call(id, wire.scan, 1)).accepted, 1);
    checkProjection(await readPrefix(id, 1), 1);
    return id;
  }
  const probe = (id, tag) => call(id, wire.probe_prefix, {tag, value: null});
  const recovery = await startIndexer();
  await assert.rejects(probe(recovery, 'Trap'), /intentional trap after prefix write/);
  checkProjection(snapshots.afterTrap = await readPrefix(recovery, 1), 1);
  pass('A callback trap after a projection write rolls back the row and leaves the first checkpoint usable.');

  const stopped = await probe(recovery, 'Error');
  assert.equal(stopped.err, 'stopped after one of two records');
  const partial = snapshots.afterError = await readPrefix(recovery, 2);
  checkProjection(partial, 2);
  await pic.upgradeCanister({
    canisterId: recovery, sender: operator, wasm, arg: constructor(2),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]},
  });
  assert.deepEqual(await readPrefix(recovery, 2), partial);
  assert.deepEqual({...ok(await call(recovery, wire.scan, 4))}, {
    first_block: 2n, supplied: 1, accepted: 1, next_block: 3n, source_calls: 0, archive_calls: 1,
  });
  checkProjection(await readPrefix(recovery, 3), 3);
  assert.deepEqual({...ok(await call(recovery, wire.scan, 4))}, {
    first_block: 3n, supplied: 2, accepted: 2, next_block: 5n, source_calls: 1, archive_calls: 0,
  });
  checkProjection(snapshots.afterRetry = await readPrefix(recovery, 5), 5);
  pass('An error commits exactly one of two rows. KEEP and retry resume at the next archive row and finish live.');

  // An isolated bad projection acknowledges one while writing both. The cursor
  // and hash still match, so the business-state assertion must catch it.
  const faulty = await startIndexer();
  assert.deepEqual(await probe(faulty, 'WriteExtra'), stopped);
  const extra = snapshots.extraRow = await readPrefix(faulty, 2);
  checkProjection(extra, 3);
  assert.throws(() => checkProjection(extra, 2), /projection differs from the acknowledged prefix/);
  pass('The independent projection check rejects one excess business row despite a correct cursor and hash.');

  await writeFile(join(output, 'result.json'), json({
    status: 'PASS', checks, snapshots, rejected,
    server: {path: binary, sha256: binarySha256}, ownedInstance: pic.client.instancePath,
    artifact: {
      commit: manifest.commit, wasm_sha256: manifest.wasmSha256, files_checked: filesChecked,
      source_records_sha256: sha(JSON.stringify(manifest.sources)),
    },
    runner_sha256: sha(await readFile(new URL(import.meta.url))),
  }));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({status: 'FAIL', checks, snapshots, error: String(error)}));
  throw error;
} finally {
  await session.shutdown();
}
