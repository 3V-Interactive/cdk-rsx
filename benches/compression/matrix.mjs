import assert from 'node:assert/strict';

export const MAX_LOGICAL_BYTES = 64 * 1024 * 1024;
export const ALL_SIZES = [32, 128, 512, 2048, 16384, 65536, 262144, 1_900_000];
export const CODECS = ['lz4', 'gzip-1', 'gzip-6'];
const FIELDS = new Set(['artifact', 'oracle', 'out', 'pocket-ic', 'suite', 'sizes', 'batches',
  'patterns', 'directions', 'buffers', 'codecs', 'samples', 'profiles', 'symbolize', 'corpus', 'correctness', 'help', 'dry-run']);
const list = (value, fallback) => value === undefined ? fallback : value.split(',');
export function options(argv) {
  const opt = {suite: 'screen', samples: 1, profiles: 0, symbolize: 'auto', correctness: true};
  for (let i = 0; i < argv.length; i++) {
    assert.ok(argv[i].startsWith('--'), `Expected option: ${argv[i]}`);
    const name = argv[i].slice(2);
    assert.ok(FIELDS.has(name), `Unknown option: ${name}`);
    if (['help', 'dry-run'].includes(name)) opt[name] = true;
    else { assert.ok(argv[i + 1] && !argv[i + 1].startsWith('--'), `Missing --${name} value`); opt[name] = argv[++i]; }
  }
  assert.ok(['screen', 'full', 'correctness'].includes(opt.suite));
  for (const name of ['samples', 'profiles']) {
    opt[name] = Number(opt[name]);
    assert.ok(Number.isInteger(opt[name]) && opt[name] >= (name === 'samples' ? 1 : 0) && opt[name] <= 8);
  }
  if (typeof opt.correctness === 'string') { assert.ok(['0', '1'].includes(opt.correctness)); opt.correctness = opt.correctness === '1'; }
  opt.sizes = opt.sizes === 'none' ? [] : list(opt.sizes, opt.suite === 'full' ? ALL_SIZES : [128, 2048, 65536]).map(Number);
  opt.batches = list(opt.batches, opt.suite === 'full' ? [1, 8, 32, 128, 500] : [32]).map(Number);
  opt.patterns = list(opt.patterns, ['repeat', 'random']);
  opt.directions = list(opt.directions, ['compress', 'decompress']);
  opt.buffers = list(opt.buffers, ['cohort']);
  opt.codecs = list(opt.codecs, CODECS);
  for (const size of opt.sizes) assert.ok(Number.isInteger(size) && size >= 0 && size <= 2_000_000);
  for (const batch of opt.batches) assert.ok(Number.isInteger(batch) && batch >= 1 && batch <= 500);
  for (const pattern of opt.patterns) assert.ok(['repeat', 'random'].includes(pattern));
  for (const direction of opt.directions) assert.ok(['compress', 'decompress'].includes(direction));
  for (const buffer of opt.buffers) assert.ok(['cohort', 'single'].includes(buffer));
  for (const codec of opt.codecs) assert.ok(CODECS.includes(codec));
  for (const name of ['sizes', 'batches', 'patterns', 'directions', 'buffers', 'codecs']) {
    assert.equal(new Set(opt[name]).size, opt[name].length, `Duplicate --${name} value`);
  }
  return opt;
}

export function directionCode(codec, direction) {
  assert.ok(CODECS.includes(codec) && ['compress', 'decompress'].includes(direction));
  return CODECS.indexOf(codec) * 2 + Number(direction === 'decompress');
}

export function synthetic(length, pattern, seed = 1) {
  const bytes = Buffer.alloc(length);
  let word = seed >>> 0 || 1;
  const text = Buffer.from('reactor/observe:actor:route:payload\0');
  for (let i = 0; i < length; i++) {
    word ^= word << 13; word ^= word >>> 17; word ^= word << 5;
    bytes[i] = pattern === 'random' ? word & 255 : text[i % text.length];
  }
  return bytes;
}

export function matrix(opt, packed = []) {
  if (opt.suite === 'correctness') return [];
  const inputs = opt.sizes.flatMap(length => opt.patterns.map(pattern => ({name: `${pattern}-${length}`, length, pattern})));
  inputs.push(...packed);
  const rows = [];
  for (const input of inputs) for (const batch of opt.batches) for (const codec of opt.codecs) for (const direction of opt.directions) for (const buffer of opt.buffers) {
    const maximum = direction === 'compress' ? Math.floor(input.length * 110 / 100) + 64 : input.length;
    const slots = buffer === 'single' ? 1 : batch;
    const admitted = input.length * batch <= MAX_LOGICAL_BYTES && (maximum + 64) * slots <= MAX_LOGICAL_BYTES;
    rows.push({...input, batch, codec, direction, buffer, admitted, label: `r${String(rows.length).padStart(4, '0')}-${codec}`,
      logicalBytes: input.length * batch});
  }
  return rows;
}
