import assert from 'node:assert/strict';
import test from 'node:test';
import {encodeWireArgs} from '../../tests/pocketic/wire-client.mjs';
import {populations} from './live-bulk-vectors.mjs';
import {BACKENDS, freshRecords, validateCorpus, validateFresh} from './fresh-wire-vectors.mjs';

function iface() {
  const byte = {k: 'u', bits: 8}, digest = {k: 'array', item: byte, max: 32};
  const row = {k: 'record', fields: [
    {name: 'public_key', value: {k: 'list', item: byte}}, {name: 'digest', value: digest},
    {name: 'signature', value: {k: 'list', item: byte}}, {name: 'hint', value: {k: 'option', item: digest}}]};
  return {format: 'cdk-rsx-wire-v1', encoding: 'postcard', types: {}, constructor: null,
    methods: [{name: 'fresh_verify_ecdsa', mode: 'update', request: {k: 'extension-tuple', projected: true, items: [
      {k: 'list', item: row}, byte, {k: 'bool'}], extensions: []}, response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []},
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
    assert.equal(normal.length, encoding === 'compressed' ? 13204 : 16404);
    assert.equal(hinted.length, encoding === 'compressed' ? 16404 : 19604);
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
  assert.equal(bytes.length, 98005);
});
test('fresh outputs cannot claim a prepared prior-call table or skip records', () => {
  const report = {ok: true, error: '', control: false, backend: 1, logical_operations: 100,
    verified: Array(100).fill(true), item_errors: Array(100).fill(0), native_tables_built: 100, within_call_key_reuses: 0,
    batch_workspace_capacity: 0, batch_workspace_bytes: 0n, batch_completed_tiles: 0, batch_error_index: null, batch_error_code: 0, fallback_used: false};
  validateFresh(report, 'many-keys-distinct', 100, 'valid', 1);
  assert.throws(() => validateFresh({...report, native_tables_built: 0}, 'many-keys-distinct', 100, 'valid', 1));
  assert.throws(() => validateFresh({...report, logical_operations: 1}, 'many-keys-distinct', 100, 'valid', 1));
});

test('wide-G IDs preserve complete packets and require actual call-local scratch and full fallback metadata', () => {
  const names = ['packed-gwindow8', 'packed-gwindow10', 'packed-gwindow12'];
  assert.deepEqual(names.map(name => BACKENDS[name]), [12, 13, 14]);
  assert.equal(Object.hasOwn(BACKENDS, 'packed-gwindow14'), false);
  const corpus = populations(100), population = corpus.populations.find(row => row.id === 'many-keys-distinct');
  for (const encoding of ['compressed', 'uncompressed']) {
    const supplied = freshRecords(population, 100, true, 'valid', encoding);
    for (const backend of [12, 13, 14]) {
      const packet = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [supplied, backend, false]);
      assert.equal(packet.length, encoding === 'compressed' ? 16404 : 19604);
      const report = {ok: true, error: '', control: false, backend, logical_operations: 100,
        verified: Array(100).fill(true), item_errors: Array(100).fill(0), native_tables_built: 100, within_call_key_reuses: 0,
        batch_workspace_capacity: 100, batch_workspace_bytes: 173256n, batch_completed_tiles: 1,
        batch_error_index: null, batch_error_code: 0, fallback_used: false};
      validateFresh(report, 'many-keys-distinct', 100, 'valid', backend);
      assert.throws(() => validateFresh({...report, native_tables_built: 0}, 'many-keys-distinct', 100, 'valid', backend));
      assert.throws(() => validateFresh({...report, batch_completed_tiles: 0}, 'many-keys-distinct', 100, 'valid', backend));
      const wrong = {...report, verified: Array(100).fill(false), item_errors: Array(100).fill(1),
        batch_completed_tiles: 0, batch_error_index: {some: 0}, batch_error_code: 1, fallback_used: true};
      validateFresh(wrong, 'many-keys-distinct', 100, 'wrong-hint', backend);
      assert.throws(() => validateFresh({...wrong, fallback_used: false}, 'many-keys-distinct', 100, 'wrong-hint', backend));
      const small = {...report, logical_operations: 1, verified: [true], item_errors: [0], native_tables_built: 1};
      validateFresh(small, 'many-keys-distinct', 1, 'valid', backend);
      assert.throws(() => validateFresh({...small, batch_workspace_capacity: 1}, 'many-keys-distinct', 1, 'valid', backend));
      validateFresh({...report, logical_operations: 500, verified: Array(500).fill(true), item_errors: Array(500).fill(0),
        native_tables_built: 500, batch_completed_tiles: 5}, 'many-keys-distinct', 500, 'valid', backend);
    }
  }
});

