import assert from 'node:assert/strict';

export const DEFAULTS = Object.freeze({
  sizes: [32, 63, 64, 65, 127, 128, 129, 256, 512, 2048, 8192],
  batches: [100], patterns: ['valid', 'invalid', 'mixed'],
  inputs: ['distinct', 'repeated'], contexts: ['fresh-message', 'same-message-warm'],
});
export const MODES = Object.freeze({'fresh-message': 0, 'same-message-warm': 1, control: 2});
export const PATTERNS = Object.freeze({valid: 0, invalid: 1, mixed: 2});

function list(raw, fallback, check, label) {
  const values = raw === undefined ? [...fallback] : raw.split(',').map(value => value.trim());
  assert.ok(values.length && new Set(values).size === values.length, `${label}: empty or duplicate values`);
  for (const value of values) assert.ok(check(value), `${label}: unsupported value ${value}`);
  return values;
}
export function options(argv) {
  const known = new Set(['artifact', 'out', 'pocket-ic', 'cases', 'sizes', 'batches', 'patterns',
    'inputs', 'contexts', 'samples', 'profiles', 'profile-cases', 'symbolize', 'seed']);
  const raw = {};
  for (let index = 0; index < argv.length; index++) {
    const token = argv[index];
    assert.ok(token.startsWith('--'), `Unexpected argument ${token}`);
    const [key, inline] = token.slice(2).split(/=(.*)/s);
    assert.ok(!Object.hasOwn(raw, key), `Repeated option --${key}`);
    if (['help', 'dry-run'].includes(key)) { assert.equal(inline, undefined); raw[key] = true; continue; }
    assert.ok(known.has(key), `Unknown option --${key}`);
    const value = inline ?? argv[++index];
    assert.ok(typeof value === 'string' && value.length && !value.startsWith('--'), `Missing --${key} value`);
    raw[key] = value;
  }
  const integer = (value, minimum, maximum) => /^\d+$/.test(String(value)) && Number(value) >= minimum && Number(value) <= maximum;
  const opt = {...raw,
    sizes: list(raw.sizes, DEFAULTS.sizes, value => integer(value, 0, 1048576), 'sizes').map(Number),
    batches: list(raw.batches, DEFAULTS.batches, value => integer(value, 1, 500), 'batches').map(Number),
    patterns: list(raw.patterns, DEFAULTS.patterns, value => Object.hasOwn(PATTERNS, value), 'patterns'),
    inputs: list(raw.inputs, DEFAULTS.inputs, value => ['distinct', 'repeated'].includes(value), 'inputs'),
    contexts: list(raw.contexts, DEFAULTS.contexts, value => Object.hasOwn(MODES, value) && value !== 'control', 'contexts'),
  };
  assert.ok(integer(raw.samples ?? 1, 1, 32), 'samples must be 1..32');
  assert.ok(integer(raw.profiles ?? 1, 0, 8), 'profiles must be 0..8 per case');
  assert.ok(/^\d+$/.test(raw.seed ?? '1'), 'seed must be a decimal u64');
  opt.samples = Number(raw.samples ?? 1); opt.profiles = Number(raw.profiles ?? 1);
  opt.seed = BigInt(raw.seed ?? 1); assert.ok(opt.seed <= 0xffffffffffffffffn);
  opt.symbolize = raw.symbolize ?? 'auto';
  return opt;
}

export function matrix(cases, opt) {
  assert.ok(cases.length > 0, 'No registered cases');
  const all = new Map();
  for (const item of cases) { assert.equal(typeof item.id, 'string'); assert.ok(!all.has(item.id), `Duplicate case ${item.id}`); all.set(item.id, item); }
  const ids = opt.cases ? opt.cases.split(',') : [...all.keys()];
  assert.equal(new Set(ids).size, ids.length, 'Duplicate case filter');
  for (const id of ids) assert.ok(all.has(id), `Unknown case ${id}`);
  const rows = [];
  for (const id of ids) for (const message_len of opt.sizes) for (const batch of opt.batches)
    for (const pattern of opt.patterns) for (const input of opt.inputs) for (const context of opt.contexts) {
      assert.ok(message_len * batch <= 64 * 1024 * 1024, 'Aggregate logical input exceeds fixture bound');
      rows.push({case_id: id, message_len, batch, pattern, distinct: input === 'distinct', context,
        mode: MODES[context], seed: opt.seed, label: `r${String(rows.length).padStart(6, '0')}`});
    }
  return rows;
}

export function profileRows(rows, opt) {
  const allowed = opt['profile-cases']?.split(',');
  if (allowed) for (const id of allowed) assert.ok(rows.some(row => row.case_id === id), `Unknown profile case ${id}`);
  const counts = new Map();
  return rows.filter(row => {
    if (row.batch > 100 || row.message_len > 2048 || (allowed && !allowed.includes(row.case_id))) return false;
    if (!row.distinct || row.context !== 'fresh-message') return false;
    const count = counts.get(row.case_id) ?? 0;
    if (count >= opt.profiles) return false;
    counts.set(row.case_id, count + 1); return true;
  });
}

export function validateReply(reply, row, setup, {control = false} = {}) {
  assert.equal(reply.ok, true, reply.error);
  assert.equal(BigInt(reply.fixture_id), BigInt(setup.fixture_id));
  assert.equal(reply.batch, row.batch);
  assert.equal(reply.group_len, setup.group_len);
  assert.equal(reply.iterations * reply.group_len, row.batch, 'Count logical operations, not grouped invocations');
  assert.equal(reply.checksums.length, reply.iterations);
  const mask = (1n << 64n) - 1n;
  const folded = reply.checksums.reduce((sum, value) => (((sum << 7n) | (sum >> 57n)) & mask) ^ BigInt(value), 0x6a09e667f3bcc909n);
  assert.equal(BigInt(reply.checksum), folded, 'Complete checksum transcript was corrupted');
  if (control) for (const [index, checksum] of reply.checksums.entries()) assert.equal(BigInt(checksum), BigInt(reply.first_iteration) + BigInt(index));
  const interval = BigInt(reply.prelude_instructions) + BigInt(reply.body_instructions) + BigInt(reply.check_instructions);
  assert.equal(BigInt(reply.end_counter) - BigInt(reply.entry_counter), interval);
  assert.ok(BigInt(reply.warmup_instructions) <= BigInt(reply.prelude_instructions));
  return reply;
}
