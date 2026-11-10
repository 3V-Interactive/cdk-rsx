import assert from 'node:assert/strict';
import test from 'node:test';
import {makeCorpus, validateCorpus, signatureRequest, pipelineRows, dhRequest, independentVerify, bytes} from './interop-vectors.mjs';

test('fresh random independent corpus round-trips all ordinary reference signatures', () => {
  const corpus = makeCorpus(12); validateCorpus(corpus, 12);
  assert.deepEqual(corpus.rows.map(r => r.message.length / 2), [0, 1, 31, 32, 63, 64, 65, 127, 128, 129, 512, 2048]);
  assert.notEqual(corpus.rows[0].seed, makeCorpus(1).rows[0].seed);
  for (const algorithm of ['schnorr', 'ecdsa', 'ed25519']) {
    for (const mutation of ['message', 'signature', 'key']) {
      const request = signatureRequest(corpus.rows, algorithm, 3, mutation);
      for (let i = 0; i < request.length; i++) assert.equal(independentVerify(algorithm,
        request[i].reference_key, request[i].message, request[i].reference_signature), i !== 1);
    }
  }
  const rows = pipelineRows(corpus.fixed32, 'schnorr', 3, 'wrong-hint');
  assert.equal(rows[1].public_y.some.every(v => v === 0), true);
  const dh = dhRequest(corpus.dh, 3, true, true); assert.deepEqual(dh[0].seed, bytes(corpus.dh[0].b));
  assert.equal(dh[1].peer.every(v => v === 0), true);
});
