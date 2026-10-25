# AppendLog prefix-prune placement diagnostic

16 October 2026. Read-only investigation of the frozen production implementation;
no production source changes. The harness is native and measures backing address
requests, **not IC faults, instruction charges or complete message execution**.

The actual PocketIC cohort reports a retained 10,000-entry log's 32-entry prune
increasing from 307,126 to 364,848 body instructions (+18.79%). Its inner interval
increases from 210,268 to 268,352. All three trials agree exactly. This isolated
regression accompanies improvements at 100 and 100,000 entries and all measured
stable prefix-prune sizes.

## What the trace establishes

The diagnostic constructs the same one-root / one-log graph, uses the same
512-entry build messages, reopens Store between messages, and executes pruning
through `Actor::update`. The log contains u64 values. The previous source is the
qualified format-6 archive; current code is the frozen typed production source.
The retained adapter adds the actual platform's 16 MiB + 64-byte base when
reporting physical offsets. Native VecMemory supplies bytes; it does not model
IC page mapping. Phase 1 is opening and entering the root scope, phase 2 is
`prune_before(32, 32)`, and phase 3 is scope completion.

All six before/after allocation-block and allocation-byte counts exactly match
the corresponding actual IC benchmark observations. Both implementations free
one head chunk; radix shape, number of logical values removed and result remain
unchanged.

| Population | Version | Phase-2 reads / bytes | Writes / bytes | Additional retained read regions beyond 256 | Additional write regions beyond 256 |
|---:|---|---:|---:|---|---|
| 100 | Previous | 22 / 1,488 | 15 / 546 | none | none |
| 100 | Typed | 16 / 885 | 16 / 514 | none | none |
| 10,000 | Previous | 26 / 2,113 | 15 / 546 | 257 | none |
| 10,000 | Typed | 18 / 1,149 | 16 / 514 | none | 259 |
| 100,000 | Previous | 29 / 2,226 | 16 / 554 | 257, 265 | 307 |
| 100,000 | Typed | 19 / 1,157 | 15 / 506 | 261 | none |

Region numbers divide physical offsets by 65,536. These are unions of requested
byte ranges, not observed physical mappings. The prefix touches retained region
256 and the stable anchor; the table isolates the additional retained regions.

The new 10k trace's extra write is **eight bytes at retained Store offset
`0x34648` (physical `0x1034688`, region 259)**. `free_push_in` writes the old free
list head's `prev` pointer at `head + 72`. Compact u64 chunks request 272 payload
bytes instead of 544, changing their allocator class from 1,024 to 512 bytes.
At this exact population the 512-byte free list already has a remote head;
returning the first chunk updates that head. The old 1,024-byte class has no
corresponding remote-head write. Instead its radix traversal reads region 257.

The typed 100k prune reads region 261 and has no remote free-head write. Its
inner interval is 188,595 instructions: 79,757 less than typed 10k despite the
larger population. This behavior supports an allocation-placement explanation
rather than additional per-entry pruning work.

## Interpretation and next work

The separate actual IC region probe observed an 80k read charge and a 160k
first-write charge per involved retained 64-KiB region in its controlled fixture.
Applying that cost pattern to the trace **suggests** that exchanging one remote
read for one remote write adds roughly 80k instructions, while the new path saves
about 22k other instructions. The diagnostic does not directly observe page
mapping in the actual benchmark, so this is a supported inference, not a measured
instruction attribution.

Do not undo compact slots or pad chunks to make this one population win. Compact
slots halve the allocation footprint and improve other sizes. The appropriate
shared-layer follow-up is a slab / centrally located free-bitmap design that
avoids touching an unrelated free block merely to release one small object.
Repeated raw header validation during private free is also redundant CPU work,
but removing it alone would not remove the identified remote write. No small
production patch is justified by this diagnostic. Deferring frees outside the
measured interval would hide work and is not a solution.

## Reproduction and evidence

Source: `main.rs`; separate `before/` and `current/` Cargo manifests and locks.
`frozen/` is diagnostic source extracted from the recorded prior archive, not a
supported compatibility implementation. `*-100.csv`, `*-10000.csv` and
`*-100000.csv` contain every requested backing range. `summary.json` contains
machine-readable aggregates and the corresponding actual benchmark counters.
`*-summary.txt` are human-readable stdout. `manifest.json` pins diagnostic files,
prior archive and the production Rust sources read by this run.

```sh
source ver1/tools/env.sh
cargo run --release --manifest-path research/artifacts/2026-10-16-typed-rooted-production/prune-diagnostic/current/Cargo.toml -- current research/artifacts/2026-10-16-typed-rooted-production/prune-diagnostic
cargo run --release --manifest-path research/artifacts/2026-10-16-typed-rooted-production/prune-diagnostic/before/Cargo.toml -- before research/artifacts/2026-10-16-typed-rooted-production/prune-diagnostic
```
