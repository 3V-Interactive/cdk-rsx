// Public laboratory inputs only. Never persist signing keys.
import assert from 'node:assert/strict';
import {createHash, createPublicKey, generateKeyPairSync, sign, verify} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {cpus} from 'node:os';
import {pathToFileURL} from 'node:url';

export const schemes = new Map([
  ['ml-dsa-44', {id: 0, pk: 1312, sig: 2420, spki: '30820532300b06096086480165030403110382052100',
    backends: ['reference', 'streaming', 'prepared', 'paired']}],
  ['lean-sphincs', {id: 1, pk: 36, sig: 5646, backends: ['reference', 'fixed', 'paired']}],
  ['slh-dsa-shake-128s', {id: 2, pk: 32, sig: 7856, spki: '3030300b060960864801650304031a032100',
    backends: ['reference', 'fixed', 'paired']}],
  ['lean-xmss', {id: 3, pk: 36, sig: 1894, backends: ['scalar', 'paired', 'x2']}],
]);
export const messageBytes = 36;
export const width = scheme => scheme.pk + messageBytes + scheme.sig;
export const digest = bytes => createHash('sha256').update(bytes).digest('hex');

export function validateCorpus(scheme, bytes, population, disjointWindows = false) {
  assert.ok(['distinct', 'one-key', 'mixed', 'identical'].includes(population), 'unknown population');
  const stride = width(scheme), n = bytes.length / stride;
  if (disjointWindows) {
    // Check across the whole file even though an update receives at most 500 rows.
    if (scheme.id === 0) {
      assert.equal(population, 'distinct');
      assert.equal(n, 2500);
    } else {
      assert.ok([1, 3].includes(scheme.id));
      assert.equal(population, 'mixed');
      assert.equal(n, 1500);
    }
  } else {
    assert.ok(Number.isInteger(n) && n >= 1 && n <= 500, 'invalid corpus length');
  }
  const keys = new Map(), claims = new Set(), leaves = new Set();
  for (let i = 0; i < n; i++) {
    const row = bytes.subarray(i * stride, (i + 1) * stride);
    const pk = row.subarray(0, scheme.pk);
    const message = row.subarray(scheme.pk, scheme.pk + messageBytes);
    const signature = row.subarray(scheme.pk + messageBytes);
    const fingerprint = digest(pk);
    if (scheme.id === 3 && population !== 'identical') {
      const leaf = fingerprint + '/' + signature.readUInt32LE(0);
      assert.ok(!leaves.has(leaf), 'repeated XMSS leaf');
      leaves.add(leaf);
    }
    if (!keys.has(fingerprint)) {
      keys.set(fingerprint, scheme.spki && createPublicKey({type: 'spki', format: 'der',
        key: Buffer.concat([Buffer.from(scheme.spki, 'hex'), pk])}));
    }
    if (scheme.spki) assert.ok(verify(null, message, keys.get(fingerprint), signature), 'OpenSSL rejected record ' + i);
    claims.add(digest(row.subarray(0, scheme.pk + messageBytes)));
    if (population === 'identical') assert.deepEqual(row, bytes.subarray(0, stride));
  }
  assert.equal(claims.size, population === 'identical' ? 1 : n, 'claim count');
  if (population === 'mixed') assert.ok(keys.size > 1 && keys.size < n, 'expected partial key reuse');
  else assert.equal(keys.size, population === 'distinct' ? n : 1, 'key count');
  return {keys: keys.size, claims: claims.size};
}

export function generate(name, n, population) {
  const scheme = schemes.get(name);
  assert.ok(scheme?.spki && Number.isInteger(n) && n > 0 && n <= 500);
  assert.ok(['distinct', 'one-key', 'mixed'].includes(population));
  const keys = new Map(), rows = [], timings = {keygen: [], sign: []};
  for (let i = 0; i < n; i++) {
    const keyIndex = population === 'distinct' ? i : population === 'mixed' ? i % Math.min(10, Math.ceil(n / 2)) : 0;
    if (!keys.has(keyIndex)) {
      const start = performance.now();
      const pair = generateKeyPairSync(name);
      timings.keygen.push(performance.now() - start);
      keys.set(keyIndex, pair);
    }
    const {publicKey, privateKey} = keys.get(keyIndex);
    const spki = publicKey.export({type: 'spki', format: 'der'});
    assert.equal(spki.subarray(0, -scheme.pk).toString('hex'), scheme.spki);
    const message = createHash('shake256', {outputLength: messageBytes}).update('rsx-pq-v1/' + i).digest();
    const start = performance.now();
    const signature = sign(null, message, privateKey);
    timings.sign.push(performance.now() - start);
    assert.equal(signature.length, scheme.sig);
    rows.push(Buffer.concat([spki.subarray(-scheme.pk), message, signature]));
  }
  const bytes = Buffer.concat(rows);
  const counts = validateCorpus(scheme, bytes, population);
  return {bytes, receipt: {scheme: name, n, population, ...counts, sha256: digest(bytes), node: process.version,
    openssl: process.versions.openssl, cpu: cpus()[0].model, threads: 1, maxRSSKiB: process.resourceUsage().maxRSS,
    milliseconds: timings}};
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [name, count, population, path] = process.argv.slice(2);
  assert.ok(path, 'node corpus.mjs SCHEME COUNT distinct|one-key|mixed OUTPUT');
  const {bytes, receipt} = generate(name, Number(count), population);
  await writeFile(path, bytes, {flag: 'wx'});
  await writeFile(path + '.json', JSON.stringify(receipt, null, 2) + '\n', {flag: 'wx'});
  console.log(path, receipt.sha256);
}
