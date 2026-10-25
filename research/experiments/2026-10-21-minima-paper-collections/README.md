# Minima paper collections — 21 October 2026

All thirteen requested directions have bounded implementations in
cdk-rsx-collections-minima. **The final native and actual wasm64 gates pass**:
261 native tests/doctests, one existing optional ignore, 32 scenarios / 1,024
committed primary updates, 13 profile/control pairs, 32 diagnostic companions
and nine lifecycle checks. Seven host Node tests pass separately. Both
independent final evidence audits pass for ic-v3.

The [dated benchmark report](../../benchmarks/minima/papers-2026-10-21.md)
records complete endpoint costs, accuracy observations and memory components.
This is scoped qualification of supported variants, not a universal cheap
default or paper performance inheritance. The [reference index](references.json)
pins all thirteen implementations, primary papers, reviewed revisions and
provenance. Current APIs belong to the [Minima guide](../../../docs/minima.md)
and [collection API table](../../../ver1/crates/cdk-rsx-collections-minima/README.md#paper-collections).

## Implemented variants

These are concrete bounded implementations of the mechanisms below. A paper's
optimized running time, bit budget, adversarial theorem or complete application
does not automatically apply to this representation.

| Direction and primary source | Implemented mechanism | Material limit |
| --- | --- | --- |
| [Standard Ribbon](https://publikationen.bibliothek.kit.edu/1000191446/177619178) | 64-coefficient Boolean bands, incremental elimination and reverse substitution for assigned fixed byte values | Retrieval is not membership: unknown keys return arbitrary values. No BuRR bumping; bounded build attempts/work; row padding and whole blocks count |
| [PHOBIC](https://arxiv.org/abs/2404.18497v1) | Optimized bucket distribution, collision-free additive pilots and interleaved Compact bit widths | Perfect indices for admitted keys, not an absence test. Fixed partition parameters, retained prefixes/column metadata; no paper bits-per-key claim |
| [ZOR](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.SEA.2026.24) | Five-segment peeling, deterministic minimum-degree abandonment and mandatory exception lookup | Exceptions use sorted full 64-bit hashes rather than the reference's fuse auxiliary. This does not attain the paper's sub-1% overhead; positives need exact lookup |
| [Rateless IBLT](https://arxiv.org/html/2402.02668v3) | Alpha-half inverse-CDF symbol mapping, signed XOR/checksum/count peeling and durable bounded progress | Immutable sorted u64 snapshots; explicit symbol/difference/work limits. XXH64 does not authenticate peers or inherit keyed-SipHash defenses; prefix rescans change decoder complexity |
| [External graph sketch](https://arxiv.org/html/2504.17563v1) | Endpoint-local GF(2) vertex sketches, durable group buffers and bounded cut-edge extraction | Strict simple-graph toggles need exact authorization. No adjacency inventory, full connectivity/MST algorithm or external-I/O optimality claim; NoSample does not prove an empty cut |
| [Memento](https://arxiv.org/abs/2408.05625v3) | Integer partitions, quotient runs and three-case keepsake/memento encoding with point/range probes | Fixed geometry; scalar metadata scans and bounded proposed images. No fluid fingerprints, expansion or SIMD shift performance; exact state authorizes deletion |
| [Breadcrumb](https://doi.org/10.1145/3786629) | Unary mini-filters, prefix eviction, reversible C=2 breadcrumbs and overflow promotion | Fixed scalar geometry, no resizing/merge. Counts describe fingerprint multiplicity; exact multiset transitions authorize mutation |
| [Aeris](https://doi.org/10.1145/3786621) | Prefix-free growing keepsakes, ordered extensions, quotient runs and explicit false-positive refinement | Fixed capacity and 128-bit hash ceiling. Caller supplies complete bounded authoritative backing keys; reads never adapt. No infinite-expansion or unbounded-adversary guarantee |
| [SetSketch](https://arxiv.org/abs/2101.00314v3) | Independent exponential registers, finite-range corrected cardinality and joint likelihood | O(M) observation without ordered-update acceleration; finite variates/ranks and censored statuses. No membership, deletion or adversarial accuracy guarantee |
| [QSketch](https://arxiv.org/abs/2406.19143v1) | Quantized exponential maxima and truncated maximum likelihood for weighted distinct keys | One pure immutable positive weight per key, not per-arrival frequency. O(M) updates; no QSketch-Dyn; bounded numeric/censoring statuses |
| [DDSketch](https://www.vldb.org/pvldb/vol12/p2195-masson.pdf) | Positive-domain logarithmic counters, exact zero counter and rational-rank quantiles | Fixed admitted positive interval; negative/nonfinite/out-of-range values reject. No bin collapse; relative accuracy is subject to floating-point rounding |
| [ExaLogLog](https://arxiv.org/abs/2402.13726v2) | Dense t=2,d=24 update history, register union and the specified maximum likelihood | Four-byte registers, bounded likelihood solve; no sparse mode, precision reduction, martingale estimate or optional finite-M bias correction |
| [OmniSketch](https://link.springer.com/article/10.1007/s00778-025-00960-6) | S1 per-attribute Count-Min cells, bottom-B common signatures, equality-conjunction intersection and scaling | Append-only unique immutable record IDs; disjoint-ID merge. No S2 deletion/range predicates. Small intersections and count collisions can give poor estimates |

## Ownership and admission

The new types reuse Minima's shared stable authority. Payload owners reserve
complete absolute 64-KiB blocks containing aligned 4-KiB node positions.
Retained Root/collection descriptors, configuration, seeds and progress belong
in private Nyxus Data beneath Store. No transient provider, ordinary temporary
vector or borrowed workspace is retained. Logical payload bytes, reserved
blocks, retained metadata, transient work and stable high-water are different
budgets; a small sketch still has a whole-block allocation floor.

Concrete type/configuration/interpretation contracts must be admitted by the
owner. QSketch additionally pins its immutable weight rule. Rateless sessions
pin immutable snapshot identities; these labels do not authenticate contents.
Lossy filters and graph sketches cannot establish the authoritative state
needed to authorize deletions, toggles or refinement. OmniSketch cannot verify
global uniqueness/disjointness from bounded samples. These caller obligations
must be represented by the host's exact state and synchronous composition.

Expected rejection precedes publication or leaves an unpublished replacement
discardable. Unexpected admitted mutation faults trap and rely on IC rollback;
there is no local undo journal. Durable progress is explicit for rateless
reconciliation and graph draining. Work units bound algorithm steps, not IC
instructions. Caller buffers are borrowed only for synchronous access; some
merge/joint operations require a second node buffer or bounded staging.

## Evidence status

The [initial native checkpoint](evidence/native-checkpoint.json) preserves 256
passes before follow-ups. The [final library/doctest receipt](evidence/native-final.json)
preserves 260 passes / one existing optional ignore; the guest integration adds
one pass, giving 261. Its complete private-root flow covers all thirteen types.
Older checkpoint status fields describe the time recorded; final actual
qualification is identified by the frozen packet plan and dated report.

Selected guest source is eadeea6bb4d19470f21c2ae415290c6c0db4b039;
final host source is f32ef2eaa264dc00d90f9e509c11ca2a59b90734. Canonical
normal, rejection and I/O diagnostic artifacts share the frozen embedded guest
source archive. Exact final and failed host sources are separately preserved.

Rateless supports per-instance admission ceilings up to 1,048,576 IDs,
4,194,304 symbols and 2,097,152 differences, with per-call import/work bounds
4,096. Actual qualification uses two 96-item sets and 256 admitted symbols;
maximal admission is not million-item execution or an IC instruction bound.

The actual gate preserves pending decoder and graph progress through KEEP,
expected static-builder rejection, exact-authorized deletion/reinsertion,
mutable/static trap rollback, committed Aeris refinement, static replacement
and a new record/edge through further KEEP. Exact answers and approximate
sample estimates keep distinct contracts. Raw signed differences were checked
live but are not retained as separate DTOs.

All thirteen bounded instruction ledgers reconcile complete block/API/page
costs, with zero unexplained instructions and zero observed companion deltas.
Physical stack attribution is capped for QSketch, ExaLogLog and Aeris and is
reported partial. No observer delta is subtracted. Complete endpoint means,
body intervals, page fees, instrumented payload traffic and IC memory
accounting remain separate; no Node window is a latency/throughput claim.

The [failure record](failure-notes.md) preserves setup/native friction,
smoke-v1, failed ic-v1 and incomplete ic-v2 without inheriting the final pass.
The first full attempt stops at a compressed/raw module identity mismatch;
the second reaches a stack-detail cap despite complete costs/page detail.
Both fixes are host-only and retain the same three guest artifacts.
The [previous Minima report](../../benchmarks/minima/benchmark-2026-10-21.md)
belongs to its own recorded artifacts/populations; its costs do not transfer.

## Preservation boundary

The [packet plan](evidence/plan.json) is FROZEN. One content-addressed archive
preserves current owner/review notes, the original preparation checkpoint,
independent oracle drivers, native commands, setup failures, pins/notices,
canonical prepared artifacts/build receipts/source archive, exact host sources
and raw compressed actual traces. The selected run is ic-v3; smoke-v1, ic-v1
and ic-v2 remain partial diagnostics.

Targets (including named target directories), caches, cloned research
repositories, downloaded papers/extracted text, unlicensed or research-only
reference code, native executables, PocketIC copies/state/log caches and
optional raw/debug build products stay external. Licensed notices and exact
reference revisions remain available without packaging whole repositories.

Source contents and repeated immutable trace catalogs/rules deduplicate.
Original gzip hashes and every reconstructed logical file are checked by the
portable verifier. The [packet instructions](evidence/README.md) and
[sidecar manifest](evidence/packet.json) identify extraction, scope, hashes
and the recorded encoder requirement.
