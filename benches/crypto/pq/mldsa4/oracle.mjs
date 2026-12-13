// Compute each expected verdict on the actual input bytes before any sorting.
import assert from 'node:assert/strict';
import {createPublicKey, verify} from 'node:crypto';
import {readFileSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest, schemes, validateCorpus, width} from '../corpus.mjs';

const root = process.argv[2], scheme = schemes.get('ml-dsa-44'), stride = width(scheme);
const load = name => readFileSync(join(root, name));
const one = load('one'), fresh = load('distinct0'), interleaved = Buffer.from(fresh);
for (let i = 0; i < 500; i += 3) {
  one.copy(interleaved, i * stride, i * stride, (i + 1) * stride);
}
writeFileSync(join(root, 'ragged'), interleaved, {flag: 'wx'});

const signers = new Set(), manifest = {};
for (const name of ['one', 'mixed', 'ragged', ...Array.from({length: 5}, (_, i) => 'distinct' + i)]) {
  const valid = load(name);
  const population = name === 'one' ? 'one-key' : name.startsWith('distinct') ? 'distinct' : 'mixed';
  const {keys} = validateCorpus(scheme, valid, population);
  assert.equal(keys, ({one: 1, mixed: 13, ragged: 334})[name] ?? 500);
  const patterns = ['valid', 'wrong', 'early', 'partial'];
  for (const pattern of patterns) {
    const bytes = Buffer.from(valid), expected = [];
    for (let i = 0; i < 500; ++i) {
      const row = bytes.subarray(i * stride, (i + 1) * stride);
      const pk = row.subarray(0, scheme.pk);
      const message = row.subarray(scheme.pk, scheme.pk + 36);
      const sig = row.subarray(scheme.pk + 36);
      if (population === 'distinct') signers.add(digest(pk));
      if (pattern === 'wrong') sig[0] ^= 1;
      if (pattern === 'early') sig[sig.length - 1] = 81;
      if (pattern === 'partial') {
        switch (i % 9) {
          case 0: sig[0] ^= 1; break;
          case 2: message[0] ^= 1; break;
          case 5: sig[sig.length - 1] = 81; break;
          case 7: sig.writeUInt16LE(78, 32); sig[34] &= 0xfc; break;
          case 8: sig.writeUInt16LE(65536 - 78, 32); sig[34] |= 3; break;
        }
      }
      const key = createPublicKey({type: 'spki', format: 'der',
        key: Buffer.concat([Buffer.from(scheme.spki, 'hex'), pk])});
      const ok = verify(null, message, key, sig);
      assert.equal(ok, pattern === 'valid' || (pattern === 'partial' && [1, 3, 4, 6].includes(i % 9)));
      expected.push(Number(ok));
    }
    const file = pattern === 'valid' ? name : name + '.' + pattern;
    if (pattern !== 'valid') writeFileSync(join(root, file), bytes, {flag: 'wx'});
    manifest[file] = {sha256: digest(bytes), expected};
    console.log(file, manifest[file].sha256);
  }
}
assert.equal(signers.size, 2500);
writeFileSync(join(root, 'oracle.json'), JSON.stringify(manifest), {flag: 'wx'});
