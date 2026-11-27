import assert from 'node:assert/strict';
import test from 'node:test';
import {encodeWireArgs, decodeWireResponse} from '../../tests/pocketic/wire-client.mjs';
import {createMethodCodec} from '../../tests/pocketic/wire-runtime.mjs';
import {sha} from './artifacts.mjs';
import {makeRadixCorpus, prepareCorpus, parameters, recordIdentity, repeatedPublicYCase} from './radix-vectors.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {checkpointProof, checkpointUpdateArgs, checkpointQueryView, CHECKPOINT_TRANSPORTS} from './radix-checkpoints.mjs';
import {PACKED_RECORD_BYTES, PACKED_RECORD_ENCODING, packRadixRecords, unpackRadixRecords} from './radix-packed.mjs';
import {requireSameUpdatePacket} from './radix.mjs';

test('packed105 and100 preserve all fields, required hints and record order in every signer population', () => {
  assert.equal(PACKED_RECORD_BYTES, 192);
  assert.equal(PACKED_RECORD_ENCODING, 'publicX[32]||message[32]||signature[64]||publicY[32]||nonceY[32]');
  for (const id of ['distinct', 'ten-shared', 'ten-groups']) {
    const population = prepareCorpus(makeRadixCorpus(id), undefined, id);
    for (const [records, count] of [[population.incoming, 105], [population.accepted, 100]]) {
      const packed = packRadixRecords(records, count), decoded = unpackRadixRecords(packed, count);
      assert.equal(packed.length, 192 * count);
      assert.deepEqual(decoded.map(recordIdentity), records.map(recordIdentity));
      for (const [i, record] of records.entries()) {
        const expected = Buffer.concat([record.public_x, record.message, record.signature, record.public_y.some, record.nonce_y.some]);
        assert.deepEqual(Buffer.from(packed.slice(i * 192, (i + 1) * 192)), expected);
      }
    }
    const repeated = repeatedPublicYCase(population.accepted, population.incoming);
    if (repeated) {
      const packed = packRadixRecords(repeated.incoming, 105), decoded = unpackRadixRecords(packed, 105);
      assert.deepEqual(decoded[repeated.index].public_y.some, repeated.incoming[repeated.index].public_y.some);
      assert.notDeepEqual(decoded[repeated.index].public_y.some, decoded[repeated.firstIndex].public_y.some);
    }
    if (id === 'ten-shared') {
      const scattered = [], others = population.accepted.slice(10);
      for (let i = 0; i < 100; i++) scattered.push(i % 10 === 0 ? population.accepted[i / 10] : others.shift());
      const packed = packRadixRecords(scattered, 100);
      assert.deepEqual(unpackRadixRecords(packed, 100).map(recordIdentity), scattered.map(recordIdentity));
      const first = Buffer.from(scattered[0].public_x).toString('hex');
      assert.deepEqual(scattered.flatMap((r, i) => Buffer.from(r.public_x).toString('hex') === first ? [i] : []),
        [0, 10, 20, 30, 40, 50, 60, 70, 80, 90]);
    }
  }
});

test('packed admission rejects missing hints, non-fixed fields, bad byte ranges and wrong exact counts', () => {
  const row = {public_x: new Uint8Array(32), message: new Uint8Array(32), signature: new Uint8Array(64),
    public_y: {some: new Uint8Array(32)}, nonce_y: {some: new Uint8Array(32)}};
  const packed = packRadixRecords([row], 1);
  for (const field of ['public_x', 'message', 'signature', 'public_y', 'nonce_y']) {
    const bad = structuredClone(row);
    if (field.endsWith('_y')) bad[field].some = new Uint8Array(31); else bad[field] = new Uint8Array(31);
    assert.throws(() => packRadixRecords([bad], 1), /fixed length/);
  }
  for (const field of ['public_y', 'nonce_y']) {
    const bad = structuredClone(row); bad[field] = null;
    assert.throws(() => packRadixRecords([bad], 1), /required public hint/);
  }
  const badRange = structuredClone(row); badRange.message = Array(32).fill(256);
  assert.throws(() => packRadixRecords([badRange], 1), /byte range/);
  assert.throws(() => packRadixRecords([row], 100), /Exact packed record count/);
  assert.throws(() => unpackRadixRecords(packed, 100), /Exact packed record count/);
  assert.throws(() => unpackRadixRecords(packed.slice(0, -1), 1), /Truncated/);
  assert.throws(() => packRadixRecords([]), /record count/);
  assert.throws(() => unpackRadixRecords(new Uint8Array(192 * 106)), /record count/);
});

