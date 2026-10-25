# Compact values with pooled results: source review

The source composition has no identified integration blocker. It has **not been
built or executed**; the compact candidate's isolated gates and the selected
result pool's qualification remain separate evidence. Main is unchanged.

Base is selected `8b239b71`. Commit `bb14d889` applies the eight production files
from approved compact `67a13bc8` plus backing-offset fix `8f88568c`, preserving
the selected result pool. Commit `af0a4127` updates seven active consumers.
Canonical design documentation is deferred until runtime selection.

The [source receipt](compact-result-pool-composition-2026-10-19.json) establishes:

- All five Store/derive production files are byte-identical to approved `8f`.
- Takt's engine, memory and migration files are byte-identical to selected `8b`
  after only thirteen mechanical removals of Data/Error threshold arguments.
- `Node.results` remains `Option<NativeMap<u32,StoredOutcome<D,E>>>`; direct
  result publication, ordered join/error selection and two-phase migration
  lowering/publication remain unchanged. No result Cell is reintroduced.
- A balanced-generic scan of all 4,620 tracked Rust files finds no remaining
  removed threshold argument. The pre-pool compact inventory omitted the newer
  standalone `join-result-slots` probe; its two uses are updated here. The six
  other consumer files match the approved candidate's edits.
- No global Node map, writer-zeroing, e210, TinyVec, Reactor-body, new counter,
  projection API or compatibility reader is included.

The approved wrapper still uses trusted unaligned native I/O, full selected
owning visitors and ordinary Cell fallback for large slots. Concrete generated
slots choose exact buffers; generic/custom slots keep the conservative buffer.
The error policy changes from a separate 64-byte threshold to the same 384-byte
policy as Data. Physical ABI2 records the selected representation, and old ABI1
images are rejected rather than interpreted through a legacy path. These are
the approved candidate's properties, not new qualification of this composition.

One composition effect merits measurement. The existing calibrated source model
gives the following outcome widths with four-byte Errors and concrete workflow
Progress types. A private pool has 3,968 usable bytes and rounds stride to eight.

| Progress native bytes | Outcome old→compact | Compact stride / capacity | Twelve results: old→compact slab reserve |
| --- | ---: | ---: | ---: |
| 264 | 392→268 | 272 / 14 | 8,192→4,096 B |
| 304 | 392→308 | 312 / 12 | 8,192→4,096 B |
| 320 (Fanout) | 392→324 | 328 / 12 | 8,192→4,096 B |

This is **source-derived layout arithmetic**, not a compiled layout, allocation
trace or performance result. The result-pool handle's physical width is unchanged
by replacing Cell values with NativeMap values, so the prior model's head-field
layout remains applicable. The compact candidate's isolated baseline used
separate result Cells and therefore did not measure this pooled-outcome slab
threshold. Actual composed head sizes, ownership/large-value behavior, partial
join KEEP, exact work and whole IC costs still need the selected build/gates.

Source preparation used `git apply --3way`, exact Git-blob comparisons and the
generic-use scan; it invoked no Cargo command or native/IC executable. Evidence
is the source identity, hashes, arithmetic and decision, without a new build
packet or duplicated isolated qualification artifacts.
