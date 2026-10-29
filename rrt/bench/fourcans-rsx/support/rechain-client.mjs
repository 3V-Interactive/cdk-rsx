import assert from 'node:assert/strict';
import {blake3} from '@noble/hashes/blake3';
import {execFileSync} from 'node:child_process';
import {isAbsolute} from 'node:path';
import {createMethodCodec} from '../../../../tests/pocketic/wire-runtime.mjs';
import {Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct} from '@icp-sdk/core/agent';

export const formatV2 = Object.freeze({
  version: 2n, payload_encoding: 'ic-wire', payload_profile: 'native-0.4', block_hash: 'blake3-parent-payload-v2',
});

export const formatV3 = {
  version: 3n, payload_encoding: 'ic-wire', payload_profile: 'native-0.4', block_hash: 'blake3-header-body-v3',
};

export function queryOk(result) {
  if (!Object.hasOwn(result, 'ok')) {
    assert.fail(`Rechain query failed: ${JSON.stringify(result)}`);
  }
  return result.ok;
}

// The generated artifact describes the canonical header schema. This helper
// adapts host byte-array values only; the SDK owns every byte of serialization.
const actorProfiles = new WeakMap(), blockProfiles = new WeakMap();
const formatTripwire={version:3n,payload_encoding:'tripwire',payload_profile:'fixed-header-v1',block_hash:'blake3-tripwire-header-body-v3'};
const bodyDomain = new TextEncoder().encode('rechain/body-commitment/v3\0');
const headerDomain = new TextEncoder().encode('rechain/header-chain/v3\0');
function shape(schema, types) {
  let left = Object.keys(types).length + 1;
  while (schema?.k === 'ref') {
    assert.ok(--left > 0 && Object.hasOwn(types, schema.name), 'Invalid generated Wire reference');
    schema = types[schema.name];
  }
  return schema;
}
function field(schema, name, types) {
  const value = shape(schema, types);
  assert.equal(value.k, 'record');
  const found = value.fields.find(item => item.name === name);
  assert.ok(found, `Generated Wire record omits ${name}`);
  return found.value;
}
// Select the current implementation from the pinned artifact, never from a
// returned block's shape or advertised runtime version.
function profileFor(manifest) {
  assert.equal(manifest.app, 'fourcans');
  if (manifest.format === 'hrrt-heap-artifacts-v1') {
    assert.equal(manifest.implementation, 'hrrt-ordinary-heap');
    const build = manifest.commands.find(args => args[1] === 'build' && args.includes('--lib'));
    assert.ok(build && build[build.indexOf('-p') + 1] === 'hrrt-fourcans-canister', 'Expected the HRRT Fourcans package');
    assert.ok(!build.includes('--features'), 'HRRT profile requires its Wire image');
    return {format: formatV2, payloadKind: 'list'};
  }
  assert.equal(manifest.format, 'rrt-typed-root-artifacts-v1');
  assert.equal(manifest.implementation, 'cdk-rsx');
  if (manifest.package === 'rrts-fourcans-canister') {
    assert.deepEqual(manifest.features, [], 'RRts profile requires its Wire image');
    return {format: formatV2, payloadKind: 'bytes'};
  }
  assert.equal(manifest.package, 'rrt-fourcans-canister', 'Unknown Rechain artifact package');
  assert.ok([[], ['tripwire'], ['tripwire', 'tripwire-workload']].some(features => JSON.stringify(features) === JSON.stringify(manifest.features)), 'Unknown RRT codec image');
  return {format: manifest.features.includes('tripwire-workload') ? formatTripwire : formatV3};
}
export function rechainFormat(manifest) { return profileFor(manifest).format; }
function exactFields(value, names) { assert.deepEqual(Object.keys(value).sort(), [...names].sort()); }
function hashV2Block(block) {
  exactFields(block, ['payload', 'phash']);
  if (block.phash !== null) { exactFields(block.phash, ['some']); assert.equal(block.phash.some.length, 32); }
  const hash = blake3.create().update(Uint8Array.of(114, 99, Number(block.phash !== null)));
  if (block.phash !== null) hash.update(Uint8Array.from(block.phash.some));
  return new Uint8Array(hash.update(Uint8Array.from(block.payload)).digest());
}
export function bindRechainInterface(actor, iface, manifest, tripwireHeader=null) {
  const profile = profileFor(manifest);
  assert.equal(iface.format, 'cdk-rsx-wire-v1');
  const method = iface.methods.find(item => item.name === 'get_blocks');
  assert.ok(method, 'Generated get_blocks contract required');
  const result = shape(method.response, iface.types);
  assert.equal(result.k, 'result');
  const blocks = shape(field(result.ok, 'blocks', iface.types), iface.types);
  assert.equal(blocks.k, 'list');
  const readBlock = field(blocks.item, 'block', iface.types);
  const blockSchema = shape(readBlock, iface.types);
  assert.equal(blockSchema.k, 'record');
  let binding;
  if (profile.format === formatV2) {
    assert.equal(tripwireHeader, null);
    assert.deepEqual(blockSchema.fields.map(item => item.name).sort(), ['payload', 'phash']);
    const payload = shape(field(readBlock, 'payload', iface.types), iface.types);
    assert.equal(payload.k, profile.payloadKind);
    if (payload.k === 'list') assert.deepEqual(shape(payload.item, iface.types), {k:'u',bits:8});
    const parent = shape(field(readBlock, 'phash', iface.types), iface.types);
    assert.equal(parent.k, 'option');
    const hash = shape(parent.item, iface.types);
    assert.equal(hash.k, 'array'); assert.equal(hash.max, 32);
    assert.deepEqual(shape(hash.item, iface.types), {k:'u',bits:8});
    binding = {format: profile.format, hash: hashV2Block,
      payload: block => Uint8Array.from(block.payload),
      parent: block => block.phash,
      check: (item) => { assert.equal(item.block.phash === null, item.id === 0n); }};
  } else {
    assert.deepEqual(blockSchema.fields.map(item => item.name).sort(), ['disclosure', 'header', 'payload_commitment']);
    let encodeHeader;
    if (profile.format === formatTripwire) {
      assert.equal(typeof tripwireHeader, 'function', 'Artifact requires its Tripwire header contract');
      encodeHeader = tripwireHeader;
    } else {
      assert.equal(tripwireHeader, null);
      const header = field(readBlock, 'header', iface.types);
  const codec = createMethodCodec({request: header, response: {k:'unit'},
    requestBytes: 16_384, requestNodes: 16_384, requestDepth: 32,
    responseBytes: 1, responseNodes: 1, responseDepth: 1}, iface.types);
  encodeHeader = value => {
    const context = value.context, contract = context.contract;
    return codec.encodeRequest({...value, read_policy: Uint8Array.from(value.read_policy), context: {...context,
      source: context.source?.toUint8Array ? context.source.toUint8Array() : Uint8Array.from(context.source),
      genesis: Array.from(context.genesis), phash: context.phash === null ? null : {some: Array.from(context.phash.some)},
      contract: {...contract, schema_id: Array.from(contract.schema_id), record_hook_id: Array.from(contract.record_hook_id),
        read_hook_id: Array.from(contract.read_hook_id)}}});
  };
    }
    binding = {format: profile.format, encodeHeader,
      hash: block => { exactFields(block, ['disclosure', 'header', 'payload_commitment']); return hashV3Block(block, encodeHeader); },
      payload: originalPayloadV3, parent: block => block.header.context.phash,
      check: (item, result) => { assert.equal(item.block.header.context.index, item.id); assert.equal(item.block.header.context.chain, result.chain); }};
  }
  actorProfiles.set(actor, binding);
  return binding;
}
export function bodyCommitment(payload, opening) {
  const bytes = Uint8Array.from(payload), blind = Uint8Array.from(opening);
  assert.equal(blind.length, 32);
  const length = new Uint8Array(8);
  new DataView(length.buffer).setBigUint64(0, BigInt(bytes.length), true);
  return new Uint8Array(blake3.create().update(bodyDomain).update(blind).update(length).update(bytes).digest());
}
function originalPayloadV3(block) {
  assert.equal(block.disclosure.tag, 'Original', 'Typed action checks require original disclosed bytes');
  return Uint8Array.from(block.disclosure.value.payload);
}
// BLAKE3 body/header reconstruction is independent of Rust. Certificate trees
// below retain IC-mandated SHA-256. Redacted bytes never replace committed bytes.
function hashV3Block(block, encodeHeader) {
  assert.equal(block.header.format, 3);
  assert.ok(typeof encodeHeader === 'function', 'Bind the actor generated Wire header codec before verification');
  const context = block.header.context;
  assert.equal(context.phash === null, context.index === 0n);
  if (context.phash !== null) assert.equal(context.phash.some.length, 32);
  assert.equal(block.payload_commitment.length, 32);
  assert.ok(['Original', 'Redacted', 'Restricted'].includes(block.disclosure.tag));
  if (block.disclosure.tag === 'Original') {
    const {payload, opening} = block.disclosure.value;
    assert.deepEqual(bodyCommitment(payload, opening), Uint8Array.from(block.payload_commitment), 'Original body/opening commitment mismatch');
    if (context.contract.commitment.tag === 'Public') {
      assert.equal(context.blinding_epoch, 0n);
      assert.deepEqual(Uint8Array.from(opening), new Uint8Array(32));
    } else {assert.equal(context.contract.commitment.tag, 'Blinded'); assert.ok(context.blinding_epoch > 0n);}
  } else if (block.disclosure.tag === 'Restricted') {
    assert.equal(block.disclosure.value, null);
  } else {assert.deepEqual(Object.keys(block.disclosure.value), ['payload']);}
  return new Uint8Array(blake3.create().update(headerDomain).update(encodeHeader(block.header))
    .update(Uint8Array.from(block.payload_commitment)).digest());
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
