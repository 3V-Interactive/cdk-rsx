import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct} from '@icp-sdk/core/agent';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from './session.mjs';
import {verifyBuild} from './verify-build.mjs';

const [v1Stem, v2Stem, binary, output] = process.argv.slice(2);
assert.ok(v1Stem && v2Stem && binary && output, 'Pass both artifact stems, the PocketIC binary, and a fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC session');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';

async function load(stem, features) {
  stem = resolve(stem);
  const {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.deepEqual(manifest.features, features);
  const wasm = await readFile(stem + '.wasm');
  const descriptorBytes = await readFile(stem + '.wire.json');
  const clientBytes = await readFile(stem + '.wire.ts');
  const descriptor = JSON.parse(descriptorBytes);
  const wire = await import(pathToFileURL(stem + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const ctor = descriptor.constructor;
  const init = createPayloadCodec({schema: ctor.request, bytes: ctor.requestBytes,
    nodes: ctor.requestNodes, depth: ctor.requestDepth}, descriptor.types);
  // A fixed Wire record payload has the ordinary outer empty extension block.
  const record = createPayloadCodec({schema: {k: 'extension-tuple',
    items: [{k: 'ref', name: 'FixtureRecord'}], extensions: []}, bytes: 32, nodes: 64, depth: 8}, descriptor.types);
  const transfer = createPayloadCodec({schema: {k: 'ref', name: 'FixtureTransfer'},
    bytes: 24, nodes: 32, depth: 8}, descriptor.types);
  const evidence = {commit: manifest.commit, features, files_checked: filesChecked,
    source_records_sha256: sha(JSON.stringify(manifest.sources)), wasm_sha256: sha(wasm),
    descriptor_sha256: sha(descriptorBytes), client_sha256: sha(clientBytes)};
  return {wasm, wire, init, record, transfer, evidence};
}

const v1 = await load(v1Stem, []);
const v2 = await load(v2Stem, ['evolution-v2']);
assert.notEqual(v1.evidence.wasm_sha256, v2.evidence.wasm_sha256);
assert.notEqual(v1.evidence.client_sha256, v2.evidence.client_sha256);
assert.equal(v1.wire.publish_note, undefined);
const operator = Principal.selfAuthenticating(Uint8Array.of(3, 6));
const checks = [];
const snapshots = {};
const pass = message => { checks.push(message); console.log(message); };

await mkdir(output);
const session = await createSession({binary, subnets: 1});
const {pic} = session;

async function call(id, method, ...args) {
  const request = {canisterId: id, sender: operator, method: method.methodName, arg: method.encodeRequest(args)};
  return method.decodeResponse(await (method.mode === 'query' ? pic.queryCall(request) : pic.updateCall(request)));
}

function ok(reply) {
  assert.ok(Object.hasOwn(reply, 'ok'), json(reply));
  return reply.ok;
}

async function range(id, start, length) {
  return ok(await call(id, v1.wire.get_blocks, [{start, length}], null));
}

function disclosed(item, kind) {
  assert.equal(item.block.disclosure.tag, 'Original');
  const {payload} = item.block.disclosure.value;
  const [record] = v1.record.decode(payload);
  assert.deepEqual(v1.record.encode([record]), payload);
  assert.equal(record.kind, kind);
  return record;
}

async function verifyTip(id, snapshot) {
  // Rechain may defer publication during writing bursts. Let its Reactor timer run.
  await pic.advanceTime(1001);
  for (let i = 0; i < 6; i++) await pic.tick();
  const proof = ok(await call(id, v1.wire.get_tip_certificate)).some;
  const rootKey = await pic.getPubKey(await pic.getCanisterSubnetId(id));
  const certificate = await Certificate.create({certificate: proof.certificate, rootKey: Uint8Array.from(rootKey),
    principal: {canisterId: id}, disableTimeVerification: true});
  const tree = Cbor.decode(proof.hash_tree);
  const root = lookupResultToBuffer(certificate.lookup_path(['canister', id.toUint8Array(), 'certified_data']));
  assert.ok(root);
  assert.deepEqual(Buffer.from(await reconstruct(tree)), Buffer.from(root));
  const tipPath = label => ['rechain', 'chains', Uint8Array.of(0), label];
  const leaf = label => Buffer.from(lookupResultToBuffer(lookup_path(tipPath(label), tree)));
  const [tip] = proof.tips;
  const index = snapshot.next_block - 1n;
  assert.equal(tip.chain, 0);
  assert.equal(tip.tip.tag, 'Tip');
  assert.equal(tip.tip.value.index, index);
  assert.deepEqual(leaf('state'), Buffer.of(2));
  assert.deepEqual(leaf('last_block_index'), Buffer.of(Number(index))); // fixture is capped at 16 records
  assert.deepEqual(leaf('last_block_hash'), Buffer.from(tip.tip.value.hash));
  assert.deepEqual(leaf('last_block_hash'), Buffer.from(snapshot.last_hash.some));
}

try {
  const ids = [];
  for (let i = 0; i < 4; i++) {
    ids.push(await pic.createCanister({sender: operator, controllers: [operator], cycles: 100_000_000_000_000n}));
  }
  const [source, archive, oldIndexer, newIndexer] = ids;
  const constructor = (image, role) => image.init.encode([[role, source.toUint8Array(), archive.toUint8Array()]]);
  const install = (id, image, role) => pic.installCode({canisterId: id, sender: operator,
    wasm: image.wasm, arg: constructor(image, role)});
  await install(archive, v1, 1);
  await install(source, v1, 0);
  await install(oldIndexer, v1, 2);

  assert.equal(ok(await call(source, v1.wire.publish_transfer, {amount: 11n})), 0n);
  assert.equal(ok(await call(source, v1.wire.publish_transfer, {amount: 47n})), 1n);
  assert.deepEqual(ok(await call(source, v1.wire.move_prefix, 2n)), {some: [0n, 2]});
  assert.equal(ok(await call(oldIndexer, v1.wire.scan, 1)).next_block, 1n);
  const original = (await range(archive, 0n, 1n)).blocks[0];
  const historical = disclosed(original, 1);
  const previousTransfer = v2.transfer.decode(historical.body);
  assert.deepEqual({...previousTransfer}, {amount: 11n, memo: null});
  assert.deepEqual(v2.transfer.encode(previousTransfer), historical.body);
  await pic.upgradeCanister({canisterId: source, sender: operator, wasm: v2.wasm, arg: constructor(v2, 0),
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  assert.deepEqual((await range(archive, 0n, 1n)).blocks[0], original);
  assert.equal(ok(await call(source, v1.wire.publish_transfer, {amount: 139n})), 2n);
  assert.equal(ok(await call(source, v2.wire.publish_note, 55n)), 3n);
  assert.equal(ok(await call(source, v2.wire.publish_transfer, {amount: 1009n, memo: {some: 815}})), 4n);
  pass('Populated V1 source admitted V2 and retained old calls, archive bytes and indices.');

  assert.deepEqual(ok(await call(source, v1.wire.move_prefix, 4n)), {some: [2n, 2]});
  const redirect = (await range(source, 2n, 3n)).archived_blocks[0];
  assert.deepEqual(Buffer.from(redirect.callback.principal), Buffer.from(archive.toUint8Array()));
  assert.deepEqual(redirect.args.map(arg => ({...arg})), [{start: 2n, length: 2n}]);
  const note = disclosed((await range(archive, 3n, 1n)).blocks[0], 3);
  assert.equal(note.group, 2);
  const transfer = disclosed((await range(source, 4n, 1n)).blocks[0], 1);
  assert.deepEqual({...v1.transfer.decode(transfer.body)}, {amount: 1009n});
  const evolved = v2.transfer.decode(transfer.body);
  assert.equal(evolved.amount, 1009n);
  assert.equal(evolved.memo.some, 815);
  assert.deepEqual(v2.transfer.encode(evolved), transfer.body);
  pass('The generated codecs reproduced the Rust bytes for the fixed envelope and evolving transfer body.');
  pass('The original V1 archive stored V2 records and the old payload decoder ignored a present V2 memo.');

  const resume = ok(await call(oldIndexer, v1.wire.scan, 4));
  assert.deepEqual({...resume}, {first_block: 1n, supplied: 1, accepted: 1, next_block: 2n,
    source_calls: 0, archive_calls: 1});
  assert.equal(ok(await call(oldIndexer, v1.wire.scan, 1)).next_block, 3n);
  const beforeUnknown = ok(await call(oldIndexer, v1.wire.snapshot));
  ok(await call(archive, v1.wire.corrupt_archive, true));
  const corrupted = await call(oldIndexer, v1.wire.scan, 4);
  assert.match(corrupted.err, /InvalidRecord \{ id: 3/);
  assert.deepEqual(ok(await call(oldIndexer, v1.wire.snapshot)), beforeUnknown);
  ok(await call(archive, v1.wire.corrupt_archive, false));
  assert.deepEqual({...ok(await call(oldIndexer, v1.wire.scan, 4))}, {
    first_block: 3n, supplied: 1, accepted: 1, next_block: 4n, source_calls: 0, archive_calls: 1,
  });
  assert.deepEqual(ok(await call(oldIndexer, v1.wire.snapshot)).rows, beforeUnknown.rows);
  assert.equal(ok(await call(oldIndexer, v1.wire.scan, 4)).next_block, 5n);
  assert.deepEqual(ok(await call(oldIndexer, v1.wire.projection_entries)), [
    [0n, 1, 11n], [1n, 1, 47n], [2n, 1, 139n], [4n, 1, 1009n],
  ]);
  const old = snapshots.old = ok(await call(oldIndexer, v1.wire.snapshot));
  assert.equal(old.active_permits, 0);
  await verifyTip(source, old);
  pass('The still-installed V1 indexer refused a tampered unknown note, then verified the intact note and reached the signed tip.');

  assert.equal(ok(await call(source, v2.wire.publish_fee, 7n)), 5n);
  assert.match((await call(oldIndexer, v1.wire.scan, 4)).err, /^unsupported required action 2$/);
  assert.deepEqual(ok(await call(oldIndexer, v1.wire.snapshot)), old);
  await install(newIndexer, v2, 2);
  assert.equal(ok(await call(newIndexer, v2.wire.scan, 4)).next_block, 4n);
  assert.equal(ok(await call(newIndexer, v2.wire.scan, 4)).next_block, 6n);
  assert.deepEqual(ok(await call(newIndexer, v2.wire.projection_entries)), [
    [0n, 1, 11n], [1n, 1, 47n], [2n, 1, 139n], [3n, 3, 55n], [4n, 1, 1009n], [5n, 2, 7n],
  ]);
  const current = snapshots.current = ok(await call(newIndexer, v2.wire.snapshot));
  assert.equal(current.active_permits, 0);
  await verifyTip(source, current);
  pass('V1 stopped at an unknown required fee. A new V2 projection replayed the full history and recorded both new kinds.');

  assert.equal(ok(await call(source, v1.wire.publish_transfer, {amount: 600n})), 6n);
  assert.equal(ok(await call(source, v2.wire.publish_invalid_transfer)), 7n);
  assert.match((await call(newIndexer, v2.wire.scan, 4)).err, /^malformed action 1:/);
  assert.deepEqual(ok(await call(newIndexer, v2.wire.snapshot)), current);
  pass('A committed malformed known action refused the whole batch before projecting its valid leading transfer.');

  await writeFile(join(output, 'result.json'), json({status: 'PASS', checks, snapshots,
    artifacts: {v1: v1.evidence, v2: v2.evidence}, server_sha256: sha(await readFile(binary)),
    runner_sha256: sha(await readFile(new URL(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({status: 'FAIL', checks, snapshots, error: String(error)}));
  throw error;
} finally {
  await session.shutdown();
}
