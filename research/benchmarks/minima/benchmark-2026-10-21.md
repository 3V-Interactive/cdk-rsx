# Minima collections benchmark — 21 October 2026

The original v3 collection matrix and separately populated v5 sketch family
are independently qualified and selected. All thirteen types are retained as
specialized experimental options. V4 remains a qualified extension control;
v5 uses the measured Count-Min crossover. These records support specialized
fixed-width storage; they do not
establish one fastest general collection or a 16k whole-SDK lookup.

## Qualified records

| Record | Timed series | Committed timed updates | Complete bounded profiles | Actual lifecycle stages |
| --- | ---: | ---: | ---: | ---: |
| Original v2 control | 159 | 5,088 | 17 | 5 |
| Selected original v3 | 159 | 5,088 | 17 | 5 |
| Sketches v4 control | 144 | 4,608 | 9 | 4 |
| Selected separate sketches v5 | 150 | 4,800 | 9 | 4 |

Every timed series uses 32 fresh physical updates after a warmup; every bounded
profile has a same-input companion with zero instruction delta and a complete
cost ledger. Independent audits check receipts, source/artifact pins, all timed
reply oracles and exact arithmetic. They audit the recorded installation rather
than independently installing a second copy. V1's 146 completed rows and
stack-truncated sorted profile remain a **failed partial qualification** that
never reached lifecycle checks.

The [original v3 report](v3-control.md), [v4 sketch control](sketches-v4-control.md)
and [exact selected row summaries](benchmark-2026-10-21.json) retain separate identities.
The v3 actor populates the original owner with Minima and Hylix/Nyxus controls;
the extended actor populates only the sketch owner. The 150 rows are not a
rerun of the original 159 in the extended actor. Absolute endpoints across
these two population contexts are not matched comparisons.

Selected raw provenance is directly available as [v3 artifact/manifest pins](receipts/ic-v3/artifacts.json),
[v3 host receipt](receipts/ic-v3/host-receipt.json), [v3 audit](receipts/ic-v3/independent-audit.json),
[v3 profile audit](receipts/ic-v3/independent-profiles.json), [v5 artifact/manifest pins](receipts/ic-sketches-v5/artifacts.json),
[v5 host receipt](receipts/ic-sketches-v5/host-receipt.json) and [v5 full audit](receipts/ic-sketches-v5/independent-audit.json).
The canonical source archives identify exact compiled bytes; their earlier
Git label alone does not describe the uncommitted additions. The complete
prepared normal/reject modules, interfaces, manifests, original results and
raw per-call traces are retained in the evidence packet.

## Original collections: complete calls remain the useful measure

V3 distant one-item reads, instructions per complete endpoint averaged across
32 calls; Body Counter0 is a separate recorded interval:

| Collection/control | Whole endpoint mean | Body Counter0 mean |
| --- | ---: | ---: |
| FixedVec | 976,932.375 | 406,446 |
| BitmapSet | 896,554.375 | 326,679 |
| FrozenHashMap | 901,556.656 | 331,070.281 |
| Hylix Vec | 1,179,432.313 | 603,599.938 |
| Hylix Map | 1,205,427.969 | 627,841.219 |
| Nyxus Map | 1,002,362.125 | 431,875.750 |

These APIs have different domains: a bitmap uses bounded integer IDs, fixed
vectors use indices and frozen maps rebuild for edits. The full v3 table also
contains SlotArena, FrozenHashSet, FrozenSortedMap and Hylix Set. Immutable
indexes take finite whole-input construction vectors; their measured read
advantage does not establish mutable-map or construction performance.

A selected scalar FixedVec profile fetches one eight-byte source span for 28
stable API instructions. Dynamic retained Root/collection metadata and heap/
wrapper costs still leave roughly 0.9–1.0 million instructions per complete
original-actor call. Body Counter0 is not pure CPU, and no no-op is subtracted
as a universal SDK baseline. The historical raw tree's 32.2k complete / 16.2k
amortized reference lacks this Store ownership and lifecycle scope.

Minimum-covering-span grouping reduces v2-to-v3 distant32 FixedVec cost by
11.258% and 99%-miss/100-key grouped Bloom cost by 5.327%. HLL 1,000-key scalar
rows improve 8.426–9.510%, while P14/P16 batch rows regress 0.668–0.831% with
unchanged observed heap fees. Grouping preparation/sorting and copied bytes
remain charged. The matrix's 0.699% summed reduction is not a workload forecast.

Bloom is conditional: v2 all-hit/100 filtering regresses about 11.6% against
exact-only, while 99%-miss filtering saves about 66.7%. V5's independent
same-fixture rows retain that direction: the 128-KiB grouped Bloom costs
2,234,905.719 all-hit versus 2,052,349.781 exact-only.

## Sketch extension: different utility and accuracy budgets

For 100 keys per call at realized 99% misses, the same exact-set-only endpoint
costs 2,871,215.281 instructions. Filter-plus-exact costs include every surviving
exact lookup:

| Filter/path | Whole endpoint mean | Reserved payload | Observed false positives / 3,168 absent |
| --- | ---: | ---: | ---: |
| Counting Bloom, grouped | 947,344.313 | 2 MiB | 29 |
| Cuckoo, scalar | 1,239,328.188 | 256 KiB | 0 |
| Binary fuse, grouped | 1,084,466.813 | 256 KiB | 0 |
| Bloom 128 KiB, grouped | 934,091.469 | 128 KiB | 29 |
| Bloom 512 KiB, grouped | 925,487.938 | 512 KiB | 0 |

