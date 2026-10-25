# Native Cell payload-cache access, 19 October 2026

The first direct-read variant is rejected. It removes whole-Cell payload cache
refresh reads but slows the tested native kernel operations. A second variant
keeps the original typed-root admission and callback shape, and improves the
tested native kernel costs. Its source is frozen at `23257306`; actual IC
performance and selected combined lifecycle qualification remain pending.

## Rejected variant: existing direct-block API

Phase4 Native Cell reads use `with_retained_root`, which caches small roots and
lends an admitted retained region plus root bytes. A Cell ignores the region.
Its writes refresh any overlapping cached payload copy. The
[field-change investigation](native-cell-field-edits-2026-10-19.md) identifies
this full-head work as a simpler hypothesis to test before adding nested field
projections.

The [small patch](experiments/native-cell-direct-screen/direct-block.patch)
changes only `Cell::slot`. It reads typed metadata, checks kind/schema and retained
storage, resolves the current root and calls the existing `with_retained_block`.
The callback checks the complete native extent before reading the initialized
slot. It retains owner, Store identity, resource serial/liveness, allocation
incarnation/flags and bounds checks. Cell lowering, ReferenceChanges, writes,
coherent cache refresh, revisions, layouts and contracts remain unchanged.

This uses three existing metadata/admission calls in place of the original
combined typed-root admission. Their cost must be measured. The application and
collection author interfaces do not change.

## Matched native kernel

The [harness](experiments/native-cell-direct-screen) stores one rooted native Cell
at each tested width. Five heads are reference-free, from eight bytes through
64 KiB. Two 304/1632-byte heads keep two owning aliases to one child. The screen
tests readonly access and read/increment/set in 4000 ordinary Store scopes, with
one or 16 repetitions per scope. It reopens the Store before timing, executes one
untimed no-op write, and observes starting revision without reading the payload.
Only the kernel operation sequence is timed; root creation, checks and cleanup
are outside it. This is trusted raw-Store collection research, not an application
authoring example or generated endpoint measurement.

Five alternating control/candidate trials run each width/mode/repetition
combination in fresh processes. Native timing runs compile instrumentation out.
Separate counter runs record explicit Memory read/write operations and borrowed
extents. All 336 processes pass full counter/padding checks, duplicate alias
multiplicity and child value, exact revision increments, reopen and budget-one
reclamation to initial active-resource count with no retired remainder.

The control and candidate have identical source outside Cell read access. Builds
use the pinned compiler and both checksum/content freshness settings in one
checkout-exclusive target. The qualified builds contain the same final harness
and lock. No SDK suite, application build or actual IC run is performed here.

## Result

All 28 median native timing comparisons regress or tie. Selected ratios are
candidate/control; higher is slower:

|Native Cell|Operation|One repetition/scope|16 repetitions/scope|
|---|---|---:|---:|
|8-byte reference-free|Edit|1.004|1.137|
|8-byte reference-free|Read|1.310|1.242|
|1632-byte reference-free|Edit|1.120|1.192|
|1632-byte reference-free|Read|1.224|1.585|
|1632-byte, two owning aliases|Edit|1.079|1.216|
|1632-byte, two owning aliases|Read|1.393|1.579|
|64 KiB reference-free|Edit|1.664|1.721|
|64 KiB reference-free|Read|2.089|2.100|

The byte counters prove the intended work is removed. For 4000 single edits of
a 1632-byte value, explicit backend reads fall from 6,529,696 to 64 bytes. With 16
edits per scope, they fall from 104,449,696 to 64. These counters exclude copies
inside native slot materialization, Rust returns and compiler-generated memcpy;
they are not total memory traffic. A direct borrow still reads its native slot.

The 64 KiB case is an especially useful control: baseline already bypasses the
small-root payload cache, and explicit backend reads are 64 bytes in both
variants. Its roughly doubled read cost cannot be attributed to eliminating the
cached payload copy. Symbol inspection finds standalone native Cell getter/slot
functions in the rejected binary where the baseline inlines them. The archived
64 KiB getter reserves a 64 KiB stack frame and contains a 65,512-byte memcpy into
the return buffer. This establishes a native code-generation difference, not a
complete attribution of the timing delta.

Native host memory copies and call boundaries differ from metered Wasm execution
and the IC's first-access tracking charges. These results do not determine IC
instruction or cycle savings. Lower copied-byte counters alone are insufficient
to select an implementation; source-level work and actual generated artifacts
must agree.

## Same-admission typed value-root candidate

