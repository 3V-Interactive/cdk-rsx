import assert from 'node:assert/strict';

// This endpoint exists only in diagnostic Wasms. Ordinary runs issue no probes.
export async function instructionProfiles(pic, cells) {
  const available = cells.map(cell => typeof cell.actor.instruction_profile === 'function');
  if (available.every(value => !value)) return null;
  assert.ok(available.every(Boolean), 'Do not mix profiled and ordinary artifacts');
  const before = await pic.getTime();
  const rows = await Promise.all(cells.map(async cell => ({
    canister: cell.canisterId.toText(), snapshot: await cell.actor.instruction_profile(),
  })));
  assert.equal(await pic.getTime(), before, 'Profile queries must not advance rounds');
  assert.ok(rows.every(row => row.snapshot.enabled), 'Profile endpoint must expose enabled probes');
  return rows;
}

const name = variant => {assert.equal(typeof variant.tag, 'string'); return variant.tag;};
const difference = (before, after) => {
  const count = after.count - before.count;
  const instructions = after.instructions - before.instructions;
  assert.ok(count >= 0n && instructions >= 0n, 'Profile counters must not reset during a run');
  return {count, instructions, mean: count ? Number(instructions) / Number(count) : null};
};

export function profileDelta(before, after) {
  if (before === null && after === null) return null;
  assert.ok(before && after && before.length === after.length);
  return {
    scope: 'Diagnostic body and root-scope attribution only, with probe overhead. Nested phases and operations overlap: do not sum them as whole-message or workload instructions. Excludes uninstrumented endpoint decoding/reply, callbacks and runtime work. Raw maximum counters cover runtime lifetime, not only this interval.',
    before, after,
    rows: after.map((row, i) => {
      assert.equal(row.canister, before[i].canister);
      const old = before[i].snapshot;
      return {
        canister: row.canister,
        operations: row.snapshot.operations.map(([operation, boundary], j) => {
          assert.equal(name(operation), name(old.operations[j][0]));
          return {operation: name(operation), ...Object.fromEntries(['entry', 'body', 'exit']
            .map(part => [part, difference(old.operations[j][1][part], boundary[part])]))};
        }),
        phases: row.snapshot.phases.map(([phase, counter], j) => {
          assert.equal(name(phase), name(old.phases[j][0]));
          return {phase: name(phase), ...difference(old.phases[j][1], counter)};
        }),
      };
    }),
  };
}
