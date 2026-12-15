import assert from 'node:assert/strict';

export const MiB = 1 << 20;
export const page = 4096;
export const region = 65536;
export const sizes = [0, page, region, 4 * region, MiB, 8 * MiB];
// Check the first complete vector lengths and both extremes of the scalar tail.
export const shortSizes = [1, 15, ...Array.from({length: 24}, (_, i) => (i + 1) * 16)
  .flatMap(n => [n, n + 1, n + 15]), 512, 513, 527, 648, 1024, 1025, 1039, 2048, 4093, 4096];
export const shapes = ['Dense', 'Sparse', 'Prefix', 'Reuse'];
export const modes = ['Fresh', 'Dirty', 'Fill', 'Simd', 'Sdk'];
export const modesFor = shape => shape === 'Sparse' ? [...modes, 'Ranges'] : modes;
export const controls = ['Empty', 'Leave', 'Restore', 'OneByte', 'Regions', 'Boundary', 'Seeded', 'Stable', 'Split'];
export const initial = 0x811c9dc5;

export function digest(bytes, state = initial) {
  let i = 0;
  for (; i + 4 <= bytes.length; i += 4) state = Math.imul(state ^ bytes.readUInt32LE(i), 0x01000193);
  for (; i < bytes.length; i++) state = Math.imul(state ^ bytes[i], 0x01000193);
  return state >>> 0;
}

export function changedPages(before, after) {
  assert.equal(before.length, after.length);
  const pages = [];
  for (let i = 0; i < before.length; i += page) {
    if (!before.subarray(i, i + page).equals(after.subarray(i, i + page))) pages.push(i / page);
  }
  return pages;
}

// Independent committed image. Only the bytes that should survive are set.
export function controlImage(operation, seed) {
  const bytes = Buffer.alloc(MiB);
  switch (operation) {
    case 'Leave': bytes.fill(seed); break;
    case 'Seeded': bytes.fill(0xa5, 0, page); break;
    case 'OneByte': bytes[0] = seed; break;
    case 'Regions':
      for (let i = 0; i < MiB; i += region) bytes[i] = seed;
      break;
    case 'Boundary': bytes[page - 1] = bytes[page] = seed; break;
    case 'Empty': case 'Restore': case 'ClearOnly': case 'Stable': break;
    default: throw new Error('Unrecognized control ' + operation);
  }
  return bytes;
}

export function controlReport(operation, seed, before) {
  const empty = operation === 'Empty', clearOnly = operation === 'ClearOnly';
  const keep = {Leave: MiB, OneByte: 1, Regions: 16, Boundary: 2};
  return {borrowed: MiB, written: empty || clearOnly ? 0 : MiB,
    cleared: empty ? 0 : MiB - (keep[operation] ?? 0), passes: empty ? 0 : 1,
    digest: empty ? initial : digest(clearOnly ? before : Buffer.alloc(MiB, seed))};
}

export function sampleReport({shape, cap, seed, mode}) {
  assert.ok(modesFor(shape).includes(mode) && shapes.includes(shape) &&
    (sizes.includes(cap) || (shape === 'Dense' && shortSizes.includes(cap))));
  const extent = shape === 'Prefix' ? Math.min(cap, page - 3) : cap;
  const passes = shape === 'Reuse' ? 4 : 1;
  const sparse = shape === 'Sparse';
  const written = sparse ? Math.ceil(extent / (4 * region)) * 64 : passes * extent;
  const borrowed = mode === 'Ranges' ? written : extent;
  const cleared = ['Fresh', 'Dirty'].includes(mode) ? 0 : borrowed;
  let hash = initial;
  for (let i = 0; i < passes; i++) hash = digest(Buffer.alloc(written / passes, seed + i), hash);
  return {borrowed, written, cleared, passes, digest: hash};
}

export function sampleImage({shape, mode, seed}, {borrowed, passes, written}) {
  assert.notEqual(mode, 'Fresh');
  const bytes = Buffer.alloc(borrowed);
  if (mode === 'Dirty') {
    if (shape === 'Sparse') {
      for (let i = 257; i < borrowed; i += 4 * region) bytes.fill(seed, i, i + 64);
    } else bytes.fill(seed + passes - 1);
  }
  return {digest: digest(bytes), nonzero: mode === 'Dirty' ? written / passes : 0};
}

export function historyImage(count, seed, written) {
  const bytes = Buffer.alloc(page, count & 255);
  bytes.writeBigUInt64LE(BigInt(count));
  bytes.fill(0, 8, 40);
  bytes.fill(seed, 8, 8 + Math.min(32, written));
  return bytes;
}

// Check the *positions* of the touched regions in the allocation, not only
// the aggregate count. Outside the allocation the endpoint also touches TLS,
// the Wire buffers, the stack, allocator metadata and optionally the history.
export function checkIslands(address, cap, ranges) {
  const base = Number(address) / region;
  assert.ok(!cap || Number.isInteger(base));
  const inside = [];
  for (let i = 0; i < Math.ceil(cap / region); i++) {
    if (ranges.some(([a, b]) => Number(a) <= base + i && base + i < Number(b))) inside.push(i);
  }
  assert.deepEqual(inside, Array.from({length: Math.ceil(cap / (4 * region))}, (_, i) => 4 * i));
  return inside.length;
}
