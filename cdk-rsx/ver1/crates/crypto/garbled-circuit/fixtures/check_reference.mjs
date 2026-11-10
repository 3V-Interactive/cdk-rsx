// SPDX-License-Identifier: MIT
// Independent bytewise cross-check of Python integer equations. AES uses the
// Node/OpenSSL binding; no Rust algorithm or generated Rust output is loaded.
import assert from 'node:assert/strict';
import {createCipheriv} from 'node:crypto';
import {readFileSync} from 'node:fs';

const zero = () => Buffer.alloc(16);
const bytes = value => Buffer.from(value, 'hex');
const xor = (...inputs) => {
  const output = zero();
  for (const input of inputs) {
    assert.equal(input.length, 16);
    for (let i = 0; i < 16; i++) output[i] ^= input[i];
  }
  return output;
};
const double = input => {
  const output = zero();
  let carry = 0;
  for (let i = 0; i < 16; i++) {
    output[i] = ((input[i] << 1) | carry) & 255;
    carry = input[i] >>> 7;
  }
  output[0] ^= carry * 0x87;
  return output;
};
const le128 = value => {
  const output = zero();
  let remaining = BigInt(value);
  for (let i = 0; i < 16; i++) {
    output[i] = Number(remaining & 255n);
    remaining >>= 8n;
  }
  assert.equal(remaining, 0n);
  return output;
};
const aes = input => {
  const cipher = createCipheriv('aes-128-ecb', zero(), null);
  cipher.setAutoPadding(false);
  return Buffer.concat([cipher.update(input), cipher.final()]);
};
const h = (label, tweak) => {
  const input = xor(double(label), le128(tweak));
  return xor(aes(input), input);
};
const selected = (bit, label) => bit ? label : zero();
const expect = (actual, expected) => assert.equal(actual.toString('hex'), expected);
const data = JSON.parse(readFileSync(new URL('./reference-vectors.json', import.meta.url)));
expect(aes(zero()), '66e94bd4ef8a2c3b884cfa59ca342b2e');
for (const row of data.hash_vectors) {
  const label = bytes(row.label_hex), tweak = le128(row.tweak_decimal);
  expect(tweak, row.tweak_le_hex);
  expect(double(label), row.doubled_hex);
  const input = xor(double(label), tweak);
  expect(input, row.aes_input_hex);
  expect(aes(input), row.aes_output_hex);
  expect(h(label, row.tweak_decimal), row.hash_hex);
}
let evaluations = 0;
for (const row of data.half_gate_vectors) {
  const a = bytes(row.a0_hex), b = bytes(row.b0_hex), delta = bytes(row.delta_hex);
  const a1 = xor(a, delta), b1 = xor(b, delta), g = BigInt(row.gate_index_decimal);
  const tg = xor(h(a, 2n*g), h(a1, 2n*g), selected(b[0]&1, delta));
  const te = xor(h(b, 2n*g+1n), h(b1, 2n*g+1n), a);
  expect(tg, row.tg_hex); expect(te, row.te_hex);
  assert.equal(Buffer.concat([tg, te]).length, 32);
  expect(Buffer.concat([tg, te]), row.table_tg_te_hex);
  for (const e of row.evaluations) {
    const wa = e.a ? a1 : a, wb = e.b ? b1 : b;
    const wg = xor(h(wa, 2n*g), selected(wa[0]&1, tg));
    const we = xor(h(wb, 2n*g+1n), selected(wb[0]&1, xor(te, wa)));
    const output = xor(wg, we);
    expect(output, e.output_label_hex);
    expect(output, e.a & e.b ? row.c1_hex : row.c0_hex);
    assert.equal((output[0] ^ bytes(row.c0_hex)[0]) & 1, e.a & e.b);
    evaluations++;
  }
}
assert.equal(data.hash_vectors.length, 12);
assert.equal(data.half_gate_vectors.length, 8);
assert.equal(evaluations, 32);
console.log(JSON.stringify({status:'PASS', hash_vectors:12, half_gate_vectors:8,
  evaluations, node:process.version, openssl:process.versions.openssl}));
