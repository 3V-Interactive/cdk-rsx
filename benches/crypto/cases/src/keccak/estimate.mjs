// For the isolated shape_probe.rs cdylib and its estimate.rs companion.
// Timings always use the original modules. All sizes below are per lane.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const paths = process.argv.slice(2);
assert.equal(paths.length, 2, "supply the control and candidate Wasm paths for one width");

function instance(path) {
  const wasm = new WebAssembly.Module(readFileSync(path));
  assert.deepEqual(WebAssembly.Module.imports(wasm), []);
  const p = new WebAssembly.Instance(wasm).exports;
  const input = p.slot();
  const output = p.slot();
  return { p, input, output };
}

const originals = paths.map(instance);
const meters = paths.map(path => instance(path + ".meter"));
for (const { p } of originals) {
  for (const seed of [0, 5, 147, 255]) p.verify(seed);
  p.verify_cases();
}

for (const [name, n, m] of [
  ["keccak_58", 58, 32], ["keccak_76", 76, 32],
  ["shake256_64", 64, 16], ["shake256_80", 80, 16],
  ["shake128_34", 34, 840], ["stream_34", 34, 840],
]) {
  const inputBytes = Buffer.from(Array.from({ length: 2 * n }, (_, i) => (13 * i + 1) & 255));
  let expected;
  if (!name.startsWith("keccak")) {
    expected = Buffer.concat([0, 1].map(i =>
      createHash(m === 840 ? "shake128" : "shake256", { outputLength: m })
        .update(inputBytes.subarray(i * n, (i + 1) * n)).digest()));
  }
  const estimate = [];
  for (const { p, input, output } of [...originals, ...meters]) {
    const read = () => Buffer.from(p.memory.buffer, Number(output), 2 * m);
    Buffer.from(p.memory.buffer, Number(input), inputBytes.length).set(inputBytes);
    read().fill(0xa5);
    if (p.cost) p.cost.value = 0n;
    p[name](input, output);
    if (p.cost) estimate.push(Number(p.cost.value));
    // verify_cases already checked each Keccak shape against RustCrypto.
    expected ??= Buffer.from(read());
    assert.deepEqual(read(), expected, name);
  }

  const pairs = m === 840 ? 4000 : 20000;
  const samples = [[], []];
  for (let i = 0; i < 22; i++) {
    for (const variant of i % 2 ? [1, 0] : [0, 1]) {
      const { p, input, output } = originals[variant];
      const run = p[name];
      Buffer.from(p.memory.buffer, Number(output), 2 * m).fill(0xa5);
      const start = process.hrtime.bigint();
      for (let j = 0; j < pairs; j++) run(input, output);
      const ns = Number(process.hrtime.bigint() - start) / pairs;
      if (i) samples[variant].push(ns);
      assert.deepEqual(Buffer.from(p.memory.buffer, Number(output), 2 * m), expected, name);
    }
  }
  const times = samples.map(values => {
    values.sort((a, b) => a - b);
    return { median: values[10], p95: values[19] };
  });
  console.log(JSON.stringify({ name, estimate, pairs, nsPerPair: times }));
}
