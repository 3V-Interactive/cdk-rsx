// Scenario for cdk-rsx upgrade rehearse. Each comparison starts from genesis.
import assert from 'node:assert/strict';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {callGenerated} from '../generated-artifact.mjs';
import {blockHeaderSchema, hashV3Block, verifyTipCertificate, wireHeaderEncoder} from '../rechain-verification.mjs';

const guest = Principal.anonymous();
const pageSize = 8;
const capacity = 64;

function notice(i) {
  // Distinguish the serial from the count and the zero-based block ID.
  return {
    number: i === 1 ? 4n : BigInt(2 * i + 1),
    zone: BigInt(i % 2 + 1),
    road: i === 8 ? 'é'.repeat(48) : `County Road ${i}`,
    reason: i === 8 ? 'X'.repeat(512) : 'Drainage repair',
  };
}

function checkProjection(actual, records, compact) {
  assert.equal(actual.last, records.at(-1)?.number ?? 0n);
  assert.equal(actual.count, BigInt(records.length));
  assert.equal(actual.compact, compact);
  const rows = records.map(({number, road, zone}) => [number, road, zone]);
  const roads = records.map(({road, number}) => [road, number])
    .sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const zones = records.map(({zone, number}) => [zone, number])
    .sort(([a, i], [b, j]) => Number(a - b || i - j));
  assert.deepEqual(actual.index.rows, rows);
  assert.deepEqual(actual.index.roads, roads);
  assert.deepEqual(actual.index.zones, zones);
}

function payloadCodec(image) {
  // The default public record is the single publish argument, framed as a payload.
  const {request} = image.descriptor.methods.find(method => method.name === 'publish');
  return image.createPayloadCodec({
    schema: request,
    bytes: 1024, nodes: 4096, depth: 8,
  }, image.descriptor.types);
}

async function history(ctx, image, records) {
  const codec = payloadCodec(image);
  const header = wireHeaderEncoder(blockHeaderSchema(image.descriptor), image.descriptor.types, image.createPayloadCodec);
  const blocks = [];
  let tip = null;
  do {
    const {ok: page} = await ctx.callAs(guest, image, 'get_blocks', BigInt(blocks.length), pageSize);
    assert.equal(page.chain, 0);
    assert.equal(page.log_length, BigInt(records.length));
    assert.equal(page.blocks.length, Math.min(pageSize, records.length - blocks.length));
    for (const {id, block} of page.blocks) {
      const {context} = block.header;
      assert.equal(id, BigInt(blocks.length));
      assert.equal(context.index, id);
      assert.equal(context.chain, page.chain);
      assert.deepEqual(Uint8Array.from(context.source), ctx.canisterId.toUint8Array());
      assert.deepEqual(context.phash === null ? null : Uint8Array.from(context.phash.some), tip);
      assert.equal(block.disclosure.tag, 'Original');
      const [action] = codec.decode(block.disclosure.value.payload);
      assert.equal(action.reason, records[blocks.length].reason, `original reason at block ${id}: ${action.reason}`);
      assert.deepEqual(block.disclosure.value.payload, codec.encode([records[blocks.length]]));
      tip = hashV3Block(block, header);
      blocks.push(block);
    }
  } while (blocks.length < records.length);
  return {blocks, tip};
}

async function certified(ctx, image, history) {
  await ctx.pic.advanceTime(1001);
  for (let i = 0; i < 6; i++) await ctx.pic.tick();
  const proof = (await ctx.callAs(guest, image, 'certified_tip')).ok.some;
  await verifyTipCertificate(ctx.pic, ctx.canisterId, proof);
  assert.equal(proof.tips.length, 1);
  const [{chain, tip}] = proof.tips;
  assert.equal(chain, 0);
  assert.equal(tip.tag, 'Tip');
  assert.equal(tip.value.index, BigInt(history.blocks.length - 1));
  assert.deepEqual(Uint8Array.from(tip.value.hash), history.tip);
}

