import assert from 'node:assert/strict';
import {clients, progress} from './shared.mjs';

const pageSize = 8;
const retention = 64;

function codecs(image) {
  const {types} = image.descriptor;
  const legacy = Object.hasOwn(image.descriptor.constructor, 'requestNodes');
  const make = (schema, bytes) => image.createPayloadCodec(
    legacy ? {schema, bytes, nodes: 32_768, depth: 8} : {schema, bytes}, types);
  return {
    notice: make({k: 'ref', name: 'ClosureNotice'}, 992),
    envelope: make({
      k: 'extension-tuple', items: [{k: 'ref', name: 'ClosureEnvelope'}], extensions: [],
    }, 1024),
  };
}

function notice(number) {
  return {
    number: BigInt(number),
    road: number === 8 ? 'R'.repeat(96) : `County Road ${number}`,
    reason: number === 8 ? 'X'.repeat(512) : `Repair ${number}`,
  };
}

async function append(call, image, records) {
  assert.ok(records.length < retention, 'the frozen Rechain fixture has a 64-record retention limit');
  const value = notice(records.length + 1);
  assert.deepEqual(await call(image, 'publish', value), {ok: value.number - 1n});
  const codec = codecs(image);
  const bytes = codec.envelope.encode([{kind: 1, payload: codec.notice.encode(value)}]);
  records.push({value, bytes});
}

async function history(call, image, records) {
  const codec = codecs(image);
  const blocks = [];
  assert.equal(await call(image, 'last_notice'), BigInt(records.length));
  for (let start = 0; start < records.length; start += pageSize) {
    const page = (await call(image, 'history_page', BigInt(start), pageSize)).ok;
    assert.ok(page, `missing history page at ${start}`);
    assert.equal(page.log_length, BigInt(records.length));
    assert.equal(page.blocks.length, Math.min(pageSize, records.length - start));
    for (const {id, block} of page.blocks) {
      const {value, bytes} = records[blocks.length];
      assert.equal(id, BigInt(blocks.length));
      assert.equal(block.header.context.index, id);
      assert.equal(block.disclosure.tag, 'Original');
      const {payload} = block.disclosure.value;
      assert.deepEqual(payload, bytes);
      const [{kind, payload: body}] = codec.envelope.decode(payload);
      assert.equal(kind, 1);
      assert.deepEqual({...codec.notice.decode(body)}, value);
      blocks.push(block);
    }
  }
  return blocks;
}

async function tip({call, pic}, images, index) {
  await pic.advanceTime(1001);
  for (let round = 0; round < 6; round++) await pic.tick();
  let hash;
  for (const image of images) {
    const proof = (await call(image, 'certified_tip')).ok?.some;
    assert.ok(proof?.certificate.length && proof.hash_tree.length);
    assert.equal(proof.tips.length, 1);
    const [chain] = proof.tips;
    assert.equal(chain.chain, 0);
    assert.equal(chain.tip.tag, 'Tip');
    assert.equal(chain.tip.value.index, index);
    assert.equal(chain.tip.value.hash.length, 32);
    hash ??= chain.tip.value.hash;
    assert.deepEqual(chain.tip.value.hash, hash);
  }
  return hash;
}

async function pause(call, image, paused) {
  const reply = await call(image, 'set_dispatch_paused', paused);
  assert.equal(reply.paused, paused);
  if (paused) {
    assert.equal(reply.pending_call_callbacks, 0n);
    assert.equal(reply.pending_timer_callbacks, 0);
  }
}

export async function seed(ctx) {
  const {baseline, call} = ctx;
  const first = notice(1);
  assert.equal((await call(baseline, 'publish', {...first, reason: 'X'.repeat(513)}))
    .err.value.tag, 'InvalidNotice');
  assert.equal((await call(baseline, 'history_page', 0n, 9)).err.tag, 'InvalidPageSize');
  const records = [];
  for (let i = 0; i < 17; i++) await append(call, baseline, records);
  assert.equal((await call(baseline, 'publish', first)).err.value.tag, 'NumberAlreadyUsed');
  const blocks = await history(call, baseline, records);
  const hash = await tip(ctx, [baseline], BigInt(records.length - 1));
  await pause(call, baseline, true);
  return {records, blocks, hash};
}

async function checkHistory(ctx, images, state) {
  for (const image of images) assert.deepEqual(await history(ctx.call, image, state.records), state.blocks);
  assert.deepEqual(await tip(ctx, images, BigInt(state.records.length - 1)), state.hash);
}

async function extend(ctx, images) {
  const {current, state, call} = ctx;
  await append(call, current, state.records);
  const blocks = await history(call, current, state.records);
  assert.deepEqual(blocks.slice(0, -1), state.blocks, 'append changed previously certified history');
  for (const image of images) assert.deepEqual(await history(call, image, state.records), blocks);
  state.blocks = blocks;
  const hash = await tip(ctx, images, BigInt(state.records.length - 1));
  assert.notDeepEqual(hash, state.hash, 'the tip must advance after a new original record');
  state.hash = hash;
}

export async function verify(ctx) {
  const {current, state, call} = ctx;
  const images = clients(ctx);
  await check(ctx);
  const retained = state.records.length;
  await extend(ctx, images);
  await pause(call, current, true);
  return progress(retained, state.records.length - retained, images);
}

export async function check(ctx) {
  await checkHistory(ctx, clients(ctx), ctx.state);
}

export async function rollback(ctx) {
  const {current, state, call} = ctx;
  await pause(call, current, false);
  await checkHistory(ctx, [current], state);
  await extend(ctx, [current]);
  return 'Rejected KEEP retained the original history and certified tip and accepted a fresh record';
}
