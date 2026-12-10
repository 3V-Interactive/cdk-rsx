import assert from 'node:assert/strict';
import {Cbor, Certificate, lookup_path, lookupResultToBuffer, reconstruct} from '@icp-sdk/core/agent';
import {blake3} from '@noble/hashes/blake3';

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

export function blockHeaderSchema(descriptor) {
  const {methods, types} = descriptor;
  assert.equal(descriptor.format, 'cdk-rsx-wire-v1');
  const method = methods.find(item => item.name === 'get_blocks');
  assert.ok(method, 'Generated get_blocks contract required');
  const result = shape(method.response.items[0], types);
  assert.equal(result.k, 'result');
  const blocks = shape(field(result.ok, 'blocks', types), types);
  assert.equal(blocks.k, 'list');
  const block = shape(field(blocks.item, 'block', types), types);
  assert.equal(block.k, 'record');
  assert.deepEqual(block.fields.map(item => item.name).sort(), ['disclosure', 'header', 'payload_commitment']);
  return field(block, 'header', types);
}

// The generated artifact owns the canonical header schema and encoder.
export function wireHeaderEncoder(schema, types, createPayloadCodec) {
  const envelope = {k: 'extension-tuple', items: [schema], extensions: []};
  let codec;
  try {
    codec = createPayloadCodec({schema: envelope, bytes: 16_384}, types);
  } catch (error) {
    if (error?.code !== 'value') throw error;
    codec = createPayloadCodec({schema: envelope,
      limits: {bytes: 16_384, allocation: 262_144, nodes: 1_024, depth: 32}}, types);
  }
  return value => {
    const {context} = value, {contract} = context;
    const framed = codec.encode([{...value, read_policy: Uint8Array.from(value.read_policy), context: {
      ...context, source: context.source?.toUint8Array ? context.source.toUint8Array() : Uint8Array.from(context.source),
      genesis: Array.from(context.genesis), phash: context.phash === null ? null : {some: Array.from(context.phash.some)},
      contract: {...contract, schema_id: Array.from(contract.schema_id), record_hook_id: Array.from(contract.record_hook_id),
        read_hook_id: Array.from(contract.read_hook_id)},
    }}]);
    assert.equal(framed.at(-1), 0, 'V3 header has an empty message extension block');
    return framed.subarray(0, -1);
  };
}

const bodyDomain = new TextEncoder().encode('rechain/body-commitment/v3\0');
const headerDomain = new TextEncoder().encode('rechain/header-chain/v3\0');

export function bodyCommitment(payload, opening) {
  const bytes = Uint8Array.from(payload), blind = Uint8Array.from(opening);
  assert.equal(blind.length, 32);
  const length = new Uint8Array(8);
  new DataView(length.buffer).setBigUint64(0, BigInt(bytes.length), true);
  return new Uint8Array(blake3.create().update(bodyDomain).update(blind).update(length).update(bytes).digest());
}

// Reconstruct the V3 digest independently of Rust. A redacted disclosure
// provides no opening, so only the header and published commitment are hashed.
export function hashV3Block(block, encodeHeader) {
  assert.deepEqual(Object.keys(block).sort(), ['disclosure', 'header', 'payload_commitment']);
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
    } else {
      assert.equal(context.contract.commitment.tag, 'Blinded');
      assert.ok(context.blinding_epoch > 0n);
    }
  } else if (block.disclosure.tag === 'Restricted') {
    assert.equal(block.disclosure.value, null);
  } else {
    assert.deepEqual(Object.keys(block.disclosure.value), ['payload']);
  }
  return new Uint8Array(blake3.create().update(headerDomain).update(encodeHeader(block.header))
    .update(Uint8Array.from(block.payload_commitment)).digest());
}

export async function verifyTipCertificate(pic, canisterId, proof) {
  const subnet = (await pic.getNnsSubnet())?.id ?? await pic.getCanisterSubnetId(canisterId);
  assert.ok(subnet);
  const rootKey = new Uint8Array(await pic.getPubKey(subnet));
  const replicaMillis = await pic.getTime();
  const certificate = await Certificate.create({certificate: Uint8Array.from(proof.certificate), rootKey,
    principal: {canisterId}, agent: {
      // Use the deterministic replica clock with the agent's normal freshness checks.
      getTimeDiffMsecs: () => replicaMillis - Date.now(),
      hasSyncedTime: () => true,
      async syncTime() { throw new Error('PocketIC replica time already supplied'); },
    }});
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
      do {
        const byte = Number(value & 127n);
        value >>= 7n;
        bytes.push(byte | (value ? 128 : 0));
      } while (value);
      assert.deepEqual(index, Uint8Array.from(bytes));
    } else {
      assert.deepEqual(state, Uint8Array.of(tip.tag === 'Empty' ? 0 : 1));
      assert.equal(hash, undefined);
      assert.equal(index, undefined);
    }
  }
}
