import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {dirname, join, resolve, relative} from 'node:path';
import {fileURLToPath} from 'node:url';

const options = Object.fromEntries(process.argv.slice(2).map(value => {
  const at = value.indexOf('='); assert.ok(at > 2); return [value.slice(2, at), value.slice(at + 1)];
}));
for (const key of ['output', 'artifact', 'dependencies', 'pocket-ic']) assert.ok(options[key], `Missing --${key}`);
const repository = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const output = resolve(options.output);
const within = relative(join(repository, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'), 'Output must be inside factory tests/tmp');
await mkdir(output, {recursive: true});
const require = createRequire(join(resolve(options.dependencies), 'package.json'));
const {PocketIc} = require('@dfinity/pic');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = value => JSON.stringify(value, (_, n) => typeof n === 'bigint' ? n.toString() : n, 2) + '\n';
const H = 65536, H2 = H * 8, S = H * 4;
const op = (code, address = 0, length = 0, other = 0) => [code, address, length, other];
const read = (offset = 0, length = 8, destination = H) => op(1, offset, length, destination);
const write = (offset = 0, length = 8, source = H) => op(2, offset, length, source);
const heapRead = (address = H) => op(4, address);
const heapWrite = (address = H, value = 90) => op(5, address, 0, value);
const repeat = (work, count = 6) => Array.from({length: count}, () => [...work]);
const cases = [
  {name: 'empty', ops: []},
  {name: 'read-same-cold-destination', ops: repeat(read())},
  {name: 'read-same-read-destination', ops: [heapRead(), ...repeat(read())]},
  {name: 'read-same-dirty-destination', ops: [heapWrite(), ...repeat(read())]},
  {name: 'read-disjoint-bytes-same-4k', ops: [heapWrite(), ...Array.from({length: 6}, (_, i) => read(i * 8))]},
  {name: 'read-distinct-4k-same-64k', ops: [heapWrite(), ...Array.from({length: 6}, (_, i) => read(i * 4096))]},
  {name: 'read-distinct-64k', ops: [heapWrite(), ...Array.from({length: 6}, (_, i) => read(i * H))]},
  {name: 'read-header-then-body', ops: [heapWrite(), read(0, 8), read(8, 256), read(264, 256)]},
  {name: 'read-combined-header-body', ops: [heapWrite(), read(0, 264)]},
  {name: 'read-mixed-touched-untouched', ops: [heapWrite(), read(4096, 8), read(0, 8192), read(8192, 8192)]},
  {name: 'read-straddle-64k', ops: [heapWrite(), read(H - 4, 8), read(H - 4, 8), read(H - 4, 8)]},
  {name: 'read-cold-distinct-destinations', ops: Array.from({length: 6}, (_, i) => read(i * 4096, 8, H + i * H))},
  {name: 'write-same-cold-source', ops: repeat(write(S))},
  {name: 'write-same-read-source', ops: [heapRead(), ...repeat(write(S))]},
  {name: 'write-same-dirty-source', ops: [heapWrite(), ...repeat(write(S))]},
  {name: 'write-distinct-4k-same-64k', ops: [heapRead(), ...Array.from({length: 6}, (_, i) => write(S + i * 4096))]},
  {name: 'write-distinct-64k', ops: [heapRead(), ...Array.from({length: 6}, (_, i) => write(S + i * H))]},
  {name: 'read-then-write-then-read', ops: [heapWrite(), read(S), write(S), read(S), write(S)]},
  {name: 'write-then-read', ops: [heapRead(), write(S), read(S), read(S)]},
  {name: 'read-copy-overwrites-heap', ops: [heapWrite(H, 1), read(0), heapRead(), heapWrite(H, 2), read(0), heapRead()], checksum: 0},
  {name: 'write-copy-observes-source', ops: [heapWrite(H, 17), write(S), heapWrite(H, 29), write(S), read(S, 8, H2), heapRead(H2), heapWrite(), write(S)], checksum: 29},
  {name: 'grow-zero', ops: repeat(op(3, 0))},
  {name: 'grow-one', ops: repeat(op(3, 1))},
  {name: 'grow-256', ops: repeat(op(3, 256))},
  {name: 'grow-fail', ops: repeat(op(3, 2 ** 32))},
  {name: 'heap-tracking-control', ops: [heapRead(H), heapRead(H + 4096), heapRead(H + H), heapWrite(H), heapWrite(H + 4096), heapWrite(H + H)]},
];
for (const length of [0, 1, 8, 32, 256, 1024, 4096, 8192, 65536]) {
  cases.push({name: `read-length-${length}`, ops: [heapWrite(H), ...repeat(read(0, length))]});
  cases.push({name: `write-length-${length}`, ops: [heapRead(H), ...repeat(write(S, length))]});
}

function encode(ops) {
  assert.ok(ops.length <= 8);
  const bytes = new Uint8Array(256), view = new DataView(bytes.buffer);
  for (let index = 0; index < 8; index++) for (let word = 0; word < 4; word++)
    view.setBigUint64(index * 32 + word * 8, BigInt(ops[index]?.[word] ?? 0), true);
  return bytes;
}
function decode(bytes) {
  assert.equal(bytes.length, 88);
  const v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const words = Array.from({length: 11}, (_, i) => v.getBigUint64(i * 8, true));
  assert.equal(words[0], 0x535441424c453031n);
  return {stablePages: words[1], spans: words.slice(2, 10), checksum: words[10]};
}

const binary = resolve(options['pocket-ic']);
const binaryBytes = await readFile(binary);
assert.equal(sha(binaryBytes), '1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c');
const wasm = await readFile(resolve(options.artifact));
const serverUrl = options.server ?? 'http://127.0.0.1:42653';
const pic = await PocketIc.create(serverUrl, {application: [{state: {type: 'new'},
  enableDeterministicTimeSlicing: true, enableBenchmarkingInstructionLimits: false}], processingTimeoutMs: 120000});
const results = [];
const sourceFiles = [fileURLToPath(import.meta.url), join(dirname(fileURLToPath(import.meta.url)), 'probe.wat')];
try {
  const canisterId = await pic.createCanister({cycles: 1_000_000_000_000_000_000n});
  await pic.installCode({canisterId, wasm, arg: new Uint8Array()});
  await pic.updateCall({canisterId, method: 'noop'});
  let expectedPages = 256n;
  for (const entry of cases) {
    const trials = [];
    for (let trial = 0; trial < 3; trial++) {
      const result = decode(await pic.updateCall({canisterId, method: 'measure', arg: encode(entry.ops)}));
      for (const [code, address] of entry.ops) if (code === 3 && address < 2 ** 32) expectedPages += BigInt(address);
      assert.equal(result.stablePages, expectedPages, `${entry.name} growth result`);
      if (entry.checksum !== undefined) assert.equal(result.checksum, BigInt(entry.checksum), entry.name);
      if (trials.length) assert.deepEqual(result.spans, trials[0].spans, `${entry.name} instruction repetition`);
      const lengthCase = /^(read|write)-length-(\d+)$/.exec(entry.name);
      if (lengthCase) {
        const [, operation, text] = lengthCase, length = BigInt(text);
        const expected = length === 0n ? (operation === 'read' ? 219n : 224n)
          : length + (operation === 'read' ? 239n : 244n);
        for (const span of result.spans.slice(3, 7)) assert.equal(span, expected, `${entry.name} warm copy charge`);
      }
      trials.push(result);
    }
    results.push({...entry, trials});
    console.log(`${entry.name}: ${trials[0].spans.join(', ')}`);
  }
  await writeFile(join(output, 'results.json'), json({status: 'PASS',
    scope: 'Actual wasm64 System API interval costs, including counter and operation-dispatch scaffolding. No SDK, scheduler, or whole-call cycle qualification.',
    server: {url: serverUrl, binary, sha256: sha(binaryBytes), version: execFileSync(binary, ['--version'], {encoding: 'utf8'}).trim()},
    instance: pic.client.instancePath, canister: canisterId.toText(),
    artifact: {path: resolve(options.artifact), sha256: sha(wasm)},
    sources: Object.fromEntries(await Promise.all(sourceFiles.map(async path => [relative(repository, path), sha(await readFile(path))]))),
    compiler: execFileSync('wat2wasm', ['--version'], {encoding: 'utf8'}).trim(),
    configuration: {subnet: 'Application', deterministicTimeSlicing: true, benchmarkingInstructionLimits: false,
      heapBytesAtInstall: 128 * 65536, stableBytesAtInstall: 256 * 65536,
      initialNonzeroStableBytes: 2097152, noopBeforeMeasuredSequence: true, trialsPerCase: 3},
    results}));
} finally {await pic.tearDown()}