The implemented candidate keeps cached access for collection control headers.
`with_retained_value_root` repeats the original Read/Write typed admission exactly,
then lends the current root's checked byte range from its retained capability.
Cell changes only the called typed read operation. No new metadata roundtrips are
added to its slot helper. Mutation still refreshes coherent copies if another
authorized caller cached those bytes, and publishes its ordinary revision. The
same unsafe collection-author private-payload/lifetime contract applies; this is
not an unchecked path around liveness, schema or ownership validation.

The five changed code files are Store `storage.rs`, `retained/cell.rs`,
`module/migration.rs`, `storage/retained_tests.rs`, and the locality diagnostic.
MigrationWrite, BirthWrite and tracing adapters forward the new read without
gaining mutation authority. The sequence-index Counted wrapper uses encoded
sequence/Map reads and never invokes Native Cells; its counted API is unchanged.
No layout, complete native contract, reference accounting, finalization or
application behavior is changed. Nested projections and batching remain deferred.

The [build receipt](qualification/native-cell-direct-2026-10-19/build-receipt.json)
pins source, patch, compiler, exclusive target and both exact binaries. The
[run receipt](qualification/native-cell-direct-2026-10-19/run-receipt.json),
[raw trials](qualification/native-cell-direct-2026-10-19/raw.csv),
[summary](qualification/native-cell-direct-2026-10-19/summary.json), source-hash
snapshots, build logs, symbols and getter assembly preserve the rejection.

## Same-admission native result

The same seven-width, two-mode and two-repetition matrix passes all 336 fresh
process checks with the second candidate. Timing instrumentation remains compiled
out; counter runs are separate. All 28 measured median ratios are lower than
their alternating controls in this native screen:

|Native Cell|Operation|One repetition/scope|16 repetitions/scope|
|---|---|---:|---:|
|8-byte reference-free|Edit|0.929|0.832|
|8-byte reference-free|Read|0.927|0.601|
|1632-byte reference-free|Edit|0.857|0.719|
|1632-byte reference-free|Read|0.784|0.707|
|1632-byte, two owning aliases|Edit|0.840|0.768|
|1632-byte, two owning aliases|Read|0.882|0.695|
|64 KiB reference-free|Edit|0.989|0.982|
|64 KiB reference-free|Read|0.967|0.986|

Backend read-byte reductions match the rejected variant: 6,529,696 to 64 bytes
over 4000 single edits of a 1632-byte value. Yet native time now improves because
the original admission/callback shape is preserved. Both the original control and
the new value-root binary inline their Cell getters; the standalone large getter
and return-buffer memcpy observed in the rejected binary are absent. This is
support for keeping the access path small, not a complete timing attribution.

The final source adds tests and diagnostic forwarding and formats migration
forwarding after that measured matrix. Store/Cell runtime logic is unchanged,
but the rebuilt frozen binary has a different hash; the evidence does not equate
those artifacts. A further 24 independent processes test that exact frozen
artifact and its control on three representative cases: eight-byte single edits,
1632-byte owning heads with 16 edits per scope, and 64 KiB repeated reads. All
checks pass. Their three-pair median ratios are 0.924, 0.786 and 1.022,
respectively. The already-uncached large case remains near parity and has no
established speedup; tiny/wide edited Cells retain the mechanism's native gain.

Frozen source `2325730660cc2992ce0a5a8833ddd58a53f1a828` passes six focused
native tests: cached/direct typed admission and current-root replacement/
retirement (including wrong Store, owner, kind, schema and storage), bidirectional
cached/direct coherence with reopen and an old immutable Rc snapshot, and the
three existing native Cell replacement tests. The locality tracing binary passes
a compile check. Native tests use release optimization without LTO and 16 codegen
units to keep this focused iteration small. This is not a full SDK gate.

Root and IC-reviewer source checks found no blocker in admission, lifetime,
range or mutation-coherence rules. Their final exact-source review and actual IC
screen are independent work. Native copies and control-cache work are not the
IC's first-region charge, and none of these host ratios projects IC instructions
or whole-call cycles. Full Data/Error capacity, aliases, immutable values and RRT
ordering/timeout/delivery semantics remain required for selection.

The [value-root receipt](qualification/native-cell-value-root-2026-10-19/receipt.json)
preserves exact frozen source and all three binary hashes, the provenance
difference between measured/frozen artifacts, the 336-process
[matrix](qualification/native-cell-value-root-2026-10-19/raw.csv), the 24-process
[frozen checks](qualification/native-cell-value-root-2026-10-19/frozen-checks.json),
and focused test/compile logs. Both targets and artifacts belong to this exclusive
checkout. No application or IC build was run in this worktree.
