# Compiled retained field access: isolated experiment

This experiment asks what remains when a retained object's field layout is a
compiled contract instead of a generic encoded resource. It is an architectural
lower bound, **not a replacement Store**. Production code is unchanged.

`Heap` owns one exclusively borrowed range. Its opaque cell/sequence identities
contain a slot and allocation generation. Public admission checks slot bounds,
generation, kind and the probe's fixed owner. An admitted view borrows the heap,
preventing retirement, replacement or another mutable view while its address is
cached. The view then reads/writes fields at constant offsets. Every persisted
word is explicitly little endian; no Rust `String`, `Vec`, pointer, discriminant
or vtable is the storage ABI. Volatile loads/stores deliberately prevent repeated
scalar operations disappearing from this benchmark.

The cell value sits beside its authority header in one 64-byte record. A future
generator could emit this field access behind the current service API. There is
no reason for application code to receive raw addresses or know these offsets.
The sequence uses private doubly linked chunks of 32 `u64` values with a reusable
free list. It has endpoint operations only. The current Deque control also uses
32-value chunks, but supports indexed access using a radix directory and uses
per-slot encoded lengths. **The sequence results change representation and
functionality as well as access machinery; they are not an unchanged-algorithm
speedup.** The direct-store experiment provides that separate control.

## What is measured

The same Wasm artifact selects current Store or typed layout at installation.
Both use the same raw retained memory base (16 MiB), production transient
allocator and fixed compiler profile. Current Store stays open across calls;
this excludes HostedStore reopen overhead. There is no stable backend here.

Each trial creates a fresh canister, initializes a scalar with 7, and populates
10,017 sequence values in separate 512-item update messages. It then takes a
snapshot. Every measured case restores that snapshot. A case performs two timed
passes within one message. The first has no explicit collection warmup after
snapshot restoration; request/engine setup has already touched runtime memory.
The second repeats after the first. `performance_counter(0)` includes admission or
Store scope and collection loops, excluding raw request parsing, engine lookup,
reply construction and final message accounting. These are update calls, not
queries. Three trials use the exact PocketIC 16 binary used by the main benches.

Cases use 1, 32 and 1,024 operations: scalar read, same-value overwrite, sequence
back, sequence append, and pop-then-restore. For scalar access, typed variants
measure both one admission per scope and one admission per operation. Sequence
variants admit once per scope. Pop/restore removes `count` values then pushes the
same values back in order; one reported operation is a pop/push pair. Starting
at 10,017 (32 × 313 + 1) ensures even the single-item case frees and reuses a tail chunk.
Both passes restore the queue; append instead extends it, so its second pass
starts at the increased length. Every returned checksum is checked by the runner.
A separate query verifies the full sequence and scalar after every measured call.
That query cannot warm the next case, which restores the populated snapshot.

`stats[0]` is each implementation's logical reserved byte range. The typed range
is fixed at 1,179,712 bytes: a 64-byte header, 1,024 object slots of 64 bytes, and
4,096 chunk slots of 272 bytes. `stats[1]` is occupied record/chunk high-water
bytes, not physical touched-page or live-object accounting. `stats[2]` is the
chunk high-water count; `stats[3]` counts actual free-list chunk reuse. Current
Store stats retain their ordinary logical/allocated bytes/block meanings and
are not identical categories. No RSS or IC physical dirty-page claim is made.

## Deliberately omitted guarantees

- One fixed heap/owner: no cross-heap namespace or cross-owner relationship check.
- A host-held state record is the entry point, but no marked persistent actor root,
  graph edge accounting, detach disposal or composed module lifetimes are built.
- No executable replacement, schema compatibility, root conversion or retained
  allocator startup qualification. The raw artifact is not upgrade-ready.
- No general codecs, variable-size fields, external values or references.
- Endpoint-only sequence; no random indexed access, front removal or radix index.
- Fixed pool capacities, no resizing/compaction/general allocator.
- Private links trust this exact initialized representation; there is no generic
  persisted-byte validator. Unsafe host construction requires that contract.
- No stable representation, mixed-placement references or storage migration.

These omitted costs must be restored and measured before proposing production
adoption. The experiment does retain real scalar generation checks and chunk
reuse; it does not claim a leak-only bump allocator is a complete fast solution.
`initialize` is unsafe and install-only: no existing handles may survive it.

## Reproduction and evidence

