import assert from 'node:assert/strict';

// Host-only oracle. No model work or key selection runs in the canister.
export class LedgerModel {
  constructor(population) {
    assert.ok(Number.isSafeInteger(population) && population > 0 && population <= 1_000_000);
    this.population = population;
    this.accounts = new Float64Array(population + 32);
    this.present = new Uint8Array(population + 32);
    this.length = population;
    for (let key = 0; key < population; key++) {
      this.accounts[key] = key * 3;
      this.present[key] = 1;
    }
  }
  lengths() {return [BigInt(this.length), BigInt(this.population), BigInt(this.population)]}
  lookup(start, stride, count, mixed) {
    let sum = 0;
    for (let index = 0; index < count; index++) {
      const key = (start + index * stride) % this.length;
      assert.equal(this.present[key], 1);
      sum += mixed && index % 3 ? key * 3 + index % 3 : this.accounts[key];
    }
    return BigInt(sum);
  }
  transfer(start, stride, count) {
    let sum = 0;
    for (let index = 0; index < count; index++) {
      const from = (start + index * stride) % this.length, to = (from + 1) % this.length;
      assert.equal(this.present[from], 1); assert.equal(this.present[to], 1);
      sum += this.accounts[from] + this.accounts[to] + from * 6 + 3;
      const amount = Math.min(this.accounts[from], 1);
      this.accounts[from] -= amount; this.accounts[to] += amount;
    }
    return BigInt(sum);
  }
  scan(start, count) {
    return this.entries(0, start, count).reduce((sum, [, value]) => sum + value, 0n);
  }
  insert(key) {
    assert.ok(Number.isSafeInteger(key) && key >= this.population && key < this.present.length);
    const fresh = this.present[key] === 0;
    this.present[key] = 1; this.accounts[key] = key * 3;
    if (fresh) this.length++;
    return fresh;
  }
  remove(keys) {
    const removed = keys.map(input => {
      const key = Number(input);
      assert.ok(Number.isSafeInteger(key) && key >= 0);
      if (key >= this.present.length || !this.present[key]) return null;
      const pair = {some: [BigInt(key), BigInt(this.accounts[key])]};
      this.present[key] = 0; this.length--;
      return pair;
    });
    return {removed, lengths: this.lengths()};
  }
  popFirst(count) {
    const keys = [];
    for (let key = 0; key < this.present.length && keys.length < count; key++) {
      if (this.present[key]) keys.push(BigInt(key));
    }
    const reply = this.remove(keys);
    while (reply.removed.length < count) reply.removed.push(null);
    return reply;
  }
  maximumKeys(count) {
    const keys = [];
    for (let key = this.present.length - 1; key >= 0 && keys.length < count; key--) {
      if (this.present[key]) keys.push(BigInt(key));
    }
    return keys;
  }
  entries(plane, start, count) {
    assert.ok(Number.isInteger(plane) && plane >= 0 && plane < 3);
    const result = [], limit = plane ? this.population : this.present.length;
    for (let key = start; key < limit && result.length < count; key++) {
      if (plane || this.present[key]) result.push([BigInt(key), BigInt(plane ? key * 3 + plane : this.accounts[key])]);
    }
    return result;
  }
}
