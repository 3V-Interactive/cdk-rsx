import assert from 'node:assert/strict';
import {blake3} from '@noble/hashes/blake3';
import {execFileSync} from 'node:child_process';
import {isAbsolute} from 'node:path';
import {Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct} from '@icp-sdk/core/agent';

export const formatV2 = {
  version: 2n, payload_encoding: 'ic-wire', payload_profile: 'native-0.4', block_hash: 'blake3-parent-payload-v2',
};

export function queryOk(result) {
  if (!Object.hasOwn(result, 'ok')) {
    assert.fail(`Rechain query failed: ${JSON.stringify(result)}`);
  }
  return result.ok;
}

// This independent BLAKE3 oracle uses the stored canonical payload directly.
// IC certificate-tree reconstruction below retains its mandated SHA-256.
export function hashBlock(block) {
  assert.ok(block.phash === null || Object.hasOwn(block.phash, 'some'));
  const digest = blake3.create().update(Uint8Array.of(0x72, 0x63))
    .update(Uint8Array.of(block.phash === null ? 0 : 1));
  if (block.phash !== null) {
    assert.equal(block.phash.some.length, 32);
    digest.update(Uint8Array.from(block.phash.some));
  }
  return new Uint8Array(digest.update(Uint8Array.from(block.payload)).digest());
}

function assertBlocks(result) {
  let previous;
  for (const item of result.blocks) {
    assert.deepEqual(Object.keys(item.block).sort(), ['payload', 'phash']);
    assert.equal(item.block.phash === null, item.id === 0n);
    if (item.id !== 0n) assert.equal(item.block.phash.some.length, 32);
    if (item.id === 0n) assert.equal(item.block.phash, null);
    if (previous && item.id === previous.id + 1n) {
      assert.deepEqual(item.block.phash, {some: hashBlock(previous.block)}, `Block ${item.id} parent hash changed`);
    }
    previous = item;
  }
  if (result.blocks.length) {
    const verifier = process.env.RRT_BLOCK_VERIFIER;
    assert.ok(verifier && isAbsolute(verifier),
      'RRT_BLOCK_VERIFIER must name the built rrt-fourcans-wire-verify executable');
    // The typed Rust decoder uses the shared action contract and IC Wire's
    // canonical check. Hashes and certificate verification stay independent here.
    const checked = JSON.parse(execFileSync(verifier, [], {
      input: JSON.stringify(result.blocks.map(item => Array.from(item.block.payload))),
      encoding: 'utf8', timeout: 30_000,
    }));
    assert.equal(checked.checked, result.blocks.length, 'Every sampled block must be checked');
  }
}

export function relayMemos(blocks) {
  const verifier = process.env.RRT_BLOCK_VERIFIER;
  assert.ok(verifier && isAbsolute(verifier), 'Typed Wire block verifier is required');
  return JSON.parse(execFileSync(verifier, ['--relay-memos'], {
    input: JSON.stringify(blocks.map(block => Array.from(block.payload))),
    encoding: 'utf8', timeout: 30_000,
  }));
}

export async function getBlocks(actor, args = [{start: 0n, length: 100n}], chain = null) {
  const result = queryOk(await actor.get_blocks(args, chain));
  assert.equal(result.chain, chain?.some ?? 0);
  assertBlocks(result);
  return result;
}

export async function getChainInfo(actor, args = {from: null}, chain = null) {
  const result = queryOk(await actor.get_chain_info(args, chain));
  assert.equal(result.chain.id, chain?.some ?? 0);
  assert.deepEqual(result.format, formatV2);
  return result;
}

export async function getTipCertificate(actor, chain = {some: 0}) {
  return queryOk(await actor.get_tip_certificate(chain));
}

export function assertTipMatches(certificate, result) {
  assert.ok(certificate && certificate.certificate.length && certificate.hash_tree.length);
  const saved = certificate.tips.find(tip => tip.chain === result.chain);
  assert.ok(saved, `Certificate omitted chain ${result.chain}`);
  if (result.log_length === 0n) assert.deepEqual(saved.tip, {tag: 'Empty', value: null});
  else {
    const last = result.blocks.find(item => item.id === result.log_length - 1n);
    assert.ok(last, 'The final block is required to verify its certified tip');
    assert.deepEqual(saved.tip, {tag: 'Tip', value: {index: last.id, hash: hashBlock(last.block)}});
  }
}

export async function verifyTipCertificate(pic, canisterId, proof) {
  const subnet = (await pic.getNnsSubnet())?.id ?? await pic.getCanisterSubnetId(canisterId);
  assert.ok(subnet);
  const rootKey = new Uint8Array(await pic.getPubKey(subnet));
  const certificate = await Certificate.create({certificate: Uint8Array.from(proof.certificate), rootKey,
    principal: {canisterId}, disableTimeVerification: true});
  const witness = Cbor.decode(Uint8Array.from(proof.hash_tree));
  const certifiedRoot = lookupResultToBuffer(certificate.lookup_path(['canister', canisterId.toUint8Array(), 'certified_data']));
  assert.ok(certifiedRoot);
  assert.deepEqual(await reconstruct(witness), certifiedRoot);
  const seen = new Set();
  const path = (chain, field) => ['rechain', 'chains', Uint8Array.of(chain), field];
  for (const {chain, tip} of proof.tips) {
    assert.ok(!seen.has(chain), `Certificate repeated chain ${chain}`);
    seen.add(chain);
    const state = lookupResultToBuffer(lookup_path(path(chain, 'state'), witness));
    const hash = lookupResultToBuffer(lookup_path(path(chain, 'last_block_hash'), witness));
    const index = lookupResultToBuffer(lookup_path(path(chain, 'last_block_index'), witness));
    if (tip.tag === 'Tip') {
      assert.deepEqual(state, Uint8Array.of(2));
      assert.deepEqual(hash, Uint8Array.from(tip.value.hash));
      let value = tip.value.index;
      const bytes = [];
      do {const byte = Number(value & 127n); value >>= 7n; bytes.push(byte | (value ? 128 : 0))} while (value);
      assert.deepEqual(index, Uint8Array.from(bytes));
    } else {
      assert.deepEqual(state, Uint8Array.of(tip.tag === 'Empty' ? 0 : 1));
      assert.equal(hash, undefined);
      assert.equal(index, undefined);
    }
  }
}
