# Preview allocation discriminator, 2026-10-19

The grouped descriptor-cache candidate remains **HOLD**. Its N100 heap preview
regression comes from a different ordinary allocator path, despite every live
business key/value remaining in the same tracking region. This packet contains
diagnostics, not replacement performance measurements or a qualified fix.

The unchanged primary comparison is selected `f1a1804f` versus grouped cache
`d701f202`. Preview available costs 665,091 → 745,540 instructions, missing
664,649 → 745,098, and the distributed sequence adds 80,449 per call. All three
trials reproduce the deltas; no-op instructions are identical. Preserve the
[full positive and negative table](../../qualification/descriptor-cache-groups-2026-10-19/README.md).

The safe diagnostic adds the same heap-only query to both sources (`ecadc42d`
control, `a61b91e5` grouped). It exposes integer addresses of shared references
obtained through ordinary BTreeMap iteration after exact population, outside all
measured intervals. It neither parses private node bytes nor mutates memory.
N100 is explicit: 100 accounts, 100 inventory entries and 10 receipts. All 210
key addresses and 210 value addresses are in tracking region 32 in both builds.
Every primary whole/no-op instruction, cycle, outcome, inspection and memory
sample reproduced exactly: 36 samples per arm. Query output also matches between
original and observed diagnostic Wasms. Reported memory is unchanged.

Three binary-only probes then use the **original measured artifacts**. They add
Wasm globals and an existing six-nat64 observer query shape; they never change
linear-memory writes/data/table placement. The first two change only preview's
body with counter checkpoints. The last also observes scalar locals in existing
allocator helpers, guarded only during the stock allocation. Every other original
function body and every import/type/data/table/memory/custom section is checked
byte for byte. No canister source compilation occurs for these probes.

| Diagnostic span | Control | Grouped | Difference |
| --- | ---: | ---: | ---: |
| Argument decoding | 120,170 | 120,170 | 0 |
| Body plus argument cleanup (missing preview) | 3,658 | 83,891 | +80,233 |
| Reply preparation | 42,496 | 42,712 | +216 |
| Final reply serialization | 10,136 | 10,136 | 0 |
| Reply publication/buffer cleanup | 7,520 | 7,520 | 0 |
| Teardown | 1,355 | 1,355 | 0 |
| Isolated stock allocation, 64 bytes/alignment 8 | 426 | 80,659 | +80,233 |
| Decoded input-vector release | 666 | 666 | 0 |

Both single-preview cases repeat this split in all three trials. Stock pointers
are 2,139,160/control and 2,133,808/grouped, both region 32; the input pointer is
2,097,240 in both. The final register capture observes one grouped free-bin
removal, block 2,133,792, and an **executed head-word store at 1,113,684, region
16**. General allocator self is 1,113,624. Bin 15 contains a 128-byte hole;
the request consumes 80 physical bytes and splits a 48-byte remainder. The
no-split successor site is skipped, so its zero capture does not mean no
successor update. Control performs no removal/occupy call. Its successful top
path is inlined in Arena::allocate; marker zero is interpreted using that
exhaustive emitted branch structure, not called a recorded top-helper entry.

The general free-bin heads occupy region 16 while its other controls and codec
allocator occupy region 17. This supports an additional first-dirty charge for
allocator-head region 16. It is **emitted-path/store-address evidence, not a
replica fault trace**. Counter calls and basic-block precharging perturb diagnostic
totals: the first two preserve the +80,449 delta; guarded helper capture produces
+80,501 (+52 instrumentation). The primary results remain authoritative.

Independent WAT review also rules out this pair's MARKET header shift, direct
preview-wrapper operations/static crossings and Candid TypeId ordering: all 11
emitted TypeId function-table slots match. This does not prove general immunity
to linker or type-table layout changes. All live key/value addresses likewise
do not describe every child/header, codec, stack or allocator access.

`raw-evidence.tar.gz` contains raw results, commands, source/content provenance,
patches, compact independent WAT excerpts and the first two tool source versions.
`receipt.json` indexes members and hashes ignored binary artifacts. Original
canister/runner/observer artifacts remain immutable. The first native diagnostic
tool build had two host-only compile errors (an included inner doc comment and
an unnecessary str::as_str call); both failure log and corrected build are saved.

Reproduction uses the recorded source commits/diagnostic patch and pinned
`ver1/tools/env.sh`. Build this standalone native package with content freshness,
then run `run-phases.py`, `run-phases.py allocation`, or `run-phases.py headers`
in fresh output paths. Each runs only N100 preview available/missing, three
trials, exact population/snapshot/no-op sequence and post-interval queries.
`build.rs` reuses the qualified typed client's compiler-tracked source and applies
only that bounded patch; the address-query source is removed from this runner.

The next authorized isolated experiment aligns the private 3,680-byte allocator
control object to one 4-KiB page with a compile-time fit assertion. It needs its
own alignment-only and grouped-plus-alignment SDK/API and actual-IC qualification;
this diagnostic does not establish that result.
