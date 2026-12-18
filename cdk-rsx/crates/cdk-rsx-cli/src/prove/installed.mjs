// The CLI appends the checked JSON scenario and schedule to this module.
// Only this driver calls PocketIC. The application supplies Wire field mappings.
import assert from 'node:assert/strict';
import {writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {Principal} from '@icp-sdk/core/principal';

const actors = {
  primary: Principal.selfAuthenticating(Uint8Array.of(11)),
  alternate: Principal.selfAuthenticating(Uint8Array.of(22)),
  guest: Principal.anonymous(),
};
const stringify = value => JSON.stringify(value, (_, v) =>
  typeof v === 'bigint' ? v.toString() : v instanceof Uint8Array ? Array.from(v) : v);
const hash = value => createHash('sha256').update(value).digest('hex');

function expand(template, values) {
  if (typeof template === 'string' && template.startsWith('$')) {
    assert(Object.hasOwn(values, template), 'unknown Wire placeholder ' + template);
    return values[template];
  }
  if (Array.isArray(template)) return template.map(t => expand(t, values));
  if (template && typeof template === 'object') {
    return Object.fromEntries(Object.entries(template).map(([k, t]) => [k, expand(t, values)]));
  }
  return template;
}

export function args(ctx) {
  if (spec.kind === 'owner') {
    actors.controller = ctx.sender;
    const values = wireValue(spec.args ?? [null]);
    const codec = ctx.image.constructor;
    assert.deepEqual(observed(codec.decode(codec.encode(values))), observed(values), 'lossy constructor arguments');
    return values;
  }
  return expand(spec.args ?? [null], {
    $primary: actors.primary.toUint8Array(), $alternate: actors.alternate.toUint8Array(),
  });
}

function client({baseline, callAs}, mode) {
  return (role, method, ...values) => {
    const wire = baseline.wire[method];
    assert.equal(wire?.mode, mode, 'expected ' + mode + ' method ' + method);
    return callAs(actors[role], baseline, method, ...values);
  };
}

// Read every block, including unexpected appends, at each checkpoint.
async function history(query, canisterId, method, {chain, fixedPage} = {}) {
  const blocks = [];
  let length;
  do {
    const {ok: page} = await query('guest', method, BigInt(blocks.length), ...fixedPage ? [] : [8]);
    chain ??= page.chain;
    assert.equal(page.chain, chain);
    length ??= page.log_length;
    assert(length <= 64n && page.log_length === length);
    assert.equal(page.blocks.length, Math.min(8, Number(length) - blocks.length));
    for (const {id, block} of page.blocks) {
      assert.equal(id, BigInt(blocks.length));
      assert.equal(block.header.context.index, id);
      assert.equal(block.header.context.chain, chain);
      assert.deepEqual(Uint8Array.from(block.header.context.source), canisterId.toUint8Array());
      assert.equal(block.disclosure.tag, 'Original');
      const payload = block.disclosure.value.payload;
      blocks.push({digest: hash(stringify(block)), payload: Buffer.from(payload).toString('hex')});
    }
  } while (BigInt(blocks.length) < length);
  return blocks;
}

async function ledger(ctx, log) {
  const {baseline, canisterId} = ctx;
  const query = client(ctx, 'query'), update = client(ctx, 'update');
  const keys = spec.keys.map(BigInt);
  const event = baseline.createPayloadCodec({
    schema: {k: 'extension-tuple', items: [{k: 'ref', name: spec.eventType}], extensions: []},
    bytes: 65536, nodes: 65536, depth: 32,
  }, baseline.descriptor.types);
  const field = name => Object.keys(spec.event).find(key => spec.event[key] === name);
  function replay(blocks) {
    const rows = [null, null];
    for (const [i, block] of blocks.entries()) {
      const [entry] = event.decode(Uint8Array.from(Buffer.from(block.payload, 'hex')));
      const n = keys.indexOf(entry[field('$key')]);
      const op = entry[field('$operation')];
      const fields = {$index: BigInt(i), $actor: entry[field('$actor')], $value: op.value};
      if (n < 0) return {unexpectedKeyAt: i};
      if (op.tag === spec.issue.tag && !rows[n]) {
        rows[n] = {...fields, $cancellation: null};
      } else if (op.tag === spec.cancel.tag && rows[n]?.$cancellation === null) {
        rows[n].$cancellation = {some: expand(spec.cancellation, fields)};
      } else {
        return {invalidTransitionAt: i};
      }
    }
    return rows.map(row => row && {some: expand(spec.row, row)});
  }
  async function snapshot() {
    const rows = [];
    for (const key of keys) rows.push(await query('guest', spec.projection, key));
    const blocks = await history(query, canisterId, spec.history);
    return {rows, blocks};
  }

  let before = await snapshot();
  assert.deepEqual(before, {rows: [null, null], blocks: []});
  for (const [role, op, n] of schedule) {
    const key = keys[n], actor = actors[role].toUint8Array();
    const operation = expand(spec[op], {$key: key});
    const reply = await update(role, spec.submit, key, operation);
    const after = await snapshot();
    const accepted = 'ok' in reply;
    const checks = {RetainedProjection: [replay(after.blocks), after.rows]};
    const index = BigInt(before.blocks.length);
    if (accepted) {
      const expected = expand(spec.event, {$key: key, $operation: operation, $actor: actor});
      const bytes = event.encode([expected]);
      assert.deepEqual(JSON.parse(stringify(event.decode(bytes)[0])), JSON.parse(stringify(expected)));
      checks.SingleMatchingEvent = [
        {index, prefix: before.blocks, added: [Buffer.from(bytes).toString('hex')]},
        {index: reply.ok, prefix: after.blocks.slice(0, Number(index)),
          added: after.blocks.slice(Number(index)).map(b => b.payload)},
      ];
    } else {
      assert('err' in reply);
      checks.RefusalUnchanged = [before, after];
    }
    log(role, op, n, {key, method: spec.submit, operation, reply}, checks);
    before = after;
  }
}

async function deadline(ctx, log) {
  const {pic} = ctx;
  const query = client(ctx, 'query'), update = client(ctx, 'update');
  const admin = (...values) => update('controller', ...values);
  const read = (...values) => query('controller', ...values);
  const slots = spec.slots;
  const owners = async () => {
    const all = await read(spec.occupants);
    return slots.map(slot => all[slot]?.some ?? null);
  };
  const ticket = async id => (await read(spec.ticket, id)).some;
  async function pause(paused) {
    for (let i = 0; i < 40; ++i) {
      const status = await admin('set_dispatch_paused', paused);
      assert.equal(status.paused, paused);
      if (!paused || (!status.pending_call_callbacks && !status.pending_timer_callbacks)) return;
      await pic.tick();
    }
    assert.fail('callbacks did not drain in 40 ticks');
  }
  assert.deepEqual(await owners(), [null, null]);
  await pause(true);
  const {ok: a} = await update('primary', spec.reserve, slots[0]);
  const {ok: b} = await update('alternate', spec.reserve, slots[1]);
  assert(typeof a === 'bigint' && typeof b === 'bigint' && a !== b);
  const tickets = [await ticket(a), await ticket(b)];
  for (const [i, row] of tickets.entries()) {
    assert.equal(row.slot, slots[i]);
    assert.equal(row.stage.tag, 'Held');
  }
  const rejected = await update('primary', spec.reserve, slots[1]);
  log('primary', 'compete', 1, {method: spec.reserve, a, b, reply: rejected}, {
    ExclusiveReservation: [['Occupied', [a, b]], [rejected.err?.tag ?? 'accepted', await owners()]],
  });
  const early = await admin(spec.approve, a);
  const before = Math.ceil(await pic.getTime());
  assert(BigInt(before) * 1000000n + 1000000n < tickets[0].deadline_ns);
  log('controller', 'approve', 0, {method: spec.approve, id: a, before, reply: early}, {
    EarlyApproval: [[true, 'Booked', [a, b]], ['ok' in early, (await ticket(a)).stage.tag, await owners()]],
  });

  async function until(id, acceptable) {
    for (let i = 0; i < 40; ++i) {
      const state = (await read(spec.timer, id)).some;
      if (acceptable.includes(state.tag)) return state;
      await pic.tick();
    }
    assert.fail('required timer state unreachable in 40 ticks');
  }
  await pause(false);
  for (const [i, id] of [a, b].entries()) {
    const waiting = await until(id, ['Waiting']);
    assert.equal(waiting.value, tickets[i].deadline_ns, 'timer differs from retained deadline');
  }
  await pause(true);
  const due = tickets[1].deadline_ns;
  const advance = Number((due + 999999n) / 1000000n) - Math.floor(await pic.getTime()) + 1;
  assert(advance > 0 && advance < 86400000);
  await pic.advanceTime(advance);
  await pic.tick();
  const after = Math.floor(await pic.getTime());
  assert(BigInt(after) * 1000000n > due);
  assert.deepEqual(await ticket(b), tickets[1]);
  const late = await admin(spec.approve, b);
  log('controller', 'late', 1, {method: spec.approve, id: b, after, due, reply: late}, {
    DeadlineGuard: [['TooLate', tickets[1], [a, b]],
      [late.err?.tag ?? 'accepted', await ticket(b), await owners()]],
  });
  await pause(false);
  const end = [];
  for (const id of [a, b]) {
    const timer = await until(id, ['Released', 'Preserved', 'Failed']);
    end.push([timer.tag, (await ticket(id)).stage.tag]);
  }
  log('controller', 'expiry', 1, {method: spec.timer, a, b}, {
    TimeoutRelease: [[['Preserved', 'Booked'], ['Released', 'Expired'], [a, null]], [...end, await owners()]],
  });
}

export async function seed(ctx) {
  actors.controller = ctx.sender;
  // Deterministic absolute time keeps block headers and deadline queries comparable.
  await ctx.pic.setTime(4000000000000);
  await ctx.pic.tick();
  const steps = [];
  const log = (role, operation, key, request, checks) => {
    steps.push({action: [role, operation, key], actor: actors[role].toText(), request, checks});
  };
  if (spec.kind === 'owner') return owner(ctx);
  if (spec.kind === 'append-once') await ledger(ctx, log);
  else await deadline(ctx, log);
  await writeFile(process.env.CDK_RSX_OBSERVATIONS, stringify({
    wasmSha256: ctx.baseline.wasmSha256, canister: ctx.canisterId.toText(), steps,
  }), {flag: 'wx'});
}
