# Round 7: bounded RTree node working storage

Baseline: `cf3cede`, complete benchmark `bench/results/2026-10-17-055802`.
The first array candidate passed correctness checks but was rejected after its
PocketIC screen. The caller-owned-buffer follow-up is accepted after
[combined qualification](2026-10-17-round7.md): its
large search gains outweigh measured small batch-removal regressions.

Inspection found one small allocation change shared by RTree searches, inserts
and removals. Every 400-byte node load decodes at most eight entries into a new
`Vec<Entry>`. Insertion can then reallocate that vector for its ninth entry before
splitting; splits allocate two more entry vectors. The candidate replaces only
that transient working storage with a safe `[Entry; 9]` and an occupied length.
All iteration and encoding uses the occupied prefix. Ordered seed removal,
swap-removal, minimum-fill distribution and reinsertion preserve the original
algorithms and entry order. The ninth entry is never persisted.

The resource schema, 400-byte node format, public API, cursor representation,
read admission, revision publication and read/write byte ranges are unchanged.
There is no new unsafe code or dependency. Source and patch are frozen in
[`experiments/2026-10-17-round7/rtree/`](../2026-10-17-round7/rtree);
`candidate-spatial.rs` SHA-256 is
`c68a30b5e9ac04b0736be35b9ea3d13b34230c0f1d9290f119f292369ce23311`.

The tradeoff is explicit: a transient Node now carries 432 entry bytes, its
length and leaf flag (448 bytes on the 64-bit target), instead of a 24-byte Vec
handle and leaf flag (32 bytes). Zero initialization and return-value copying can
cost more than allocator work, particularly for sparse nodes. Search traversal
remains iterative; insert/remove recursion remains bounded by `MAX_DEPTH = 64`.
One resident Node per level is at most 28 KiB of node storage, before the
compiler's other stack temporaries. That is not an emitted Wasm stack bound.
The IC research lane therefore requests actual retained/stable PocketIC results,
including small trees, misses, narrow/window/full searches, splits and removal.
The candidate targets transient allocation/decode work. Persistent source
requests are unchanged; results may also reflect changed heap/stack region
access and dirty history.

The measurement owner ran the randomized/reopen/search, condensation,
private-access and tree-access native suites: [25 passing executions](../../archive/artifacts/2026-10-17-round7/rtree/native-execution.json).
Independent source review also passed. Existing model and recovery tests cover
the changed operations; no implementation-mirroring test was added.

The [first PocketIC screen](../../archive/benchmarks/results/2026-10-17-111349/merged/api.json.gz)
covered all 132 RTree cases at 100, 10000 and 100000 entries in both placements,
with one candidate trial against three baseline trials. The
[matched comparison](../../archive/artifacts/2026-10-17-round7/rtree/comparison/summary.json)
recorded **0 improvements, 12 ties and 120 regressions**. All 7920 recorded
operation memory fields tied; those message-boundary snapshots do not measure
allocation traffic, intra-call peaks or dirty pages. At 100000 entries:

| Whole-body instructions | Retained change | Stable change |
| --- | ---: | ---: |
| Full search, 256 results/page | +70.00% | +59.82% |
| Point hit | +5.13% | +7.17% |
| Window search | +6.18% | +10.15% |
| Insert one | +1.57% | +1.60% |
| Remove one | +5.30% | +6.36% |
| Populate | +19.22% | +18.33% |