async function fresh({pic, sender, baseline: image, canisterId: source}) {
  const canisterId = await pic.createCanister({sender, controllers: [sender], cycles: 100_000_000_000_000n});
  assert.notEqual(canisterId.toText(), source.toText());
  await pic.installCode({sender, canisterId, wasm: image.wasm, arg: image.constructor.encode([null])});
  // The IC management call uses Candid. Every application call uses generated Wire.
  const reply = await pic.client.updateCall({
    canisterId: Principal.managementCanister(), effectivePrincipal: {canisterId}, sender,
    method: 'canister_status',
    payload: new Uint8Array(IDL.encode([IDL.Record({canister_id: IDL.Principal})], [{canister_id: canisterId}])),
  });
  const [status] = IDL.decode([IDL.Record({module_hash: IDL.Opt(IDL.Vec(IDL.Nat8))})], reply.body);
  assert.equal(Buffer.from(status.module_hash[0]).toString('hex'), image.wasmSha256);
  const callAs = (actor, image, name, ...args) => callGenerated(pic, canisterId, actor, image.wire[name], args);
  checkProjection(await callAs(guest, image, 'snapshot'), [], false);
  return {pic, canisterId, sender, baseline: image, callAs, call: (...args) => callAs(sender, ...args)};
}

async function replay(ctx, blocks, records) {
  const replayed = await fresh(ctx);
  const {callAs, sender, baseline: image} = replayed;
  const codec = payloadCodec(image);
  for (const [i, block] of blocks.entries()) {
    // All replay inputs come from the original disclosure, never the expected rows.
    const [action] = codec.decode(block.disclosure.value.payload);
    assert.deepEqual(await callAs(sender, image, 'publish', action), {ok: BigInt(i)});
    checkProjection(await callAs(guest, image, 'snapshot'), records.slice(0, i + 1), false);
  }
  // The replayed chain has a different source identity but the same ordered payloads.
  await certified(replayed, image, await history(replayed, image, records));
}

function checkPair({listeners, outcome}, expectedListeners, expectedOutcome) {
  assert.deepEqual(listeners, expectedListeners);
  assert.deepEqual(outcome, expectedOutcome);
}

// Run the same command sequence on two installations that differ in their
// unlogged setting. Use literal expected actions, including the reason which
// appears only in the payload. No expected value comes from a canister reply.
async function pairs(ctx, records, compact) {
  const {baseline: image, call, callAs} = ctx;
  let log = await history(ctx, image, records);
  const check = async (...committed) => {
    records.push(...committed);
    checkProjection(await callAs(guest, image, 'snapshot'), records, compact);
    const next = await history(ctx, image, records);
    assert.deepEqual(next.blocks.slice(0, log.blocks.length), log.blocks);
    await certified(ctx, image, next);
    log = next;
  };
  const pair = (...args) => call(image, 'publish_pair', ...args);
  const conflict = {err: {tag: 'App', value: {tag: 'RoadInUse', value: null}}};
  await check();
  checkPair(await pair('County Road 1', 'Oak', false), [], conflict);
  await check();
  // Both actions reached their listeners, but neither effect survives the trap.
  await assert.rejects(pair('Oak', 'Elm', true), /injected second listener fault/);
  await check();
  checkPair(await pair('Oak', 'Elm', false), [[1n, 6n, 2n], [2n, 8n, 3n]], {ok: 2n});
  await check(
    {number: 6n, zone: 2n, road: 'Oak', reason: 'Detour after 4, prior count 1'},
    {number: 8n, zone: 1n, road: 'Elm', reason: 'Detour after 6, prior count 2'},
  );
  // Ashroot sees the unique index inserted by the first dispatch in this turn.
  checkPair(await pair('Birch', 'Birch', false), [[3n, 10n, 4n]], conflict);
  await check({number: 10n, zone: 2n, road: 'Birch', reason: 'Detour after 8, prior count 3'});

  // Observe the server trap before any client decoder can run. Both updates
  // submit the same two roads and differ only in the generated reply's length.
  const probe = image.wire.probe_pair_reply;
  const invoke = extra => ctx.pic.updateCall({
    canisterId: ctx.canisterId, sender: ctx.sender,
    method: probe.methodName, arg: probe.encodeRequest([extra]),
  });
  const method = image.descriptor.methods.find(row => row.name === 'probe_pair_reply');
  assert.equal(method.responseBytes, 16);
  await assert.rejects(invoke(true), /Wire reply rejected/);
  await check();
  const bytes = await invoke(false);
  assert.equal(bytes.length, method.responseBytes);
  assert.equal(probe.decodeResponse(bytes), 'x'.repeat(14));
  await check(
    {number: 12n, zone: 1n, road: 'Front Street', reason: 'Detour after 10, prior count 4'},
    {number: 14n, zone: 2n, road: 'Lake Road', reason: 'Detour after 12, prior count 5'},
  );
}

async function append(ctx, image, records, until) {
  while (records.length < until) {
    const next = notice(records.length + 1);
    assert.deepEqual(await ctx.call(image, 'publish', next), {ok: BigInt(records.length)});
    records.push(next);
  }
}

