import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct} from '@icp-sdk/core/agent';
import {canonicalize} from '../../../candidx/ts/src/index.ts';

export const formatV2 = {
  version: 2n, payload_encoding: 'candid', payload_profile: 'cx', block_hash: 'sha256-parent-payload-v2',
};

export function queryOk(result) {
  if (!Object.hasOwn(result, 'Ok')) {
    assert.fail(`Rechain query failed: ${JSON.stringify(result)}`);
  }
  return result.Ok;
}

// The independent client hash uses the stored canonical payload directly.
export function hashBlock(block) {
  assert.ok(block.phash.length <= 1);
  const digest = createHash('sha256').update('rc', 'utf8')
    .update(Uint8Array.of(block.phash.length ? 1 : 0));
  if (block.phash.length) {
    assert.equal(block.phash[0].length, 32);
    digest.update(Uint8Array.from(block.phash[0]));
  }
  return new Uint8Array(digest.update(Uint8Array.from(block.payload)).digest());
}

function assertBlocks(result) {
  let previous;
  for (const item of result.blocks) {
    assert.deepEqual(Object.keys(item.block).sort(), ['payload', 'phash']);
    assert.equal(item.block.phash.length, item.id === 0n ? 0 : 1);
    if (item.id !== 0n) assert.equal(item.block.phash[0].length, 32);
    const payload = Uint8Array.from(item.block.payload);
    assert.deepEqual(canonicalize(payload), payload, `Block ${item.id} payload is not canonical CandidX`);
    if (item.id === 0n) assert.deepEqual(item.block.phash, []);
    if (previous && item.id === previous.id + 1n) {
      assert.deepEqual(item.block.phash, [hashBlock(previous.block)], `Block ${item.id} parent hash changed`);
    }
    previous = item;
  }
}

export async function getBlocks(actor, args = [{start: 0n, length: 100n}], chain = []) {
  const result = queryOk(await actor.get_blocks(args, chain));
  assert.equal(result.chain, chain[0] ?? 0);
  assertBlocks(result);
  return result;
}

export async function getChainInfo(actor, args = {from: []}, chain = []) {
  const result = queryOk(await actor.get_chain_info(args, chain));
  assert.equal(result.chain.id, chain[0] ?? 0);
  assert.deepEqual(result.format, formatV2);
  return result;
}

export async function getTipCertificate(actor, chain = [0]) {
  return queryOk(await actor.get_tip_certificate(chain));
}

export function assertTipMatches(certificate, result) {
  assert.ok(certificate && certificate.certificate.length && certificate.hash_tree.length);
  const saved = certificate.tips.find(tip => tip.chain === result.chain);
  assert.ok(saved, `Certificate omitted chain ${result.chain}`);
  if (result.log_length === 0n) assert.deepEqual(saved.tip, {Empty: null});
  else {
    const last = result.blocks.find(item => item.id === result.log_length - 1n);
    assert.ok(last, 'The final block is required to verify its certified tip');
    assert.deepEqual(saved.tip, {Tip: {index: last.id, hash: hashBlock(last.block)}});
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
    if ('Tip' in tip) {
      assert.deepEqual(state, Uint8Array.of(2));
      assert.deepEqual(hash, Uint8Array.from(tip.Tip.hash));
      let value = tip.Tip.index;
      const bytes = [];
      do {const byte = Number(value & 127n); value >>= 7n; bytes.push(byte | (value ? 128 : 0))} while (value);
      assert.deepEqual(index, Uint8Array.from(bytes));
    } else {
      assert.deepEqual(state, Uint8Array.of('Empty' in tip ? 0 : 1));
      assert.equal(hash, undefined);
      assert.equal(index, undefined);
    }
  }
}