This is a clear rejection; removing an allocation alone does not establish a
Wasm/IC win. The first implementation returned a 448-byte Node through the
Store callback's owned-result machinery for every load. The sole
follow-up, `caller-spatial.rs` (SHA-256
`fb4efc247b93ffd33ef13edd37324fcdfa7120aae12d32091ab83d5fadcd08c5`), instead
fills a caller-owned Node through `&mut Node`; the decoder and callback return
only `()`. Search and root collapse reuse one initialized working Node outside
their loops. Every large Node return from decoding/loading disappears at the
source level. Recursive removal and splitting still return owned Nodes, so
those remaining write-path copies are explicit. [Actual rejected-candidate Wasm](2026-10-17-round7-wasm.md#rtree-removing-a-vec-added-large-returned-object-copies)
confirms this mechanism: `decode_node` grows
from a 32-byte to a 448-byte stack frame and adds a 432-byte fill plus a 448-byte
copy. The read callback and its vtable bridge each grow to an 896-byte frame
with two 440-byte copy sites; these bridges are alternative paths, not cumulative
per-read work. Write-side `load_node` grows from 720 to 1136 bytes and adds two
440-byte copies. The search caller grows from 1136 to 2400 bytes and gains three
static 408-byte copy sites. Those sites justified the single follow-up screen.

The [caller-owned screen](../../archive/benchmarks/results/2026-10-17-112950/merged/api.json.gz)
passed all 132 logical cases and the same 25 native checks. Its
[comparison](../../archive/artifacts/2026-10-17-round7/rtree-caller/comparison/summary.json)
records **88 improvements, 12 ties and 32 regressions**; all 7920 operation memory
fields again tie. This remains one exploratory candidate trial against three
baseline trials, separate from the final combined repeated result. At 100000 entries:

| Whole-body instructions | Retained change | Stable change |
| --- | ---: | ---: |
| Full search, 256 results/page | −34.89% | −30.23% |
| Point hit | −2.74% | −3.83% |
| Window search | −3.04% | −4.99% |
| Insert one | −0.38% | −0.35% |
| Remove one | −0.06% | −0.10% |
| Populate | −4.48% | −4.67% |

The selected tradeoff is explicit: removing 32 entries costs **+6.00% retained /
+5.64% stable** at 100 entries and **+2.39% / +2.75%** at 10000 entries. The
[complete instruction table](../../archive/artifacts/2026-10-17-round7/rtree-caller/comparison/instructions.csv)
retains every residual rather than hiding them behind the scan gains.

Inspection of the submitted `112950` Wasm confirms the intended mechanism: the
decoder has no local stack frame, bulk copy or fill; the read callback drops to
a 32-byte frame with no bulk copies. Search drops from 2400 to 1568 bytes, loses
all three 408-byte copies and initializes its Node once outside the loop. The
recursive write costs remain: removal reserves 1488 bytes versus baseline 144,
insert 2432 versus 368 and split 1312 versus 480, with large child/split-result
copies still present. These static sites are consistent with the remaining
mutation costs, without assigning exact instruction deltas to individual sites.

The [deterministic persisted corpus](../2026-10-17-round7/rtree/persisted-corpus.md)
passed on both baseline and caller sources: [execution receipt](../../archive/artifacts/2026-10-17-round7/rtree-corpus/execution.json).
The exact 42-file sets and every byte match, and the shared seed image remained
unchanged. The corpus snapshots both persistent backings across splits,
condensation, empty-root collapse and reuse, and compares encoded cursor/result
transcripts with tiny page budgets. Both native runs passed; the archived
[images](../../archive/artifacts/2026-10-17-round7/rtree-corpus/images.tar.gz) retain both sides.
This establishes byte identity for the finite trace, not universal equivalence
or native transient/Wasm heap identity. The [final combined qualification](2026-10-17-round7.md)
and [114639 result](../../archive/benchmarks/reports/bench-2026-10-17-114639-comparison.md) passed separately.

Other inspected collections remain unchanged. NodeStore delegates its hot paths
to Map and has no analogous per-node working Vec. Its page scan materializes a
Map result followed by widened NodeId tuples; its streaming cursor already avoids
that page conversion. RadixMap point routes compare prefixes and choose children
inside borrowed node bytes, and Round 6 removed redundant parent publication.
Its cursor still owns prefix/child vectors, but replacing them with worst-case
arrays is a larger tradeoff because key lengths and fanout are much larger.