test('Q16..19 reuse the existing packet/corpus schema and report complete fresh work', () => {
  assert.deepEqual(['packed-q3-g8', 'packed-q4-g8', 'packed-q5-g8', 'packed-q6-g8'].map(name => BACKENDS[name]), [16, 17, 18, 19]);
  const corpus = populations(100), population = corpus.populations.find(row => row.id === 'many-keys-distinct');
  for (const encoding of ['compressed', 'uncompressed']) {
    const supplied = freshRecords(population, 100, true, 'valid', encoding);
    const baseline = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [supplied, 11, false]);
    for (const [backend, bytes] of [[16, 48456n], [17, 90056n], [18, 173256n], [19, 339656n]]) {
      const packet = encodeWireArgs(iface(), 'fresh_verify_ecdsa', [supplied, backend, false]);
      assert.equal(packet.length, encoding === 'compressed' ? 16404 : 19604);
      assert.deepEqual(packet.slice(0, -3), baseline.slice(0, -3));
      assert.equal(packet.at(-3), backend); assert.equal(packet.at(-2), 0); assert.equal(packet.at(-1), 0);
      const report = {ok: true, error: '', control: false, backend, logical_operations: 100,
        verified: Array(100).fill(true), item_errors: Array(100).fill(0), native_tables_built: 100, within_call_key_reuses: 0,
        batch_workspace_capacity: 100, batch_workspace_bytes: bytes, batch_completed_tiles: 1,
        batch_error_index: null, batch_error_code: 0, fallback_used: false};
      validateFresh(report, 'many-keys-distinct', 100, 'valid', backend);
      assert.throws(() => validateFresh({...report, native_tables_built: 0}, 'many-keys-distinct', 100, 'valid', backend));
      assert.throws(() => validateFresh({...report, batch_completed_tiles: 0}, 'many-keys-distinct', 100, 'valid', backend));
      validateFresh({...report, logical_operations: 500, verified: Array(500).fill(true), item_errors: Array(500).fill(0),
        native_tables_built: 500, batch_completed_tiles: 5}, 'many-keys-distinct', 500, 'valid', backend);
    }
  }
});

test('Q wrong-hint fallback counts zero built tables and validates every one of100 verdicts', () => {
  for (const backend of [16, 17, 18, 19]) {
    const report = {ok: true, error: '', control: false, backend, logical_operations: 100,
      verified: Array(100).fill(false), item_errors: Array(100).fill(1), native_tables_built: 0, within_call_key_reuses: 0,
      batch_workspace_capacity: 100, batch_workspace_bytes: 48456n, batch_completed_tiles: 0,
      batch_error_index: {some: 0}, batch_error_code: 1, fallback_used: true};
    validateFresh(report, 'many-keys-distinct', 100, 'wrong-hint', backend);
    assert.throws(() => validateFresh({...report, native_tables_built: 100}, 'many-keys-distinct', 100, 'wrong-hint', backend));
    assert.throws(() => validateFresh({...report, verified: [false], item_errors: [1]}, 'many-keys-distinct', 100, 'wrong-hint', backend));
    const skipped = {...report, item_errors: [...report.item_errors]}; skipped.item_errors[99] = 0;
    assert.throws(() => validateFresh(skipped, 'many-keys-distinct', 100, 'wrong-hint', backend));
    const accepted = {...report, verified: [...report.verified]}; accepted.verified[99] = true;
    assert.throws(() => validateFresh(accepted, 'many-keys-distinct', 100, 'wrong-hint', backend));
    const control = {...report, control: true, item_errors: Array(100).fill(0), batch_workspace_capacity: 0,
      batch_workspace_bytes: 0n, batch_error_index: null, batch_error_code: 0, fallback_used: false};
    validateFresh(control, 'many-keys-distinct', 100, 'wrong-hint', backend, {control: true});
  }
});

test('SIMD20/21 preserve the actual packets and require every independent fresh verdict', () => {
  assert.deepEqual(['packed-simd4-fixed-g12','packed-simd4-dense-g12'].map(n => BACKENDS[n]), [20,21]);
  const corpus=populations(100), population=corpus.populations.find(r=>r.id==='many-keys-distinct');
  for(const encoding of ['compressed','uncompressed']) {
    const supplied=freshRecords(population,100,true,'valid',encoding);
    const controlPacket=encodeWireArgs(iface(),'fresh_verify_ecdsa',[supplied,14,false]);
    for(const backend of [20,21]) {
      const packet=encodeWireArgs(iface(),'fresh_verify_ecdsa',[supplied,backend,false]);
      assert.deepEqual(packet.slice(0,-3),controlPacket.slice(0,-3));
      assert.equal(packet.length,encoding==='compressed'?16404:19604);
      const report={ok:true,error:'',control:false,backend,logical_operations:100,
        verified:Array(100).fill(true),item_errors:Array(100).fill(0),native_tables_built:100,within_call_key_reuses:0,
        batch_workspace_capacity:100,batch_workspace_bytes:263056n,batch_completed_tiles:1,
        batch_error_index:null,batch_error_code:0,fallback_used:false};
      validateFresh(report,'many-keys-distinct',100,'valid',backend);
      assert.throws(()=>validateFresh({...report,verified:[true]},'many-keys-distinct',100,'valid',backend));
      assert.throws(()=>validateFresh({...report,native_tables_built:0},'many-keys-distinct',100,'valid',backend));
      assert.throws(()=>validateFresh({...report,batch_workspace_capacity:1},'many-keys-distinct',100,'valid',backend));
      const wrong={...report,verified:Array(100).fill(false),item_errors:Array(100).fill(1),native_tables_built:0,
        batch_completed_tiles:0,batch_error_index:{some:0},batch_error_code:1,fallback_used:true};
      validateFresh(wrong,'many-keys-distinct',100,'wrong-hint',backend);
      assert.throws(()=>validateFresh({...wrong,native_tables_built:100},'many-keys-distinct',100,'wrong-hint',backend));
      validateFresh({...report,logical_operations:500,verified:Array(500).fill(true),item_errors:Array(500).fill(0),
        native_tables_built:500,batch_completed_tiles:5},'many-keys-distinct',500,'valid',backend);
    }
  }
});
