# Four new collections: integration and qualification

The implemented additions are `HashMap`, `HashSet`, `RadixMap` and `BloomFilter`,
with ordinary scoped module access and the same public Store author interface as
existing collections. The integrated source is accepted after native/build checks,
independent review of all 25 actual PocketIC correctness artifacts, and the full
thirteen-family benchmark audit. The [022339 summary](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md)
and [complete results](../../archive/benchmarks/reports/bench-2026-10-17-022339.md) establish an absolute baseline,
not a percentage comparison with the preceding nine-family run.

The starting point is commit `3c6aacb` and the qualified
[014045 optimization checkpoint](../../archive/benchmarks/reports/bench-2026-10-17-014045-comparison.md).
The [final composition](../../archive/artifacts/2026-10-17-new-collections/composition-corrected.json)
and [input lineage](../../archive/artifacts/2026-10-17-new-collections/input-lineage.json)
identify the integrated source and the later qualification/host-fixture fixes.
Store format 9 and its allocation geometry remain unchanged; no older-format
reader or compatibility API was added.

## Implemented choices

| Component | Contract and tradeoff |
| --- | --- |
| HashMap / HashSet | A sixteen-way hash trie grows locally, with pooled private nodes and small entries. Full-hash collisions remain equality-checked chains and can take linear time. Scoped `insert` reports newness, `swap` returns the old value, and bounded clear counts removed entries. |
| RadixMap | Byte-ordered prefix routing uses adaptive 4/16/64/256-way nodes, separate value storage and bounded stored keys. This is the RSX layout, not the original ART 4/16/48/256 layout. |
| BloomFilter | Split-block approximate membership has no false negatives for successfully inserted keys since clear under a valid hash contract. A positive answer may be a false positive. Epoch clear retains backing capacity; bits cannot reconstruct keys or support rehashing. |
| StableHash | The persistent hash projection has a schema identity. Built-in scalar and byte/text projections are fixed; custom equality and hash implementations must agree. Changing the projection requires rebuilding from authoritative keys. |
| Shared authoring | Public eight-byte private-slot alignment exposes an existing allocator guarantee. Conversion frames derive their bound from `56 + 2 * Cursor::MAX_SIZE`; checked compiled arithmetic replaces the old global cursor cap. Runtime saved identity, revision, range and reference checks remain. |

The [application guide](../../../ver1/docs/hash-and-prefix.md) defines the public API.
The [source-backed design research](2026-10-17-new-collections-papers.md) and
[independent review](2026-10-17-new-collections-review.md) retain algorithm,
private-access and ownership proofs. Root modules remain declarative attachments,
construction/conversion and startup wiring; domain methods belong to services.

Hash/Radix conversion resumes from logical keys, not persisted private node
addresses. Compiled frame sizing supports long Radix keys. Adversarial Hash
collision chains can make a complete resumable conversion quadratic; the work
budget is not a universal instruction bound. Bloom conversion preserves an
unchanged handle or rebuilds from an external authoritative key source.

## Executed correctness evidence

The [existing suite](../../archive/artifacts/2026-10-17-new-collections/existing-qualification/qualification.md)
passed **1,090 native executions across overlapping configurations** and all
**13 freshly built Wasms**. Its [execution provenance](../../archive/artifacts/2026-10-17-new-collections/existing-qualification/execution-provenance.json)
binds 331 source inputs and 51 artifact/metadata hashes. It reruns actual root
conversion, installation time slicing, queued-call isolation, mixed-memory trap
rollback, cached SDK growth/query discard, nested ownership and sparse addresses
above 4 GiB on the integrated source.

The [dedicated qualification](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/qualification.md)
passed **ten semantic cases using twelve Wasms**: four collections in both
placements, plus changed-binary recursive Hash/Radix conversion in both
placements. Cases check query discard, mutation-then-trap/retry, KEEP upgrades,
post-upgrade mutation and boundary values. Actual V1-to-V2 conversion persists
4,096-byte Radix cursors, then mutates and reopens the converted state. Its
[source archive manifest](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/source-archive.json),
[compiler inputs](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/compiler-inputs.json),
[artifacts](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/artifacts.json)
and [execution/cleanup](../../archive/artifacts/2026-10-17-new-collections/qualification-retry2/execution.json)
were independently audited. These cases compare complete stable images, logical retained values, capacities
and Store counters; they do not claim a full retained-memory image comparison or separately reproduce
every failed-conversion scenario covered by the existing suite.

Three failed preparation/fixture attempts remain recorded. A native query-endpoint
reference was replaced by its shared constant; a 128-byte append into a configured
64-byte BlobBuilder became two valid appends; and an untimed Hash survivor reply
exceeded the SDK's reply envelope. The latter verifier now queries at most 512
keys per reply and still checks every original key/value, exactly 32 missing keys
and final cardinality. The [corrected four-cohort smoke](../../archive/artifacts/2026-10-17-new-collections/hash-smoke-summary.json)
passed 174 samples. No Store or collection algorithm fix was needed for these
failures. The [IC review](2026-10-17-new-collections-ic-review.md) preserves the
reply-limit distinction and interpretation boundaries.

## Benchmark publication boundary

The [full run receipt](../../archive/artifacts/2026-10-17-new-collections/full-api-summary.json)
records **2,940 cases and 8,820 samples** across 78 cohorts, 26 ordinary Wasms and
24 workers, with no discarded cohorts. All three trials repeat their body/inner
counters, outputs and recorded memory exactly. Independent review verified the
CSV tables, 411 frozen source inputs, 193 compiler inputs, source-aware API
coverage and all worker cleanup. The
[compressed raw](../../archive/benchmarks/results/2026-10-17-022339/merged/api.json.gz) is the
canonical aggregate; historical raw files were not recompressed or replaced.

The catalog measures thirteen collection families in retained and stable
placement, with independent state oracles and bounded untimed verification.
Read-labelled operations use immutable Store scopes inside update methods; their
counters are update-execution read costs, not nonreplicated query instruction
costs. Method-body and inner-operation intervals remain separate, and neither is
complete billed-call cost. Repeated deterministic fixtures do not establish
performance for other payloads, distributions or adversarial collision chains.

The expanded runner/protocol and four new algorithms establish a new absolute
baseline. Historical `014045` figures retain their original source, protocol and
qualification. They are not a before/after performance claim for this phase.
