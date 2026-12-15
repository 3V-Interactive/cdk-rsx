// Node 24, used from the Rechain starter's test/rehearse.mjs. See verify-history.md.
import assert from 'node:assert/strict';
import { Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct } from '@icp-sdk/core/agent';
import { blake3 } from '@noble/hashes/blake3';

// Pin these from the app's src/history.rs, independently of the query replies.
const roadClosures = {
  chain: 0,
  genesis: new Uint8Array(32).fill(0x60),
  schema_id: new Uint8Array(32).fill(0x61),
  record_hook_id: new Uint8Array(32).fill(0x62),
  read_hook_id: new Uint8Array(32).fill(3),
};

function headerCodec({ descriptor: { methods, types }, createPayloadCodec }) {
  // Follow history_page -> Ok -> blocks[] -> block -> header in the local artifact.
  const field = (ref, name) => types[ref.name].fields.find(f => f.name === name).value;
  const method = methods.find(m => m.name === 'history_page');
  const row = field(method.response.items[0].ok, 'blocks').item;
  const header = field(field(row, 'block'), 'header');
  return createPayloadCodec({
    schema: { k: 'extension-tuple', items: [header], extensions: [] },
    bytes: 16_384, nodes: 16_384, depth: 32,
  }, types);
}

function hashHistory(image, blocks, canisterId, expected) {
  const codec = headerCodec(image);
  let parent = null;
  for (const [i, { header, disclosure, payload_commitment }] of blocks.entries()) {
    const { context } = header;
    assert.equal(header.format, 3);
    assert.deepEqual(Uint8Array.from(context.source), canisterId.toUint8Array());
    assert.deepEqual(Uint8Array.from(context.genesis), expected.genesis);
    assert.equal(context.chain, expected.chain);
    assert.equal(context.index, BigInt(i));
    if (i === 0) assert.equal(context.phash, null);
    else assert.deepEqual(Uint8Array.from(context.phash.some), parent, 'broken parent link');
    for (const key of ['schema_id', 'record_hook_id', 'read_hook_id']) {
      assert.deepEqual(Uint8Array.from(context.contract[key]), expected[key]);
    }

    // This public chain discloses every original body.
    assert.equal(context.contract.commitment.tag, 'Public');
    assert.equal(context.blinding_epoch, 0n);
    assert.equal(disclosure.tag, 'Original');
    const { opening, payload } = disclosure.value;
    const blind = Uint8Array.from(opening);
    assert.deepEqual(blind, new Uint8Array(32));
    const length = Buffer.alloc(8);
    length.writeBigUInt64LE(BigInt(payload.length));
    const body = blake3.create().update('rechain/body-commitment/v3\0')
      .update(blind).update(length).update(payload).digest();
    assert.deepEqual(Uint8Array.from(payload_commitment), body, 'body commitment mismatch');

    // Only the header loses its one-byte empty message extension block.
    const frame = codec.encode([header]);
    assert.equal(frame.at(-1), 0);
    parent = blake3.create().update('rechain/header-chain/v3\0')
      .update(frame.subarray(0, -1)).update(body).digest();
  }
  return parent;
}

function uleb128(index) {
  const bytes = [];
  do {
    const low = Number(index & 127n);
    index >>= 7n;
    bytes.push(index ? low | 128 : low);
  } while (index);
  return Uint8Array.from(bytes);
}

export async function verifyHistory({ pic, canisterId }, image, blocks, proof, expected = roadClosures) {
  assert.ok(proof && blocks.length > 0, 'expected a certificate and a nonempty history');
  // Only for the CLI's fresh single-subnet PocketIC. Keep time verification enabled.
  const subnet = await pic.getCanisterSubnetId(canisterId);
  const rootKey = new Uint8Array(await pic.getPubKey(subnet));
  const now = await pic.getTime();
  const certificate = await Certificate.create({
    certificate: proof.certificate, rootKey, principal: { canisterId },
    agent: {
      getTimeDiffMsecs: () => now - Date.now(),
      hasSyncedTime: () => true,
      syncTime: async () => assert.fail('already synchronized with PocketIC'),
    },
  });
  const path = ['canister', canisterId.toUint8Array(), 'certified_data'];
  const certified = lookupResultToBuffer(certificate.lookup_path(path));
  assert.ok(certified, 'missing certified_data');
  const witness = Cbor.decode(proof.hash_tree);
  assert.deepEqual(await reconstruct(witness), certified, 'witness root mismatch');

  const prefix = ['rechain', 'chains', Uint8Array.of(expected.chain)];
  const leaf = name => lookupResultToBuffer(lookup_path([...prefix, name], witness));
  const index = BigInt(blocks.length - 1);
  const hash = hashHistory(image, blocks, canisterId, expected);
  assert.deepEqual(leaf('state'), Uint8Array.of(2));
  assert.deepEqual(leaf('last_block_index'), uleb128(index), 'certified index mismatch');
  assert.deepEqual(leaf('last_block_hash'), hash, 'certified hash mismatch');

  // The separate Wire summary is untrusted until it matches the same values.
  assert.equal(proof.tips.length, 1);
  const [{ chain, tip }] = proof.tips;
  assert.equal(chain, expected.chain);
  assert.equal(tip.tag, 'Tip');
  assert.equal(tip.value.index, index);
  assert.deepEqual(tip.value.hash, hash, 'reported hash mismatch');
  return hash;
}
