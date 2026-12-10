import assert from 'node:assert/strict';
import test from 'node:test';
import {populations, records, validateBulk} from './live-bulk-vectors.mjs';
import {encodeWireArgs} from '../../tests/pocketic/wire-client.mjs';

test('100-operation populations preserve exact repeated tuple versus100 distinct messages/keys', () => {
  const source = populations(100), [repeated, one, many] = source.populations;
  const tuples = population => new Set(population.records.map(row => JSON.stringify(row))).size;
  assert.equal(tuples(repeated), 1); assert.equal(tuples(one), 100); assert.equal(tuples(many), 100);
  assert.equal(one.keys.length, 1); assert.equal(new Set(many.keys).size, 100);
  assert.equal(new Set(one.records.map(row => row.signatureHex)).size, 100);
  for (const population of source.populations) {
    assert.equal(records(population, 100, false).length, 100);
    assert.ok(records(population, 100, false).every(row => row.hint === null));
    assert.ok(records(population, 100, true).every(row => row.hint.some.length === 32));
    const valid = {ok: true, error: '', control: false, logical_operations: 100,
      verified: Array(100).fill(true), item_errors: Array(100).fill(0)};
    validateBulk(valid, 100, 'valid');
    assert.throws(() => validateBulk({...valid, logical_operations: 1}, 100, 'valid'));
    assert.throws(() => validateBulk({...valid, verified: [...Array(99).fill(true), false]}, 100, 'valid'));
    assert.notDeepEqual(records(population, 100, true, 'wrong-hint')[0].hint, records(population, 100, true)[0].hint);
  }
});

test('100/500 actual bulk record arguments admit all hint bytes inside128KiB', () => {
  const byte = {k: 'u', bits: 8}, digest = {k: 'array', item: byte, max: 32};
  const item = {k: 'record', fields: [
    {name: 'key_index', value: {k: 'u', bits: 16}}, {name: 'digest', value: digest},
    {name: 'signature', value: {k: 'list', item: byte}}, {name: 'hint', value: {k: 'option', item: digest}}]};
  const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', types: {}, constructor: null,
    methods: [{name: 'live_verify_ecdsa_bulk', mode: 'update', request: {k: 'extension-tuple', projected: true, items: [
      {k: 'u', bits: 64}, {k: 'list', item}, {k: 'bool'}], extensions: []}, response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []},
    requestBytes: 131072, requestAllocation: 4194304, requestNodes: 268016, requestDepth: 16,
    responseBytes: 65536, responseAllocation: 1048576, responseNodes: 65536, responseDepth: 16}]};
  for (const count of [1, 100, 500]) {
    const values = hint => Array.from({length: count}, (_, index) => ({key_index: index, digest: new Uint8Array(32),
      signature: new Uint8Array(64), hint: hint ? {some: new Uint8Array(32)} : null}));
    const ordinary = encodeWireArgs(iface, 'live_verify_ecdsa_bulk', [1n, values(false), false]);
    const hinted = encodeWireArgs(iface, 'live_verify_ecdsa_bulk', [1n, values(true), false]);
    assert.equal(hinted.length - ordinary.length, count * 32);
    assert.ok(hinted.length <= 131072);
    if (count === 100) {assert.equal(ordinary.length, 9904); assert.equal(hinted.length, 13104);}
  }
});
