import assert from 'node:assert/strict';
import test from 'node:test';
import {formatV2, hashBlock} from '../support/rechain-client.mjs';

test('Rechain advertises the BLAKE3 parent/payload contract', () => {
  assert.equal(formatV2.block_hash, 'blake3-parent-payload-v2');
});

test('BLAKE3 hashes exact framed block bytes', () => {
  const vectors = [
    [null, [], '14c225197bfe7953d77da389ecfda90fd1c2d168cb447def90420bce49ca7c65'],
    [null, [1, 2, 3], 'f51ffa3e1b358ea4347eeb3fb3592b09eafdbd94ec83de4367d611f2c90c59b3'],
    [{some: new Uint8Array(32)}, [1, 2, 3], '6a78ec2fdcea05c02273da7f46b33882c0651a28b8bde4eaabe4063b26f6ddac'],
  ];
  for (const [phash, payload, expected] of vectors) {
    const block = {phash, payload: Uint8Array.from(payload)};
    const before = structuredClone(block);
    assert.equal(Buffer.from(hashBlock(block)).toString('hex'), expected);
    assert.deepEqual(block, before, 'verification preserves the stored request bytes');
  }
});

test('block parent hashes have the exact digest length', () => {
  assert.throws(() => hashBlock({phash: {some: new Uint8Array(31)}, payload: []}));
});