export async function seed(ctx) {
  const {baseline, call, callAs} = ctx;
  const records = [];
  const snapshot = () => callAs(guest, baseline, 'snapshot');
  checkProjection(await snapshot(), [], false);
  const twin = await fresh(ctx);
  const other = [];
  await append(twin, baseline, other, 1);
  await pairs(twin, other, false);
  await assert.rejects(callAs(guest, baseline, 'publish', notice(1)), /controller required/);
  await assert.rejects(callAs(guest, baseline, 'publish_pair', 'Oak', 'Elm', false), /controller required/);
  await assert.rejects(callAs(guest, baseline, 'probe_pair_reply', false), /controller required/);
  await assert.rejects(callAs(guest, baseline, 'set_compact', true), /controller required/);
  assert.equal((await call(baseline, 'get_blocks', 0n, 9)).err.tag, 'InvalidPageSize');
  await append(ctx, baseline, records, 1);
  const initial = await history(ctx, baseline, records);
  await call(baseline, 'set_compact', true);
  const before = await snapshot();
  checkProjection(before, records, true);
  const next = notice(2);
  const unchanged = async () => {
    assert.deepEqual(await snapshot(), before);
    assert.deepEqual(await history(ctx, baseline, records), initial);
  };
  await unchanged();
  for (const [action, reason] of [
    [records[0], 'NumberAlreadyUsed'],
    [{...next, number: 0n}, 'InvalidNotice'],
    [{...next, road: '  '}, 'InvalidNotice'],
    [{...next, road: 'é'.repeat(48) + '!'}, 'InvalidNotice'],
    [{...next, reason: '  '}, 'InvalidNotice'],
    [{...next, reason: 'X'.repeat(513)}, 'InvalidNotice'],
    [{...next, road: records[0].road}, 'RoadInUse'],
    [{...next, zone: 3n}, 'UnknownZone'],
    [{...next, zone: 3n, road: records[0].road}, 'UnknownZone'],
  ]) {
    const {err} = await call(baseline, 'publish', action);
    assert.equal(err.tag, 'App');
    assert.equal(err.value.tag, reason);
    await unchanged();
  }
  // The listener runs after the complete parent/child tree has committed.
  await assert.rejects(call(baseline, 'inject_trap', next), /injected post-commit fault/);
  await unchanged();
  await pairs(ctx, records, true);
  await append(ctx, baseline, records, 9);
  checkProjection(await snapshot(), records, true);
  const log = await history(ctx, baseline, records);
  await certified(ctx, baseline, log);
  await replay(ctx, log.blocks, records);
  const paused = await call(baseline, 'set_dispatch_paused', true);
  assert.equal(paused.paused, true);
  assert.equal(paused.pending_call_callbacks, 0n);
  assert.equal(paused.pending_timer_callbacks, 0);
  assert.equal(await call(baseline, 'paused'), true);
  return {records, log};
}

export async function verify(ctx) {
  const {baseline, current, call, state: {records, log}} = ctx;
  assert.equal(await call(baseline, 'paused'), false);
  checkProjection(await call(baseline, 'snapshot'), records, true);
  assert.deepEqual(await history(ctx, current, records), log);
  await certified(ctx, current, log);
  await append(ctx, baseline, records, 10);
  await append(ctx, current, records, capacity - 1);
  checkPair(await call(current, 'publish_pair', 'Hill', 'Vine', false), [[63n, 129n, 64n]],
    {err: {tag: 'Rechain', value: {tag: 'StorageFull', value: null}}});
  records.push({number: 129n, zone: 2n, road: 'Hill', reason: 'Detour after 127, prior count 63'});
  const full = await call(current, 'snapshot');
  checkProjection(full, records, true);
  const final = await history(ctx, current, records);
  assert.deepEqual(final.blocks.slice(0, log.blocks.length), log.blocks);
  const {err} = await call(baseline, 'publish', notice(capacity + 1));
  assert.equal(err.tag, 'Rechain');
  assert.equal(err.value.tag, 'StorageFull');
  assert.deepEqual(await call(baseline, 'snapshot'), full);
  assert.deepEqual(await history(ctx, baseline, records), final);
  // An unlogged owner transition is still available at the log limit.
  await call(current, 'set_compact', false);
  checkProjection(await call(baseline, 'snapshot'), records, false);
  assert.deepEqual(await history(ctx, current, records), final);
  await certified(ctx, current, final);
  return 'Checked two logged dispatches across listener and Wire traps, typed refusals, preference changes, replay and populated KEEP';
}
