import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';

export const loads = ['32-13', '85-85'];
export const methods = ['owned', 'copied', 'scoped'];
export const modes = methods.flatMap(method => [false, true].map(reuse => ({method, reuse})));
export const sequence = [...'abcabcabcabc', 'short', 'truncated', 'bad-slot', 'bad-signature', 'recovery'];

export async function corpus(directory, load) {
  const file = name => readFile(join(directory, load, name));
  const [count, keys] = load.split('-').map(Number);
  const table = await file('keys');
  assert.equal(table.length, keys * 1312);
  const cases = {};
  for (const name of ['a','b','c','short']) {
    const n = name === 'short' ? 1 : count;
    const envelopes = await file(name + '.envelopes');
    const signatures = await file(name + '.signatures');
    const digest = await file(name + '.digest');
    assert.equal(envelopes.length, n * 350);
    assert.equal(signatures.length, n * 2420);
    assert.equal(digest.length, 32);
    for (let i = 0; i < n; i++) assert.equal(envelopes[i * 350], i % keys);
    cases[name] = {n, keys: Math.min(keys, n), envelopes, signatures, digest: digest.toString('hex'), status: 0};
  }
  assert.equal(new Set(Object.values(cases).map(c => c.digest)).size, 4);
  const a = cases.a;
  cases.truncated = {...a, signatures: a.signatures.subarray(0, -1), status: 1};
  cases['bad-slot'] = {...a, envelopes: Buffer.from(a.envelopes), status: 2};
  cases['bad-slot'].envelopes[0] = keys;
  cases['bad-signature'] = {...a, signatures: Buffer.from(a.signatures), status: 3};
  cases['bad-signature'].signatures[2420] ^= 1;
  cases.recovery = a;
  return {table, cases};
}

export function checkReport(r, input, previous, replay) {
  const {status, n, keys, digest, envelopes, signatures} = input;
  assert.equal(r.status, status);
  assert.equal(r.envelopes[1], envelopes.length);
  assert.equal(r.signatures[1], signatures.length);
  const verified = status === 0 || status === 3;
  const pairs = verified && n === keys ? Math.floor(n / 2) : 0;
  assert.equal(r.checked, verified ? n : 0);
  assert.equal(r.pairs, pairs);
  assert.equal(r.prepared, verified ? keys - 2 * pairs : 0);
  assert.equal(r.verifier[1], verified ? 28736 : 0);
  assert.equal(r.end, previous.end + BigInt(r.stored));
  assert.equal(replay.end, r.end);
  if (status) {
    assert.equal(r.stored + r.raw, 0);
    assert.equal(r.append + r.encode + r.compress, 0n);
    assert.deepEqual(replay, previous);
  } else {
    assert.ok(r.stored > 8 && r.raw > 0 && r.stored <= r.block[1] && r.raw <= r.wire[1]);
    assert.ok(r.encode > 0n && r.compress > 0n && r.append > 0n);
    assert.equal(replay.count, n);
    assert.equal(replay.digest, digest);
  }
}

// Explicit payload ledger, excluding reply and runtime internals. Count
// each nonempty Vec request and each workspace's first page reservation.
// The row size and actual grant lengths come from the installed image.
export function buffers(method, reuse, requestBytes, r, workspaces) {
  const grants = {};
  const allocations = {};
  function grant(name, cap) {
    const [address, len] = r[name];
    if (!len) return;
    assert.ok(len <= cap);
    assert.equal(address % 65536, 0);
    if (!workspaces.has(name)) {
      workspaces.set(name, address);
      allocations[name] = Math.ceil(cap / 65536) * 65536;
    }
    assert.equal(address, workspaces.get(name));
    grants[name] = len;
  }
  if (method === 'scoped') {
    grant('frame', 256 * 1024);
    for (const name of ['envelopes', 'signatures']) {
      const [address, len] = r[name];
      assert.ok(address >= r.frame[0] && address + len <= r.frame[0] + requestBytes);
    }
  } else {
    allocations.frame = requestBytes;
    allocations.envelopes = r.envelopes[1];
    allocations.signatures = r.signatures[1];
  }
  if (method !== 'owned') assert.equal(r.frame[1], requestBytes);
  if (r.entries[1]) {
    const stride = r.entries[1] / r.checked;
    assert.ok(Number.isInteger(stride));
    if (!workspaces.has('entrySize')) workspaces.set('entrySize', stride);
    assert.equal(workspaces.get('entrySize'), stride);
    allocations.entries = r.entries[1];
  } else if (r.status === 2) {
    // open() allocates before validating the first key. It drops the
    // incomplete Vec on this path, so there is no reported live span.
    assert.ok(workspaces.has('entrySize'));
    allocations.entries = r.envelopes[1] / 350 * workspaces.get('entrySize');
  }
  grant('verifier', 28736);
  if (reuse) {
    grant('wire', 85 * 160);
    grant('block', 28 + Math.floor(85 * 160 * 1.1));
  } else if (r.stored) {
    allocations.wire = r.wire[1];
    allocations.block = r.block[1];
  }
  const total = object => Object.values(object).reduce((a,b) => a + b, 0);
  return {allocations, allocCount: Object.keys(allocations).length, allocBytes: total(allocations),
    grants, cleared: total(grants), icCopy: requestBytes,
    fieldCopy: method === 'scoped' ? 0 : r.envelopes[1] + r.signatures[1], stableCopy: r.stored};
}
