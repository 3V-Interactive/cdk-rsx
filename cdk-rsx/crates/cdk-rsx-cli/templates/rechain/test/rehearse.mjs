import assert from 'node:assert/strict';
import { Principal } from '@icp-sdk/core/principal';

const visitor = Principal.anonymous();
const pageSize = 8;
const capacity = 64;

function codecs(image) {
  const { types } = image.descriptor;
  const legacy = Object.hasOwn(image.descriptor.constructor, 'requestNodes');
  const make = (schema, bytes) => image.createPayloadCodec(
    legacy ? {schema, bytes, nodes: 32_768, depth: 8} : {schema, bytes}, types);
  let notice = types.ClosureNotice;
  while (notice?.k === 'ref') notice = types[notice.name];
  assert.ok(notice, 'missing registered ClosureNotice payload');
  return {
    notice: make(notice, 992),
    detour: notice.extensions.some(({ name }) => name === 'detour'),
    envelope: make({
      k: 'extension-tuple', items: [{ k: 'ref', name: 'ClosureEnvelope' }], extensions: [],
    }, 1024),
  };
}

function makeNotice(number) {
  return {
    number: BigInt(number),
    road: number === 8 ? 'R'.repeat(96) : `County Road ${number}`,
    reason: number === 8 ? 'X'.repeat(512) : 'Drainage repair',
  };
}

function bytesOf({ envelope, notice }, value) {
  return envelope.encode([{ kind: 1, payload: notice.encode(value) }]);
}

async function publish(call, image, codec, value) {
  assert.deepEqual(await call(image, 'publish', value), { ok: value.number - 1n });
  return { value, bytes: bytesOf(codec, value) };
}

async function readHistory({ callAs }, image, expected) {
  const { envelope, notice, detour } = codecs(image);
  const blocks = [];
  for (let start = 0; start < expected.length; start += pageSize) {
    const response = await callAs(visitor, image, 'history_page', BigInt(start), pageSize);
    const page = response.ok;
    assert.ok(page, `could not read page at ${start}`);
    assert.equal(page.log_length, BigInt(expected.length));
    assert.equal(page.blocks.length, Math.min(pageSize, expected.length - start));
    for (const { id, block } of page.blocks) {
      assert.equal(id, BigInt(blocks.length));
      assert.equal(block.header.context.index, id);
      assert.equal(block.disclosure.tag, 'Original');
      const { payload } = block.disclosure.value;
      const { value, bytes } = expected[blocks.length];
      assert.deepEqual(payload, bytes);
      const [{ kind, payload: body }] = envelope.decode(payload);
      assert.equal(kind, 1);
      const { number, road, reason } = value;
      const fields = { number, road, reason };
      if (detour) fields.detour = value.detour ?? null;
      assert.deepEqual({ ...notice.decode(body) }, fields);
      blocks.push(block);
    }
  }
  return blocks;
}

async function assertTip({ callAs, pic }, image, index) {
  await pic.advanceTime(1001);
  for (let round = 0; round < 6; round++) await pic.tick();
  const proof = (await callAs(visitor, image, 'certified_tip')).ok?.some;
  assert.ok(proof?.certificate.length && proof.hash_tree.length);
  const [tip] = proof.tips;
  assert.equal(tip.chain, 0);
  assert.equal(tip.tip.tag, 'Tip');
  assert.equal(tip.tip.value.index, index);
  assert.equal(tip.tip.value.hash.length, 32);
}

export async function seed(ctx) {
  const { baseline, call, callAs } = ctx;
  const codec = codecs(baseline);
  const first = makeNotice(1);
  await assert.rejects(callAs(visitor, baseline, 'publish', first), /controller required/);
  assert.equal((await call(baseline, 'publish', { ...first, reason: 'X'.repeat(513) }))
    .err.value.tag, 'InvalidNotice');
  assert.equal((await call(baseline, 'history_page', 0n, 9)).err.tag, 'InvalidPageSize');
  const records = [];
  for (let number = 1; number <= 9; number++) {
    records.push(await publish(call, baseline, codec, makeNotice(number)));
  }
  assert.equal((await call(baseline, 'publish', first)).err.value.tag, 'NumberAlreadyUsed');
  const blocks = await readHistory(ctx, baseline, records);
  await assertTip(ctx, baseline, 8n);
  const paused = await call(baseline, 'set_dispatch_paused', true);
  assert.equal(paused.paused, true);
  assert.equal(paused.pending_call_callbacks, 0n);
  assert.equal(paused.pending_timer_callbacks, 0);
  return { records, blocks };
}

export async function verify(ctx) {
  const { baseline, current, call, state } = ctx;
  const original = codecs(baseline);
  const updated = codecs(current);
  assert.equal(await call(current, 'last_notice'), BigInt(state.records.length));
  assert.deepEqual(await readHistory(ctx, baseline, state.records), state.blocks);
  assert.deepEqual(await readHistory(ctx, current, state.records), state.blocks);

  const first = makeNotice(state.records.length + 1);
  if (updated.detour) first.detour = { some: 'Follow Highway 12' };
  state.records.push(await publish(call, current, updated, first));
  for (let number = Number(first.number) + 1; number <= capacity; number++) {
    state.records.push(await publish(call, baseline, original, makeNotice(number)));
  }
  const refusal = await call(baseline, 'publish', makeNotice(capacity + 1));
  assert.equal(refusal.err.value.tag, 'StorageFull');
  assert.equal(await call(current, 'last_notice'), BigInt(capacity));
  const blocks = await readHistory(ctx, baseline, state.records);
  assert.deepEqual(await readHistory(ctx, current, state.records), blocks);
  assert.deepEqual(blocks.slice(0, state.blocks.length), state.blocks);
  await assertTip(ctx, current, BigInt(capacity - 1));
  return `Retained 9 original notices, checked ${capacity} records through both clients, and published the final tip`;
}
