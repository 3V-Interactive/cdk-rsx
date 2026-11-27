import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {encodeWireArgs} from '../../tests/pocketic/wire-client.mjs';
import {makeCorpus, records} from './schnorr-wire-vectors.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {requireSameUpdatePacket} from './radix.mjs';

// The current request shape is reflected by the native canonical interface
// (scalar-horner wire.json SHA256 6524db233a5abed158cfc75dce413c0921a16e0607f07e02be676e7ed9a27b8a).
// Test identity 17 and unused unit response are local codec fixtures only.
const u8 = {k: 'u', bits: 8}, array32 = {k: 'array', item: u8, max: 32};
const item = {k: 'record', fields: [
  {name: 'public_x', value: array32}, {name: 'message', value: array32},
  {name: 'signature', value: {k: 'list', item: u8}},
  {name: 'public_y', value: {k: 'option', item: array32}},
  {name: 'nonce_y', value: {k: 'option', item: array32}},
]};
const method = 'fresh_schnorr_radix_verify';
const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', constructor: null, types: {}, methods: [{
  id: '17', name: method, mode: 'update', requestBytes: 32768, requestNodes: 84032, requestDepth: 16,
  request: {k: 'extension-tuple', projected: true, items: [{k: 'list', item}, {k: 'bytes'}, u8, {k: 'u', bits: 16}, u8], extensions: []},
  response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []}, responseBytes: 1, responseNodes: 8, responseDepth: 3,
}]};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

test('offchain host records and independent proof encode the exact complete query-backed update packet', () => {
  const accepted = records(makeCorpus(100).populations[0], 100, 'public-and-nonce-y');
  const oracle = createProofOracle(accepted), offchainProof = oracle.expectedProof(16);
  // Array-valued reply carriers and typed incoming buffers must normalize to
  // the same bytes, including all 100 keys/messages/signatures/hints.
  const queryAccepted = accepted.map(row => ({public_x: Array.from(row.public_x), message: Array.from(row.message),
    signature: Array.from(row.signature), public_y: {some: Array.from(row.public_y.some)},
    nonce_y: {some: Array.from(row.nonce_y.some)}}));
  const queryPacket = encodeWireArgs(iface, method, [queryAccepted, Uint8Array.from(offchainProof), 16, 128, 7]);
  const directPacket = encodeWireArgs(iface, method, [accepted, offchainProof, 16, 128, 7]);
  const receipt = {label: 'selected-best-reference', requestBytes: queryPacket.length, requestSha256: sha(queryPacket)};
  const match = requireSameUpdatePacket(directPacket, queryPacket, receipt);
  assert.equal(match.byteIdentical, true); assert.equal(match.requestSha256, receipt.requestSha256);
  assert.equal(match.requestBytes, queryPacket.length);
  const changed = structuredClone(accepted); changed[99].message[0] ^= 1;
  const changedPacket = encodeWireArgs(iface, method, [changed, offchainProof, 16, 128, 7]);
  assert.throws(() => requireSameUpdatePacket(changedPacket, queryPacket, receipt));
  const badProof = Uint8Array.from(offchainProof); badProof[0] ^= 1;
  assert.throws(() => requireSameUpdatePacket(encodeWireArgs(iface, method, [accepted, badProof, 16, 128, 7]), queryPacket, receipt));
  assert.throws(() => requireSameUpdatePacket(encodeWireArgs(iface, method, [accepted, offchainProof, 16, 128, 6]), queryPacket, receipt));
  assert.throws(() => requireSameUpdatePacket(directPacket, queryPacket, {...receipt, requestSha256: '0'.repeat(64)}));
});