Run `bash research/experiments/next/typed-access/run.sh` from the repository.
All output and temporary files stay in this experiment. `artifacts/probe.wasm`,
`results.json`, source/lock hashes, compiler output and exact flags form the
measurement evidence. Native tests check stale handles after same-slot reuse,
forged public bounds and kind, scoped scalar access, and twenty complete
10,001-element drain/refill cycles with exact contents and bounded pool growth.
An independent reviewer inspected the safe scope borrowing and the runner.

A single exclusive mutable view is sufficient for this prototype's operation
loops. Production service composition would need shared scope capabilities with
short field operations/guards, or equivalent reborrowing; the benchmark does not
establish that integration's performance.

## IC results

All 108 cases passed in three trials; every repeated case had identical instruction counters. There are also 120 build-message observations. Each table entry is the median total instructions for the whole indicated batch; warm means the separately timed second pass in that same update.

| Case | Batch | Current first | Typed first | First ratio | Current repeat | Typed repeat | Repeat ratio |
|---|---:|---:|---:|---:|---:|---:|---:|
| cell_read | 1 | 85,020 | 80,333 | 1.06× | 5,020 | 333 | 15.08× |
| cell_read | 32 | 112,052 | 80,555 | 1.39× | 32,052 | 555 | 57.75× |
| cell_read | 1,024 | 977,076 | 87,871 | 11.12× | 897,076 | 7,871 | 113.97× |
| cell_overwrite | 1 | 165,024 | 160,336 | 1.03× | 5,024 | 336 | 14.95× |
| cell_overwrite | 32 | 223,025 | 160,704 | 1.39× | 63,025 | 704 | 89.52× |
| cell_overwrite | 1,024 | 2,079,057 | 172,608 | 12.04× | 1,919,057 | 12,608 | 152.21× |
| sequence_back | 1 | 168,213 | 160,351 | 1.05× | 8,213 | 351 | 23.40× |
| sequence_back | 32 | 257,524 | 161,405 | 1.60× | 97,524 | 1,405 | 69.41× |
| sequence_back | 1,024 | 3,115,476 | 195,133 | 15.97× | 2,955,476 | 35,133 | 84.12× |
| sequence_append | 1 | 330,805 | 320,398 | 1.03× | 10,805 | 398 | 27.15× |
| sequence_append | 32 | 646,626 | 323,245 | 2.00× | 242,906 | 3,245 | 74.86× |
| sequence_append | 1,024 | 10,451,228 | 414,261 | 25.23× | 9,969,984 | 94,261 | 105.77× |
| sequence_pop_restore | 1 | 336,074 | 320,655 | 1.05× | 16,074 | 655 | 24.54× |
| sequence_pop_restore | 32 | 850,604 | 326,421 | 2.61× | 450,604 | 6,421 | 70.18× |
| sequence_pop_restore | 1,024 | 17,056,956 | 515,614 | 33.08× | 16,576,956 | 195,614 | 84.74× |

Typed scalar admission modes:

| Case | Batch | Once/scope first | Per-operation first | Once/scope repeat | Per-operation repeat |
|---|---:|---:|---:|---:|---:|
| cell_read | 1 | 80,333 | 80,323 | 333 | 323 |
| cell_read | 32 | 80,555 | 81,811 | 555 | 1,811 |
| cell_read | 1,024 | 87,871 | 129,427 | 7,871 | 49,427 |
| cell_overwrite | 1 | 160,336 | 160,321 | 336 | 321 |
| cell_overwrite | 32 | 160,704 | 161,933 | 704 | 1,933 |
| cell_overwrite | 1,024 | 172,608 | 213,517 | 12,608 | 53,517 |

Building the 10,017-element sequence across 20 separate update messages used **100,364,807 current instructions versus 7,455,139 typed instructions (13.46×)**. This is the endpoint-only sequence lower bound with less functionality, not a shared-layer speedup claim.

- Pop/restore batch 1: 314 high-water chunk slots; 2 free-list reuses across its two timed passes.
- Pop/restore batch 32: 314 high-water chunk slots; 2 free-list reuses across its two timed passes.
- Pop/restore batch 1,024: 314 high-water chunk slots; 64 free-list reuses across its two timed passes.

The scalar result is the strongest isolated finding: admission and direct field access are dramatically cheaper in warm batches, while a single cold scalar access gains little because the IC region charge dominates. The same observation argues against promising a universal 100× application improvement. Dense placement and first-touch behavior must be evaluated alongside instruction reduction.

The experiments support generated fixed-layout retained fields as a serious design candidate. They do not establish the eventual cost after adding root-owned graph barriers, safe module composition, variable-sized values, upgrades and stable placement.
