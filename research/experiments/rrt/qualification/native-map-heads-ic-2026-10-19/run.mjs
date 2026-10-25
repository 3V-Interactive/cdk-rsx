// Reuse the installed pic-js session, artifact installer and entry observer.
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';

const arg = (name, fallback) => process.argv.find(a => a.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const shared = resolve(arg('harness-root', '/srv/shared/code/icrustmem/rrt/bench/fourcans-rsx'));
const build = resolve(arg('build-dir', '/srv/shared/code/icrustmem/rrt/tmp/perf-round2/native-map-ic-outer'));
const results = resolve(arg('results-dir', '/srv/shared/code/icrustmem/rrt/tmp/perf-round2/native-map-ic-results'));
const selected = arg('case', 'all'); // Development smoke selector; recorded in every result.
process.env.TAKT_BUILD_DIR = build;
const require = createRequire(join(shared, 'package.json'));
const {IDL} = require('@icp-sdk/core/candid');
const {Principal} = require('@icp-sdk/core/principal');
const load = path => import(pathToFileURL(path).href);
const {session} = await load(join(shared, 'bench/session.mjs'));
const {install, owner} = await load(join(shared, 'support/harness.mjs'));

const {verifyBuild} = await load(resolve(shared, '../chat-rsx/scripts/verify-build.mjs'));
const {resources} = await load(resolve(shared, '../chat-rsx/bench/resources.mjs'));
const {manifest, filesChecked} = await verifyBuild(join(build, 'manifest.json'));
const observer = JSON.parse(await readFile(join(build, 'observer-receipt.json')));
// The unchanged shared synchronous observer replies with six separate nat64s.
async function messageCounters(pic, [cell]) {
  const time = await pic.getTime();
  const raw = await pic.queryCall({canisterId: cell.canisterId, sender: owner,
    method: 'benchmark_instruction_totals', arg: IDL.encode([], [])});
  const values = IDL.decode(Array(6).fill(IDL.Nat64), raw);
  assert.equal(await pic.getTime(), time, 'Counter query must not advance rounds');
  return values;
}
function messageDelta(before, after) {
  const total = after[0] - before[0], calls = after[1] - before[1];
  assert.ok(total >= 0n && calls >= 0n);
  assert.equal(after[4] - before[4], 0n, 'No warmup inside the measured interval');
  return {total, calls, last: after[2], before, after,
    scope: 'Complete original generated wrappers through return, plus matched observer overhead; replica-only work and trapped attempts excluded. Work and cleanup use separate intervals.'};
}
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const record = async path => {const b = await readFile(path); return {path, bytes: b.length, sha256: createHash('sha256').update(b).digest('hex')};};
await mkdir(results, {recursive: true});

// Standard management records match pinned ic-management-canister-types 0.11.0
// and PocketIC 16's existing Rust snapshot wrapper. Transport stays pic-js.
const blob = IDL.Vec(IDL.Nat8);
const take = IDL.Record({canister_id: IDL.Principal, replace_snapshot: IDL.Opt(blob), uninstall_code: IDL.Opt(IDL.Bool), sender_canister_version: IDL.Opt(IDL.Nat64)});
const snapshot = IDL.Record({id: blob, taken_at_timestamp: IDL.Nat64, total_size: IDL.Nat64});
const restore = IDL.Record({canister_id: IDL.Principal, snapshot_id: blob, sender_canister_version: IDL.Opt(IDL.Nat64)});
async function management(pic, cell, method, type, value) {
  const response = await pic.client.updateCall({canisterId: Principal.managementCanister(), sender: owner,
    effectivePrincipal: {canisterId: cell.canisterId}, method, payload: new Uint8Array(IDL.encode([type], [value]))});
  return response.body;
}
async function save(pic, cell) {
  await pic.stopCanister({canisterId: cell.canisterId, sender: owner});
  return IDL.decode([snapshot], await management(pic, cell, 'take_canister_snapshot', take,
    {canister_id: cell.canisterId, replace_snapshot: [], uninstall_code: [], sender_canister_version: []}))[0];
}
async function reset(pic, cell) {
  await pic.stopCanister({canisterId: cell.canisterId, sender: owner});
  IDL.decode([], await management(pic, cell, 'load_canister_snapshot', restore,
    {canister_id: cell.canisterId, snapshot_id: cell.snapshot.id, sender_canister_version: []}));
  await pic.startCanister({canisterId: cell.canisterId, sender: owner});
  await cell.actor.noop();
}
const pad = 0x123456789abcdef0n, mask = (1n << 64n) - 1n;
const wrap = n => n & mask;
function model(count, bytes, op) {
  const values = new Map(Array.from({length: count}, (_, k) => [k, BigInt(k)]));
  let first = 0, next = count;
  function step(offset) {
    const key = first + ((offset * 17) % (next - first));
    let value = values.get(op === 4 ? first : key);
    assert.notEqual(value, undefined);
    if (op === 1) {value++; values.set(key, value);}
    if (op === 3) {value = BigInt(next); values.set(next++, value);}
    if (op === 4) {values.delete(first++); value = BigInt(next); values.set(next++, value);}
    return {checksum: wrap(value + 2n * pad + (op === 2 ? BigInt(bytes * 17 * 3) : 0n)), len: BigInt(next - first)};
  }
  return {step, inspect: words => [BigInt(values.size), BigInt(first), BigInt(next),
    [...values.values()].reduce((sum, v) => wrap(sum + v + BigInt(bytes * 17 * 3)), 0n), BigInt(8 + words * 8 + 120)]};
}
const ops = ['head-read', 'scalar-edit', 'head-and-three-body-lifts', 'clone-and-insert', 'monotonic-key-churn'];
const rows = [], startedAt = new Date().toISOString(), started = performance.now();
for (const words of [188, 105]) for (const count of [1, 128]) for (const bytes of [0, 304]) {
  const caseName = `${words}/${count}/${bytes}`;
  if (selected !== 'all' && selected !== caseName) continue;
  const context = await session({application: [{}], processingTimeoutMs: 120_000});
  const pic = context.pic;
  try {
    const cells = [];
    for (const mode of [0, 1]) {
      const cell = await install(pic, 'reactor_cell', [], {controllers: [owner, Principal.anonymous()],
        cycles: 10_000_000_000_000n, freezingThreshold: 0n});
      cell.mode = mode;
      await cell.actor.populate(mode, words, count, bytes);
      assert.deepEqual(Array.from(await cell.actor.inspect()), model(count, bytes, 0).inspect(words));
      await cell.actor.run(5, 1, 0); // Missing replace must leave exactly the old population.
      assert.deepEqual(Array.from(await cell.actor.inspect()), model(count, bytes, 0).inspect(words));
      cell.snapshot = await save(pic, cell);
      cells.push(cell);
    }
    for (let op = 0; op < ops.length; op++) for (const calls of [1, 32]) {
      const pair = [];
      for (const cell of ((op + calls + count) % 2 ? [...cells].reverse() : cells)) {
        await reset(pic, cell); // One untimed no-op, then no probes between sequence calls.
        const before = await messageCounters(pic, [cell], observer);
        const cyclesBefore = await pic.getCyclesBalance(cell.canisterId);
        assert.ok(Number.isSafeInteger(cyclesBefore));
        const expected = model(count, bytes, op), replies = [];
        let checksum = 0n, expectedChecksum = 0n, body = 0n, scope = 0n;
        for (let call = 0; call < calls; call++) {
          const repetitions = calls === 1 ? 32 : 1;
          let local = 0n, last;
          for (let i = 0; i < repetitions; i++) {last = expected.step(call * repetitions + i); local = wrap(local + last.checksum);}
          const reply = Array.from(await cell.actor.run(op, repetitions, call * repetitions));
          assert.equal(reply[0], local); assert.equal(reply[1], last.len);
          checksum = wrap(checksum + reply[0]); expectedChecksum = wrap(expectedChecksum + local);
          body += reply[2]; scope += reply[3]; replies.push(reply);
        }
        assert.equal(checksum, expectedChecksum);
        const cyclesAfter = await pic.getCyclesBalance(cell.canisterId);
        const complete = messageDelta(before, await messageCounters(pic, [cell], observer));
        assert.equal(complete.calls, BigInt(calls));
        assert.deepEqual(Array.from(await cell.actor.inspect()), expected.inspect(words));
        const cleanupBefore = await messageCounters(pic, [cell], observer);
        const cleanupCyclesBefore = await pic.getCyclesBalance(cell.canisterId);
        const cleanupUnits = [];
        for (let n = 0; n < 1024; n++) {const units = await cell.actor.reclaim(64); cleanupUnits.push(units); if (units === 0n) break;}
        assert.equal(cleanupUnits.at(-1), 0n, 'Bounded cleanup did not drain');
        const cleanupCyclesAfter = await pic.getCyclesBalance(cell.canisterId);
        const cleanup = messageDelta(cleanupBefore, await messageCounters(pic, [cell], observer));
        assert.equal(cleanup.calls, BigInt(cleanupUnits.length));
        assert.deepEqual(Array.from(await cell.actor.inspect()), expected.inspect(words));
        const row = {case: caseName, words, slotBytes: 8 + words * 8 + 120, count, bodyBytes: bytes,
          representation: cell.mode === 0 ? 'Map<Cell<Head>>' : 'NativeMap<Head>', operation: ops[op], calls, operations: 32,
          checksum, finalState: expected.inspect(words), bodyInstructions: body, scopeInstructions: scope,
          completeInstructions: complete.total, cleanupInstructions: cleanup.total,
          completeSequenceInstructions: complete.total + cleanup.total,
          cyclesCharged: cyclesBefore - cyclesAfter, cleanupCyclesCharged: cleanupCyclesBefore - cleanupCyclesAfter,
          completeSequenceCyclesCharged: cyclesBefore - cyclesAfter + cleanupCyclesBefore - cleanupCyclesAfter,
          cleanupUnits, replies, complete, cleanup};
        pair.push(row); rows.push(row);
        await writeFile(join(results, 'progress.json'), stringify({startedAt, selected, rows}));
      }
      assert.deepEqual(pair[0].finalState, pair[1].finalState); assert.equal(pair[0].checksum, pair[1].checksum);
      console.log(JSON.stringify({case: caseName, operation: ops[op], calls, completeSequence: pair.map(r => ({mode: r.representation, instructions: String(r.completeSequenceInstructions)}))}));
    }
    for (const cell of cells) {
      await reset(pic, cell);
      const before = await messageCounters(pic, [cell], observer);
      const cyclesBefore = await pic.getCyclesBalance(cell.canisterId);
      const reply = Array.from(await cell.actor.clear());
      assert.equal(reply[0], BigInt(count));
      assert.equal(reply[1], BigInt(count * (count - 1) / 2));
      const cyclesAfter = await pic.getCyclesBalance(cell.canisterId);
      const complete = messageDelta(before, await messageCounters(pic, [cell], observer));
      assert.equal(complete.calls, 1n);
      const empty = [0n, BigInt(count), BigInt(count), 0n, BigInt(8 + words * 8 + 120)];
      assert.deepEqual(Array.from(await cell.actor.inspect()), empty);
      const cleanupBefore = await messageCounters(pic, [cell], observer);
      const cleanupCyclesBefore = await pic.getCyclesBalance(cell.canisterId), cleanupUnits = [];
      for (let n = 0; n < 1024; n++) {const units = await cell.actor.reclaim(64); cleanupUnits.push(units); if (units === 0n) break;}
      assert.equal(cleanupUnits.at(-1), 0n);
      const cleanupCyclesAfter = await pic.getCyclesBalance(cell.canisterId);
      const cleanup = messageDelta(cleanupBefore, await messageCounters(pic, [cell], observer));
      assert.equal(cleanup.calls, BigInt(cleanupUnits.length));
      assert.deepEqual(Array.from(await cell.actor.inspect()), empty);
      const row = {case: caseName, words, slotBytes: 8 + words * 8 + 120, count, bodyBytes: bytes,
        representation: cell.mode === 0 ? 'Map<Cell<Head>>' : 'NativeMap<Head>', operation: 'clear-live-owner', calls: 1, operations: count,
        checksum: reply[1], finalState: empty, bodyInstructions: reply[2], scopeInstructions: reply[3],
        completeInstructions: complete.total, cleanupInstructions: cleanup.total, completeSequenceInstructions: complete.total + cleanup.total,
        cyclesCharged: cyclesBefore - cyclesAfter, cleanupCyclesCharged: cleanupCyclesBefore - cleanupCyclesAfter,
        completeSequenceCyclesCharged: cyclesBefore - cyclesAfter + cleanupCyclesBefore - cleanupCyclesAfter,
        cleanupUnits, replies: [reply], complete, cleanup, emptyOwnerResources: await resources(pic, [cell], owner)};
      rows.push(row);
      await writeFile(join(results, 'progress.json'), stringify({startedAt, selected, rows}));
    }
  } finally {await context.shutdown();}
}
const result = {scope: 'Synthetic native-head mechanism IC screen; primary cost includes complete endpoint sequence plus bounded cleanup. Not Takt application throughput or lifecycle qualification.',
  selected, startedAt, finishedAt: new Date().toISOString(), processWallMillis: performance.now() - started,
  build: manifest, verifiedBuildFiles: filesChecked, observer,
  harness: await Promise.all([join(shared, 'bench/session.mjs'), resolve(shared, '../chat-rsx/bench/session.mjs'), join(shared, 'support/harness.mjs'),
    resolve(shared, '../chat-rsx/scripts/verify-build.mjs'), new URL(import.meta.url).pathname].map(record)), rows};
assert.equal(rows.length, selected === 'all' ? 176 : 22);
await writeFile(join(results, 'results.json'), stringify(result));
console.log(`Completed ${rows.length} paired matrix rows.`);
