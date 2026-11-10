import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {gzipSync} from 'node:zlib';
import {synthetic} from './matrix.mjs';

export function oracle(executable, args) {
  const result = spawnSync(executable, args, {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
  assert.equal(result.status, 0, result.stderr || String(result.error));
  return result.stdout;
}
const extension = length => {
  const bytes = [];
  while (length >= 255) {bytes.push(255); length -= 255;}
  bytes.push(length); return bytes;
};

// Standard block with exact scalar-forward expected expansion and final5 literals.
export function matchBlock(offset, length, prefixLength = offset, seed = offset) {
  assert.ok(offset > 0 && offset <= prefixLength && length >= 7);
  const prefix = synthetic(prefixLength, 'random', seed);
  const encoded = [Math.min(prefix.length, 15) * 16 + Math.min(length - 4, 15)];
  if (prefix.length >= 15) encoded.push(...extension(prefix.length - 15));
  encoded.push(...prefix, offset & 255, offset >>> 8);
  if (length >= 19) encoded.push(...extension(length - 19));
  encoded.push(0x50, 11, 22, 33, 44, 55);
  const raw = [...prefix];
  for (let i = 0; i < length; i++) raw.push(raw[raw.length - offset]);
  raw.push(11, 22, 33, 44, 55);
  return {raw: Buffer.from(raw), encoded: Buffer.from(encoded)};
}

export function fixtures() {
  const rows = [];
  for (const length of [...Array.from({length: 41}, (_, i) => i), 63,64,65,127,128,129,255,256,257,511,512,513,
    2047,2048,2049,65534,65535,65536]) {
    for (const pattern of ['repeat', 'random']) rows.push({name: `${pattern}-${length}`,
      raw: synthetic(length, pattern), input_offset: length % 16, output_offset: (length + 7) % 16, compress: true});
  }
  for (let offset = 1; offset <= 31; offset++) for (const length of [7,8,15,16,17,31,32,33,47,48,49]) {
    for (let align = 0; align < 16; align++) rows.push({name: `offset${offset}-match${length}-align${align}`,
      ...matchBlock(offset, length, offset + 16, offset * 31 + length), input_offset: (align + offset) % 16,
      output_offset: align, compress: true});
  }
  for (let input = 0; input < 16; input++) for (let output = 0; output < 16; output++) {
    rows.push({name: `alignment-${input}-${output}`, ...matchBlock(17, 33, 49),
      input_offset: input, output_offset: output, compress: true});
  }
  // A short literal/match token with a long initialized final literal sequence
  // reaches the decoder's fast-token path. Larger offsets get an earlier
  // sequence so their backreferences remain valid despite the short literals.
  for (let offset = 1; offset <= 31; offset++) for (const length of [4,5,6,18]) for (let align = 0; align < 16; align++) {
    const intro = offset <= 14 ? null : matchBlock(1, 7, 32, offset);
    const prefix = synthetic(14, 'random', offset + 99), tail = synthetic(20, 'random', offset + 123);
    const encoded = [...(intro ? intro.encoded.subarray(0, -6) : []), 0xe0 + length - 4, ...prefix, offset, 0, 0xf0, 5, ...tail];
    const raw = [...(intro ? intro.raw.subarray(0, -5) : []), ...prefix];
    for (let i = 0; i < length; i++) raw.push(raw[raw.length - offset]);
    raw.push(...tail);
    rows.push({name: `fast-token-offset${offset}-length${length}-align${align}`, raw: Buffer.from(raw), encoded: Buffer.from(encoded),
      input_offset: align, output_offset: (align + offset) % 16, compress: true});
  }
  return rows.map(row => ({...row, capacity: row.raw.length}));
}

export function malformed() {
  const rows = [Buffer.from([0,0,0]), Buffer.from([0,255,255]), Buffer.from([255,255]),
    Buffer.from([0x10, 65, 0, 0]), Buffer.from([0xf0, 255]), Buffer.from([0xf0]),
    Buffer.from([0x0f,1,0,255]), Buffer.from([0x20,65])].map((encoded, i) =>
      ({name: `malformed-${i}`, raw: Buffer.alloc(0), encoded, capacity: 64, compress: false, expected_reject: true}));
  for (const capacity of [0,1,7,15,16,31]) rows.push({name: `short-output-${capacity}`,
    ...matchBlock(1, 64), capacity, compress: false, expected_reject: true});
  const complete = matchBlock(17, 49, 33).encoded;
  for (let length = 0; length < complete.length; length++) rows.push({name: `truncated-${length}`,
    raw: Buffer.alloc(0), encoded: complete.subarray(0, length), capacity: 128, compress: false});
  for (let token = 0; token < 256; token++) rows.push({name: `adversarial-token-${token}`,
    raw: Buffer.alloc(0), encoded: Buffer.concat([Buffer.from([token]), synthetic(31, 'random', token + 1)]),
    capacity: 128, compress: false});
  return rows.map((row, i) => ({...row, input_offset: i % 16, output_offset: (i + 3) % 16}));
}

export async function runCorrectness({actor, executable, output, capture}) {
  const cases = fixtures();
  const rawPath = join(output, 'correctness-raw.json'), encodedPath = join(output, 'correctness-upstream.json');
  await writeFile(rawPath, JSON.stringify(cases.map(row => row.raw.toString('hex'))), {flag: 'wx'});
  oracle(executable, ['encode-batch', rawPath, encodedPath]);
  const encoded = JSON.parse(await readFile(encodedPath, 'utf8'));
  cases.forEach((row, i) => {row.encoded ??= Buffer.from(encoded[i], 'hex'); row.expected_ok = true;});
  const invalid = malformed();
  for (const [i, row] of invalid.entries()) {
    const path = join(output, `malformed-${i}.lz4`);
    await writeFile(path, row.encoded, {flag: 'wx'});
    const expected = JSON.parse(oracle(executable, ['probe', path, String(row.capacity)]));
    row.expected_ok = expected.ok;
    if (row.expected_reject) assert.equal(row.expected_ok, false, row.name);
    if (expected.ok) row.raw = Buffer.from(expected.decoded, 'hex');
  }
  cases.push(...invalid);
  // Batch at actual bytes, not a guessed row count. Each batch also stays under
  // the endpoint's2MB aggregate output capacity including encoder reserve.
  const groups = []; let group = [], bytes = 0;
  for (const row of cases) {
    const size = row.raw.length * 2.1 + row.encoded.length + row.capacity + 128;
    if (group.length && (group.length === 500 || bytes + size > 1_700_000)) {groups.push(group); group = []; bytes = 0;}
    group.push(row); bytes += size;
  }
  if (group.length) groups.push(group);
  const receipts = [], verified = [];
  for (const [index, group] of groups.entries()) {
    const request = group.map(({raw, encoded, input_offset, output_offset, capacity, compress}) =>
      ({raw, encoded, input_offset, output_offset, capacity, compress}));
    const measured = await capture(`correctness-${index}`, 'probe', () => actor.probe(request));
    assert.ok(measured.ok, measured.error);
    const answers = measured.measured.value;
    assert.equal(answers.length, group.length);
    for (let i = 0; i < answers.length; i++) {
      const row = group[i], answer = answers[i];
      assert.equal(answer.guards_ok, true, row.name);
      assert.equal(answer.decode_ok, row.expected_ok, row.name);
      if (row.expected_ok) assert.deepEqual(Buffer.from(answer.decoded), row.raw, row.name);
      if (row.compress) verified.push([row.raw.toString('hex'), Buffer.from(answer.compressed).toString('hex')]);
    }
    const archive = group.map((row, i) => ({...row, raw: row.raw.toString('hex'), encoded: row.encoded.toString('hex'),
      reply: {...answers[i], compressed: Buffer.from(answers[i].compressed).toString('hex'), decoded: Buffer.from(answers[i].decoded).toString('hex')}}));
    await writeFile(join(output, `correctness-${index}.json.gz`), gzipSync(JSON.stringify(archive), {mtime: 0}), {flag: 'wx'});
    receipts.push({index, cases: group.length, endpoint: measured.endpoint});
  }
  const verifyPath = join(output, 'correctness-wasm-outputs.json');
  await writeFile(verifyPath, JSON.stringify(verified), {flag: 'wx'});
  const upstream = JSON.parse(oracle(executable, ['verify-batch', verifyPath]));
  assert.equal(upstream.checked, verified.length);
  let matchProbe = null;
  if (typeof actor.match_probe === 'function') {
    const result = await capture('correctness-match-helper', 'match_probe', () => actor.match_probe());
    assert.ok(result.ok, result.error); assert.equal(result.measured.value, 16 * 16 * 66);
    matchProbe = {cases: result.measured.value, endpoint: result.endpoint};
  }
  return {status: 'PASS', cases: cases.length, upstreamCheckedWasmBlocks: upstream.checked,
    adversarial: invalid.length, rejected: invalid.filter(row => !row.expected_ok).length,
    batches: receipts, matchProbe,
    scope: 'Actual installed Wasm decodes upstream/crafted standard blocks; host checks every original byte and output canary. Native upstream independently decodes every Wasm-produced block. No native fallback substitutes for this gate.'};
}
