import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {isAbsolute} from 'node:path';
import {blockHeaderSchema, hashV3Block, wireHeaderEncoder} from '../../../tests/pocketic/rechain-verification.mjs';
import {createPayloadCodec} from '../../../tests/pocketic/wire-runtime.mjs';

export const formatV3 = {
  version: 3n, payload_encoding: 'ic-wire', payload_profile: 'sparse-1', block_hash: 'blake3-header-body-v3',
};

export function queryOk(result) {
  if (!Object.hasOwn(result, 'ok')) {
    assert.fail(`Rechain query failed: ${JSON.stringify(result)}`);
  }
  return result.ok;
}
const actorProfiles = new WeakMap(), blockProfiles = new WeakMap();
const formatTripwire={version:3n,payload_encoding:'tripwire',payload_profile:'fixed-header-v1',block_hash:'blake3-tripwire-header-body-v3'};
// Select the current implementation from the pinned artifact, never from a
// returned block's shape or advertised runtime version.
function profileFor(manifest) {
  assert.equal(manifest.app, 'rrt');
  assert.equal(manifest.format, 'rrt-typed-root-artifacts-v1');
  assert.equal(manifest.implementation, 'cdk-rsx');
  assert.equal(manifest.package, 'rrt-fourcans-canister', 'Unknown Rechain artifact package');
  assert.ok([[], ['tripwire'], ['tripwire', 'tripwire-workload']].some(features => JSON.stringify(features) === JSON.stringify(manifest.features)), 'Unknown RRT codec image');
  return {format: manifest.features.includes('tripwire-workload') ? formatTripwire : formatV3};
}
export function rechainFormat(manifest) { return profileFor(manifest).format; }
export function bindRechainInterface(actor, iface, manifest, tripwireHeader=null) {
  const profile = profileFor(manifest);
  const header = blockHeaderSchema(iface);
  let encodeHeader;
  if (profile.format === formatTripwire) {
    assert.equal(typeof tripwireHeader, 'function', 'Artifact requires its Tripwire header contract');
    encodeHeader = tripwireHeader;
  } else {
    assert.equal(tripwireHeader, null);
    encodeHeader = wireHeaderEncoder(header, iface.types, createPayloadCodec);
  }
  const binding = {format: profile.format, encodeHeader,
    hash: block => hashV3Block(block, encodeHeader),
    payload: originalPayloadV3, parent: block => block.header.context.phash,
    check: (item, result) => { assert.equal(item.block.header.context.index, item.id); assert.equal(item.block.header.context.chain, result.chain); }};

  actorProfiles.set(actor, binding);
  return binding;
}
function originalPayloadV3(block) {
  assert.equal(block.disclosure.tag, 'Original', 'Typed action checks require original disclosed bytes');
  return Uint8Array.from(block.disclosure.value.payload);
}

export function hashBlock(block, binding = blockProfiles.get(block)) {
  assert.ok(binding, 'Bind the actor generated Rechain profile before verification');
  return binding.hash(block);
}
function originalPayload(block) {
  const binding = blockProfiles.get(block);
  assert.ok(binding, 'Bind the block Rechain profile before reading its action');
  return binding.payload(block);
}

function assertBlocks(result, binding) {
  let previous;
  for (const item of result.blocks) {
    blockProfiles.set(item.block, binding);
    binding.check(item, result);
    hashBlock(item.block);
    if (previous && item.id === previous.id + 1n) {
      assert.deepEqual(binding.parent(item.block), {some: hashBlock(previous.block)}, `Block ${item.id} parent hash changed`);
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
      input: JSON.stringify(result.blocks.map(item => Array.from(originalPayload(item.block)))),
      encoding: 'utf8', timeout: 30_000,
    }));
    assert.equal(checked.checked, result.blocks.length, 'Every sampled block must be checked');
  }
}

export function relayMemos(blocks) {
  const verifier = process.env.RRT_BLOCK_VERIFIER;
  assert.ok(verifier && isAbsolute(verifier), 'Typed Wire block verifier is required');
  return JSON.parse(execFileSync(verifier, ['--relay-memos'], {
    input: JSON.stringify(blocks.map(block => Array.from(originalPayload(block)))),
    encoding: 'utf8', timeout: 30_000,
  }));
}

export async function getBlocks(actor, args = [{start: 0n, length: 100n}], chain = null) {
  const result = queryOk(await actor.get_blocks(args, chain));
  assert.equal(result.chain, chain?.some ?? 0);
  const binding = actorProfiles.get(actor);
  assert.ok(binding, 'Harness must bind this actor to its generated Rechain artifact profile');
  assertBlocks(result, binding);
  return result;
}

export async function getChainInfo(actor, args = {from: null}, chain = null) {
  const result = queryOk(await actor.get_chain_info(args, chain));
  assert.equal(result.chain.id, chain?.some ?? 0);
  const binding = actorProfiles.get(actor);
  assert.ok(binding, 'Harness must bind this actor to its Rechain artifact profile');
  assert.deepEqual(result.format, binding.format);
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
