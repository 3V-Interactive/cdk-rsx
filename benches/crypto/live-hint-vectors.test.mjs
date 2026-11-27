import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {inverse, ORDER, scalar, scalarBytes, vectors} from './live-hint-vectors.mjs';
import {encodeWireArgs} from '../../tests/pocketic/wire-client.mjs';

test('client inverse is canonical and algebraically checked for32 distinct independent equations', async () => {
  const text = await readFile(new URL('../../cdk-rsx/crates/crypto/secp256k1/tests/vectors/independent-ecdsa.csv', import.meta.url), 'utf8');
  const rows = vectors(text, 32);
  assert.equal(new Set(rows.map(row => Buffer.from(row.signature).toString('hex'))).size, 32);
  for (const row of rows) {
    const hint = inverse(row.s);
    assert.equal(row.s * hint % ORDER, 1n);
    assert.equal(scalar(scalarBytes(hint)), hint);
    let bad = (hint + 1n) % ORDER; if (bad === 0n) bad = 1n;
    assert.notEqual(row.s * bad % ORDER, 1n);
  }
  assert.throws(() => inverse(0n)); assert.throws(() => inverse(ORDER));
});

test('real verification argument shape charges exactly32 additional Wire bytes for the hint', () => {
  const byte = {k: 'u', bits: 8}, digest = {k: 'array', item: byte, max: 32};
  const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', types: {}, constructor: null,
    methods: [{name: 'live_verify_ecdsa', mode: 'update', request: {k: 'extension-tuple', projected: true, items: [
      {k: 'u', bits: 64}, digest, {k: 'list', item: byte}, {k: 'option', item: digest}], extensions: []}, response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []},
    requestBytes: 512, requestAllocation: 8192, requestNodes: 512, requestDepth: 12,
    responseBytes: 4096, responseAllocation: 65536, responseNodes: 4096, responseDepth: 12}]};
  for (const keyId of [1n, 127n, 128n]) {
    const args = [keyId, new Uint8Array(32), new Uint8Array(64)];
    const ordinary = encodeWireArgs(iface, 'live_verify_ecdsa', [...args, null]);
    const hinted = encodeWireArgs(iface, 'live_verify_ecdsa', [...args, {some: new Uint8Array(32)}]);
    assert.equal(hinted.length - ordinary.length, 32);
    if (keyId < 128n) {assert.equal(ordinary.length, 100); assert.equal(hinted.length, 132);}
    assert.deepEqual(ordinary.subarray(0, -2), hinted.subarray(0, -34));
  }
});