Counting Bloom earns deletion support at sixteen times the logical space of
the corresponding bit Bloom. It changes eight checked counters without a
relocation search; overflow can still reject. Scalar one-key insertion costs
898,447 versus Cuckoo's 927,362.344 in this fixture. Its 32-key mutation batches regress about 5.24%
against scalar in this fixture. Cuckoo also permits exact-authorized deletion,
with bounded relocation that can return `Full` before global saturation.
Both require exact transitions; an approximate positive never authorizes
deletion or suppresses a distinct insertion.

Binary fuse is immutable and slower than the stricter grouped Bloom here; it
uses four reserved blocks versus eight. In the separate native one-million-
nonmember sample, fuse / stricter Bloom have 19 / 12 positives, versus 10,092
for the small default Bloom. These are empirical budgets, not matched-FPR or
zero-error guarantees. Fuse's 100k-key build requests 3,838,112 extra work
bytes and succeeds in one attempt; construction is outside timed captures.

Count-Min reserves one block and gives approximate positive frequencies.
Its 1,000-key dense update costs 2,293,057 versus 5,475,626 sparse, but dense
costs 4.13% more at 128 keys and 43.32% more at 32. The v4 automatic threshold
of 128 was suboptimal at that measured point. Selected v5 uses sparse at 128
and dense from 256: automatic means are 1,591,986 / 1,751,057 / 1,937,614 at
128 / 256 / 512 keys. The [matched comparison](sketches-v4-v5.json) finds
143 of 144 common rows identical in complete/body/heap costs and saved replies;
the changed default128 row improves 3.970%, and six 256/512 rows are added.
All nine profile ledgers match. More seriously for precision,
3,200 all-hit estimates sum to 535,748 versus exact frequencies 12,816; this
width is unsuitable for exact or small-frequency answers in this population.
No-underestimation and C-backed model agreement do not establish useful
precision or the independent-hash probability theorem for practical XXH64 seeds.
Its useful role is bounded approximate hot-frequency storage, with measured
small-frequency limitations. A further [v4 crossover probe](count-min-crossover-v4.json) qualifies four rows /
128 timed updates: dense wins 20.15% at 256 and 46.74% at 512, motivating the
selected v5 threshold of 256. V5's complete expanded matrix independently
passes; these tested sizes do not identify a universal crossover optimum.

HLL serves a separate distinct-count role. At true cardinality 100k, recorded
P12/P14/P16 estimates are 99,874.502 / 100,762.961 / 100,300.474. Nominal RSE
1.625% / 0.8125% / 0.40625% is statistical guidance, not a deterministic bound.
Update, batch and full-sketch estimate costs remain separate.

## Ownership, recovery and measurement limits

Each collection owns exclusive absolute 64-KiB stable blocks with aligned
4-KiB nodes. Root, block directories and scalar control are retained Nyxus
metadata. Reserved whole blocks are neither live-entry bytes nor complete
footprint; retained authority/directories, physical block zero and free
high-water capacity are separate. Hylix's virtual image uses disjoint blocks
from the same authority. Its remapping and ordinary SDK costs remain charged.

Original v2/v3 stages cover same-Wasm KEEP, rejected-contract rollback, trapped
replacement rollback, committed replacement through KEEP/restoration, and HLL
new/duplicate updates through KEEP. The extension adds overflow/bounded-Full,
add/merge/filter trap rollback and committed changes through KEEP/restoration.
Post-KEEP checks sample boundaries/interiors and selected aggregates, not every
possible key or the complete IC counter matrix. Native evidence records 143
passing focused tests/doctests, including eight compile-fail checks, with one
explicitly ignored optional traffic screen.

The frozen v4 sketch report incorrectly permits changed Cuckoo false-positive
answers after matched exact insert/remove cleanup. Valid balanced cleanup
restores the fingerprint/unordered-candidate-pair multiset, hence all query
answers, although placement can change. Publication corrects this prose while
preserving the frozen v4 report, source and artifact hashes. The selected v5 host corrects
the sentence and asserts saved initial/restored fixed-input filter answers.

Fresh physical updates reset IC page tracking, not Hylix clean-cache/history.
Profile first-read/source/helper claims apply to the selected bounded captures.
Reset, construction and cleanup occur outside captures. One local host's
elapsed batches are not a controlled wall-latency study. The custom PocketIC
binary is pinned by executable hash/version, computation catalog and listed
working-source hashes; a complete source-to-binary reproduction is not claimed.

The fourteen existing runtime/Store/ABI/engine directories remain unchanged
from the supplied base. This evidence adds separate crates and fixture code;
it does not relabel an old Heavy16 run as freshly executed. RingLog,
FixedMultiMap and Column remain deferred without implementation or measured
rejection. See the [experiment record](../../experiments/2026-10-21-minima-collections/README.md)
for constraints and primary references, and the [packet instructions](../../experiments/2026-10-21-minima-collections/evidence/README.md)
for exact prepared artifacts, source archives, raw receipts and verification.
The [sealed manifest](../../experiments/2026-10-21-minima-collections/evidence/packet.json)
pins a 33,672,272-byte archive with all 4,162 logical hashes checked. Original
raw results/traces restore under `runs/ic-v3/` and `runs/ic-sketches-v5/`;
their qualified controls and failed partial v1 remain separate directories.
