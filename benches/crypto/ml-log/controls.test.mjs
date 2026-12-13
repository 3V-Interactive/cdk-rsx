import test from 'node:test';
import assert from 'node:assert/strict';
import {deflateSync} from 'node:zlib';
import {classify, pixels} from './pages.mjs';
import {buffers, checkReport, sequence} from './workload.mjs';

const blank = {entries:[0,0], verifier:[0,0], wire:[0,0], block:[0,0], frame:[0,0],
  envelopes:[0,0], signatures:[0,0]};

test('changing corpora, short after long, three failures and recovery', () => {
  assert.equal(sequence.slice(0,12).join(''), 'abc'.repeat(4));
  assert.deepEqual(sequence.slice(12), ['short','truncated','bad-slot','bad-signature','recovery']);
  const input = {status:3, n:85, keys:85, envelopes:{length:29750}, signatures:{length:205700}};
  const previous = {end:42n, digest:'previous'};
  const r = {status:3, end:42n, stored:0, raw:0, checked:85, pairs:42, prepared:1,
    append:0n, encode:0n, compress:0n, envelopes:[0,29750], signatures:[0,205700], verifier:[65536,28736]};
  checkReport(r, input, previous, previous);
  assert.throws(() => checkReport(r, input, previous, {...previous,digest:'changed'}));
  assert.throws(() => checkReport({...r,checked:84}, input, previous, previous));
  assert.throws(() => checkReport({...r,append:3n}, input, previous, previous));
});

test('one frame, two borrowed fields and a single warm row allocation', () => {
  const request = 2775, w = new Map();
  const r = {frame:[65536,request], envelopes:[65538,350], signatures:[65890,2420],
    entries:[131072,160], verifier:[196608,28736], wire:[262144,160], block:[327680,204], checked:1, stored:100};
  const cold = buffers('scoped', true, request, r, w);
  assert.equal(cold.allocCount, 5);
  assert.equal(cold.allocBytes, 7 * 65536 + 160);
  const warm = buffers('scoped', true, request, r, w);
  assert.equal(warm.allocCount, 1);
  assert.equal(warm.cleared, request + 28736 + 160 + 204);
  assert.equal(warm.fieldCopy, 0);
  assert.throws(() => buffers('scoped', true, request, {...r, signatures:[160000,2420]}, w));
  const owned = buffers('owned', false, request, r, new Map());
  assert.equal(owned.fieldCopy, 2770);
  assert.equal(owned.allocCount, 7);
});

test('changed pages count once with overlapping spans and enforce restored scratch', () => {
  const r = {...blank, frame:[65536,8192], wire:[65536,4096], verifier:[196608,28736]};
  const heap = classify(r, 'copied', false);
  heap.visit(65536, true, true);
  heap.visit(65536 + 4095, true, false);
  heap.visit(65536 + 4096, true, true);
  assert.throws(() => heap.finish());
  heap.tiles.add(3);
  assert.deepEqual(heap.finish(), {bySpan:{'frame+wire':[16],frame:[17]},
    changedBytes:{'frame+wire':2,frame:1}, changedPages:2});
  assert.throws(() => heap.visit(196608, false, true));
});

test('lossless pixel boundaries distinguish newly allocated zeros from changed bytes', () => {
  const data = Buffer.alloc(256 * (1 + 256 * 3));
  data[15 * 769 + 1 + 255 * 3] = 1;
  data[16 * 769 + 1] = 2;
  const z = deflateSync(data);
  // Only the pinned layout fields consumed by pixels() are needed here.
  const png = Buffer.alloc(57 + z.length);
  png.write('89504e470d0a1a0a', 0, 'hex');
  png.writeUInt32BE(256,16);
  png.writeUInt32BE(256,20);
  png.set([8,2],24);
  png.writeUInt32BE(z.length,33);
  png.write('IDAT',37);
  z.copy(png,41);
  png.write('IEND',49 + z.length);
  const summary = {kind:'memory_byte_diff', coverage:{all_selected_byte_positions_classified:true},
    image:{width:'256',height:'256',resampled:false,png_bytes:png.length},
    palette:['newly_allocated_zero','newly_allocated_nonzero','became_zero'].map((name,i) =>
      ({class:name,rgb:[String(i),'0','0']})),
    pages:[{byte_pixel_body:{x:'0',y:'0'},start_address:'65536',counts:{changed_existing_bytes:'1',
      after_nonzero_bytes:'1',classes:{newly_allocated_nonzero:'1'}}}]};
  const values = [];
  pixels(summary,png,(...args) => values.push(args));
  assert.deepEqual(values,[[65536+4095,true,true],[65536+4096,true,false]]);
  summary.pages[0].counts.after_nonzero_bytes = '9';
  assert.throws(() => pixels(summary,png,() => {}));
});
