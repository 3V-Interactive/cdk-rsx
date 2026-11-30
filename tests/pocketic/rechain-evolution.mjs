import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated, loadGeneratedArtifact} from './generated-artifact.mjs';
import {blockHeaderSchema, hashV3Block, verifyTipCertificate, wireHeaderEncoder} from './rechain-verification.mjs';
import {createSession, pocketIcHashes} from './session.mjs';

const [v1Stem, v2Stem, binary, output] = process.argv.slice(2);
assert.ok(v1Stem && v2Stem && binary && output, 'Pass both artifact stems, the PocketIC binary, and a fresh result directory');
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use a private local PocketIC session');
const {pin, sha256: binarySha256} = await pocketIcHashes(binary, {consumer: true});
assert.equal(binarySha256, pin, 'PocketIC binary must match a supported pin');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, item) => typeof item === 'bigint' ? item.toString() : item, 2) + '\n';

async function load(stem, features) {
  const {manifest, filesChecked, hashes, wasm, descriptor, wire, createPayloadCodec, constructor: init} =
    await loadGeneratedArtifact(stem);
  assert.deepEqual(manifest.features, features);
  // A fixed Wire record payload has the ordinary outer empty extension block.
  const record = createPayloadCodec({schema: {k: 'extension-tuple',
    items: [{k: 'ref', name: 'FixtureRecord'}], extensions: []}, bytes: 32, nodes: 64, depth: 8}, descriptor.types);
  const transfer = createPayloadCodec({schema: {k: 'ref', name: 'FixtureTransfer'},
    bytes: 24, nodes: 32, depth: 8}, descriptor.types);
  const evidence = {commit: manifest.commit, features, files_checked: filesChecked,
    source_records_sha256: sha(JSON.stringify(manifest.sources)), wasm_sha256: manifest.wasmSha256,
    descriptor_sha256: hashes['.wire.json'], client_sha256: hashes['.wire.ts']};
  const encodeHeader = wireHeaderEncoder(blockHeaderSchema(descriptor), descriptor.types, createPayloadCodec);
  return {wasm, wire, init, record, transfer, encodeHeader, evidence};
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

const call = (id, method, ...args) => callGenerated(pic, id, operator, method, args);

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

async function verifyTip(source, archive, snapshot) {
  // Rechain may defer publication during writing bursts. Let its Reactor timer run.
  await pic.advanceTime(1001);
  for (let i = 0; i < 6; i++) await pic.tick();
  const proof = ok(await call(source, v1.wire.get_tip_certificate)).some;
  await verifyTipCertificate(pic, source, proof);
  assert.equal(proof.tips.length, 1);
  const [tip] = proof.tips;
  assert.equal(tip.chain, 0);
  assert.equal(tip.tip.tag, 'Tip');
  assert.equal(tip.tip.value.index, snapshot.next_block - 1n);
  const certifiedHash = Uint8Array.from(tip.tip.value.hash);
  assert.deepEqual(certifiedHash, Uint8Array.from(snapshot.last_hash.some));

  // Check the original bytes on both sides of the fixture's archive boundary.
  const prefix = await range(archive, 0n, 4n);
  const suffix = await range(source, 4n, snapshot.next_block - 4n);
  const blocks = [...prefix.blocks, ...suffix.blocks];
  assert.equal(prefix.blocks.length, 4);
  assert.equal(BigInt(blocks.length), snapshot.next_block);
  let parent = null;
  for (const [offset, {id, block}] of blocks.entries()) {
    const {context} = block.header;
    assert.equal(id, BigInt(offset));
    assert.equal(context.index, id);
    assert.equal(context.chain, tip.chain);
    assert.deepEqual(Uint8Array.from(context.source), source.toUint8Array());
    assert.deepEqual(context.phash === null ? null : Uint8Array.from(context.phash.some), parent);
    assert.equal(block.disclosure.tag, 'Original');
    parent = hashV3Block(block, v1.encodeHeader);
  }
  assert.deepEqual(parent, certifiedHash);
  return proof;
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
  const servedNote = (await range(archive, 3n, 1n)).blocks[0];
  assert.throws(() => hashV3Block(servedNote.block, v1.encodeHeader), /body\/opening commitment mismatch/);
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
  await verifyTip(source, archive, old);
  pass('The V1 indexer and generated client refused the tampered unknown note and verified the intact history to the signed tip.');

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
  const proof = await verifyTip(source, archive, current);
  pass('V1 stopped at an unknown required fee. A new V2 projection replayed the full history and recorded both new kinds.');

  assert.equal(ok(await call(source, v1.wire.publish_transfer, {amount: 600n})), 6n);
  assert.equal(ok(await call(source, v2.wire.publish_invalid_transfer)), 7n);
  assert.match((await call(newIndexer, v2.wire.scan, 4)).err, /^malformed action 1:/);
  assert.deepEqual(ok(await call(newIndexer, v2.wire.snapshot)), current);
  pass('A committed malformed known action refused the whole batch before projecting its valid leading transfer.');

  const changedTip = structuredClone(proof);
  changedTip.tips[0].tip.value.hash[0] ^= 1;
  await assert.rejects(() => verifyTipCertificate(pic, source, changedTip));
  const changedWitness = structuredClone(proof);
  changedWitness.hash_tree[changedWitness.hash_tree.length - 1] ^= 1;
  await assert.rejects(() => verifyTipCertificate(pic, source, changedWitness));
  await pic.advanceTime(6 * 60 * 1000);
  await assert.rejects(() => verifyTipCertificate(pic, source, proof), /signed more than 5 minutes in the past/);
  pass('Certificate verification rejected an altered tip, an altered witness, and a stale proof.');

  await writeFile(join(output, 'result.json'), json({status: 'PASS', checks, snapshots,
    artifacts: {v1: v1.evidence, v2: v2.evidence}, server_sha256: binarySha256,
    runner_sha256: sha(await readFile(new URL(import.meta.url))),
    verifier_sha256: sha(await readFile(new URL('./rechain-verification.mjs', import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), json({status: 'FAIL', checks, snapshots, error: String(error)}));
  throw error;
} finally {
  await session.shutdown();
}
