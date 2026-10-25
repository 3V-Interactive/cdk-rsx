import assert from 'node:assert/strict';
import test from 'node:test';
import {encodeWireArgs} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {populations} from './live-bulk-vectors.mjs';
import {freshRecords, validateCorpus, validateFresh} from './fresh-wire-vectors.mjs';

function iface() {
  const byte = {k: 'u', bits: 8}, digest = {k: 'array', item: byte, max: 32};
  const row = {k: 'record', fields: [
    {name: 'public_key', value: {k: 'list', item: byte}}, {name: 'digest', value: digest},
    {name: 'signature', value: {k: 'list', item: byte}}, {name: 'hint', value: {k: 'option', item: digest}}]};
  return {format: 'cdk-rsx-wire-v1', encoding: 'postcard', types: {}, constructor: null,
    methods: [{name: 'fresh_verify_ecdsa', mode: 'update', request: {k: 'tuple', items: [
      {k: 'list', item: row}, byte, {k: 'bool'}]}, response: {k: 'unit'},
    requestBytes: 131072, requestAllocation: 4194304, requestNodes: 398016, requestDepth: 16,
    responseBytes: 65536, responseAllocation: 1048576, responseNodes: 65536, responseDepth: 16}]};
}
test('fresh100-person primary has100 supplied keys and hints; both encodings preserve actual bytes', () => {
  const corpus = populations(100), population = corpus.populations.find(row => row.id === 'many-keys-distinct');
  validateCorpus(corpus, 100, ['many-keys-distinct', 'one-key-distinct', 'same-tuple']);
  for (const [encoding, width] of [['compressed', 33], ['uncompressed', 65]]) {
    const supplied = freshRecords(population, 100, true, 'valid', encoding);
    assert.equal(new Set(supplied.map(row => Buffer.from(row.public_key).toString('hex'))).size, 100);
    assert.ok(supplied.every(row => row.public_key.length === width && row.signature.length === 64 && row.hint.some.length === 32));
    const normal = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [freshRecords(population, 100, false, 'valid', encoding), 0, false]);
    const hinted = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [supplied, 0, false]);
    assert.equal(hinted.length - normal.length, 3200);
    assert.equal(normal.length, encoding === 'compressed' ? 13203 : 16403);
    assert.equal(hinted.length, encoding === 'compressed' ? 16403 : 19603);
  }
});
test('reused corpus cannot relabel repeated people/signatures or tampered data as distinct', () => {
  const corpus = populations(3), one = corpus.populations.find(row => row.id === 'one-key-distinct');
  const tampered = structuredClone(corpus); tampered.populations[1].records[1] = {...tampered.populations[1].records[0]};
  assert.throws(() => validateCorpus(tampered, 3, ['one-key-distinct']));
  const relabeled = structuredClone(corpus); relabeled.populations = [{...one, id: 'many-keys-distinct'}];
  assert.throws(() => validateCorpus(relabeled, 3, ['many-keys-distinct']));
  const bad = structuredClone(corpus); bad.populations[1].records[1].hintHex = '01'.repeat(32);
  assert.throws(() => validateCorpus(bad, 3, ['one-key-distinct']));
});
test('fresh decoder admits500 complete wide keys/signatures/hints within128KiB', () => {
  const items = Array.from({length: 500}, () => ({public_key: new Uint8Array(65), digest: new Uint8Array(32),
    signature: new Uint8Array(64), hint: {some: new Uint8Array(32)}}));
  const bytes = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [items, 255, true]);
  assert.equal(bytes.length, 98004);
});
test('fresh outputs cannot claim a prepared prior-call table or skip records', () => {
  const report = {ok: true, error: '', control: false, backend: 1, logical_operations: 100,
    verified: Array(100).fill(true), item_errors: Array(100).fill(0), native_tables_built: 100, within_call_key_reuses: 0};
  validateFresh(report, 'many-keys-distinct', 100, 'valid', 1);
  assert.throws(() => validateFresh({...report, native_tables_built: 0}, 'many-keys-distinct', 100, 'valid', 1));
  assert.throws(() => validateFresh({...report, logical_operations: 1}, 'many-keys-distinct', 100, 'valid', 1));
});