// Local descriptor/identity fixtures only. Actual runs require the canonical
// artifact interface, including both exact packed endpoints and their bounds.
const bytes = {k: 'bytes'}, u8 = {k: 'u', bits: 8}, u16 = {k: 'u', bits: 16};
const names = CHECKPOINT_TRANSPORTS.packed;
const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', constructor: null, types: {}, methods: [
  {id: '17', name: names.query, mode: 'query', request: {k: 'extension-tuple', projected: true, items: [bytes, u8, u16, u8, {k: 'bool'}, u8], extensions: []},
    response: {k: 'extension-tuple', projected: true, items: [{k: 'record', fields: [{name: 'accepted', value: bytes}, {name: 'proof', value: bytes}]}], extensions: []}},
  {id: '18', name: names.update, mode: 'update', request: {k: 'extension-tuple', projected: true, items: [bytes, bytes, u8, u16, u8], extensions: []}, response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []}},
].map(method => ({...method, requestBytes: 32768, requestAllocation: 262144, requestNodes: 512, requestDepth: 8,
  responseBytes: 32768, responseAllocation: 262144, responseNodes: 4096, responseDepth: 16}))};

test('bounded byte-buffer Wire carries exact105 query records and an identical fresh100 update packet', () => {
  const population = prepareCorpus(makeRadixCorpus('ten-shared'), undefined, 'ten-shared');
  const params = parameters(20, 128, 6), oracle = createProofOracle(population.accepted);
  const proof = checkpointProof(oracle.expectedProof(20), 20), incoming = packRadixRecords(population.incoming, 105);
  const queryPacket = encodeWireArgs(iface, names.query, [incoming, 20, 128, 6, false, 2]);
  const queryCodec = createMethodCodec(iface.methods[0], iface.types), decodedArgs = queryCodec.decodeRequest(queryPacket);
  assert.ok(queryPacket.length < 32768); assert.deepEqual(decodedArgs[0], incoming);
  const raw = decodeWireResponse(iface, names.query, queryCodec.encodeResponse({accepted: packRadixRecords(population.accepted, 100), proof}));
  const originalAccepted = Uint8Array.from(raw.accepted), view = checkpointQueryView(raw, 'packed');
  assert.ok(raw.accepted instanceof Uint8Array); assert.equal(raw.accepted.length, 19200);
  assert.deepEqual(view.accepted.map(recordIdentity), population.accepted.map(recordIdentity));
  view.accepted[0].message[0] ^= 1;
  assert.deepEqual(raw.accepted, originalAccepted, 'Validation view must leave the actual reply intact');
  assert.equal(checkpointQueryView(raw, 'records'), raw);
  assert.throws(() => checkpointQueryView(raw, 'unknown'));
  const fromQuery = encodeWireArgs(iface, names.update, checkpointUpdateArgs(raw.accepted, raw.proof, params));
  const fromHost = encodeWireArgs(iface, names.update, checkpointUpdateArgs(packRadixRecords(population.accepted, 100), proof, params));
  const receipt = {label: 'checkpoint-packed-reference', requestBytes: fromQuery.length, requestSha256: sha(fromQuery)};
  assert.equal(requireSameUpdatePacket(fromHost, fromQuery, receipt).byteIdentical, true);
  const changed = structuredClone(population.accepted); changed[99].message[0] ^= 1;
  const changedPacket = encodeWireArgs(iface, names.update, checkpointUpdateArgs(packRadixRecords(changed, 100), proof, params));
  assert.throws(() => requireSameUpdatePacket(changedPacket, fromQuery, receipt));
});
