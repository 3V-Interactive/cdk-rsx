# Principal direct object width

The selected source advertises only `Principal::OBJECT_SIZE = Some(Self::MAX_SIZE)`.
The authorization/ordered-Map and activated-sequence IC gates pass with zero
instruction increases. Auth/map memory snapshots are exactly equal; sequence
allocations decrease within unchanged backing capacities. All Map geometry
changes are rejected and removed. The parent owns integrated qualification and shared
design documentation.

## Capability boundary and native proof

Baseline SDK is `28a1d8dcd7bceddf49a771ad3f322eb59994a35c`, Store format 10.
Principal's canonical encoding is always 30 bytes: one length byte, up to 29
Principal bytes and zero padding. Its existing `FixedCodec::SIZE` already reports
30. The missing direct object-size capability made generated Principal getters
and setters decode and re-encode unrelated variable fields in the same record.

Object and canonical collection capabilities are independent. Declaring the
30-byte object slot fixes direct field projection. `FIXED_SIZE` remains the
optional unadvertised canonical capability, so direct Principal ordered Map keys
retain bounded framing, branch capacity 32 and their existing collection contract.
This is deliberately narrower than a full fixed-wire collection optimization.
The default object encoder validates its supplied extent and actual encoded
length without requiring `FIXED_SIZE = Some(_)`.

Canonical bytes/schema remain unchanged. Principal's object contract and enclosing
object layouts intentionally change. There is no compatibility adapter, migration,
journal, new runtime validation or per-operation branch. Map runtime source and
`MAP_SCHEMA = 4` remain byte-identical to baseline.

The native regression uses ordinary opaque child memory, `Bindings`, generated
getters/setters and a truthful codec counter in an unrelated variable Summary.
Retained and stable results agree:

| Operation | Baseline Summary `(decode, encode)` | Object-size candidate |
| --- | ---: | ---: |
| Owner getter | `(1, 1)` | `(0, 0)` |
| Writer authorization | `(2, 2)` | `(0, 0)` |
| Denied authorization | `(2, 2)` | `(0, 0)` |
| Owner setter | `(1, 1)` | `(0, 0)` |
| Neighboring scalar getter/setter | `(0, 0)` | `(0, 0)` |

These counts prove path selection, not IC performance. Full values and reopen
checks pass. Layout tests cover every Principal length 0–29, unchanged
canonical/fixed/object bytes, dirty output buffers, malformed padding/extents,
arrays, option unions, alignment and a Principal prefix beside a variable tail.
A two-tier Map test compares more than 2,700 Principals against `BTreeMap` through
splits, replacement, deletion, ordered/reverse/range reads, variable/empty values,
root collapse/re-expansion and reopen.

Top-level const assertions pin the independent capabilities and layouts. Removing
only `OBJECT_SIZE` causes E0080 at the Principal object-width assertion; restoring
the exact source makes compilation succeed. See
[object compile control](evidence/const-object-control.json). The earlier compile
control for the rejected fixed-wire declaration is preserved separately.

## Other object consumers

HashMap requires both object widths to fit a combined 16-byte payload. Principal's
30-byte width cannot activate this path as either key or value; HashSet uses the
same unit-valued HashMap. Compile-time tests pin absent inline widths and unchanged
canonical width tags. A focused native test covers Principal hash keys, values,
sets, replacement, duplicate insertion, deletion, cursors, clear/re-expansion and
reopen in both placements. The HashMap source-file delta is confined to its
existing `cfg(test)` module; the comparison verifies its runtime prefix is
byte-identical to baseline. RadixMap's 16-byte inline-value limit likewise excludes
Principal. These assertions cover direct Principal keys/values; composed object
capabilities can select their own profiles, including zero-length arrays. No
universal IC HashMap/Radix performance improvement is claimed.

Cell/Object and enclosing tuples, arrays, options and derived records gain their
compiled object layouts. Sequence's existing object path also activates:
Deque/HistoryRing/AppendLog use 30-byte slots instead of 38-byte length-framed slots.
Native tests cover all Principal lengths, Cell replacement, chunk crossings, ring
wrap, deque endpoint removal/re-expansion and reopen on both placements. The
separate typed sequence canister and second binary in the same pinned runner crate
screen the activated path on actual IC.

## Matched actual PocketIC evidence

The auth/map fixture source and its Rust runner binary are identical across the
baseline and selected artifact. Twelve fresh cases per artifact cover
retained/stable, 40/1,024 entries and three trials. Each has 38 samples: 456 per
artifact, 152 matched rows. Every repetition is retained. Actual callers exercise
owner/writer/denied authorization. Principal and u64 Maps cover hit/miss and
insert/replace/remove; scalar fields and a deliberately complete Summary
projection are controls. A trap after owner/scalar/map mutation restores the
complete snapshot, Store counters and management memory capacities.

Instructions are `performance_counter(0)` deltas around the root scope, excluding
ingress decoding, reply serialization, installation and population. Query and
update-executed reads are distinct modes; query work is nonreplicated and no
cumulative replicated-counter comparison is claimed.

| Operation | Baseline | Object-size candidate | Change |
| --- | ---: | ---: | ---: |
| Owner auth query, retained | 109,692 | 88,877 | −18.98% |
| Writer/denied auth query, retained | 132,395 | 90,779 | −31.43% |
| Owner auth query, stable | 199,282 | 170,154 | −14.62% |
| Writer/denied auth query, stable | 226,375 | 172,188 | −23.94% |
| Owner set update, retained | 197,053 | 173,701 | −11.85% |
| Owner set update, stable | 366,550 | 333,446 | −9.03% |
| Principal hit query, retained, 1,024 | 196,944 | 196,944 | Equal |
| Principal hit query, stable, 1,024 | 365,705 | 365,705 | Equal |

Auth costs are identical at both populations. All Principal/u64 Map calls and all
scalar/Summary controls are exactly equal to baseline; no compared row increases.
All ten Store statistics and both management capacities are exactly equal before
and after mutation at every placement/population. These are committed snapshots,
not resident or peak memory. Full data:
[comparison](evidence/comparison-object-only.json) and
[instruction rows](evidence/instructions-object-only.csv).

The sequence screen also passes: 12 fresh cases and 912 samples per artifact,
304 matched rows. Of these rows, 172 decrease and 132 are equal; none increases.
All 144 Principal rows decrease, with the smallest reduction 0.00845%. u64/scalar
controls are equal or improve. It uses 100/10,000 entries, both placements and
three fresh trials. Principal and u64 Deque, HistoryRing and
AppendLog are populated in bounded preparation calls. Point reads run once and
32 times; cursor scans cross a chunk boundary for 32 entries and cover the full
population. Queries and update-executed reads remain distinct. Updates exercise
both deque endpoints, full-ring insertion and log append with batches of 1/32.
Checksums and final populations are verified, with management/Store memory saved
before and after the mutations.

Representative 10,000-entry costs:

| Operation | Baseline | Candidate | Change |
| --- | ---: | ---: | ---: |
| Deque full scan query, retained | 11,333,814 | 10,573,536 | −6.71% |
| AppendLog full scan query, retained | 11,413,868 | 10,573,590 | −7.36% |
| Deque full scan query, stable | 11,360,064 | 10,519,786 | −7.40% |
| Deque get query, retained | 254,600 | 254,557 | −0.017% |
| HistoryRing push update, retained | 514,621 | 513,563 | −0.206% |
| AppendLog append update, stable | 674,450 | 673,475 | −0.145% |

At 10,000 entries, allocated bytes decrease 1,624,832→1,305,344 (−319,488) in
both placements before and after mutation; reserved pool bytes decrease by the
same amount. Private slot bytes decrease by 240,384 before and 241,152 after.
These measures overlap and must not be added. At 100 entries, pre-mutation
allocated/pool bytes decrease 12,288; post-mutation allocation/pool totals equal
baseline, while private slot bytes still decrease 3,328. Every logical backing
extent and management Wasm/stable capacity is unchanged. The smaller slots save
allocation within those extents; this is not a claim that resident or peak memory
falls by those byte counts.

Some unaffected u64 rows improve because the shared physical arrangement changes;
the screen does not isolate every source of those savings. The raw measured
costs are retained without page-charge normalization. IC sequence Principals have
8-byte payloads; all lengths are exercised natively for representation correctness.
The IC reviewer found no blocker in the fixture, scoping, typed calls or analysis.
Full data: [sequence comparison](evidence/comparison-sequence-object-only.json) and
[all sequence rows](evidence/instructions-sequence-object-only.csv).

## Rejected fixed-wire and Map policies

The original attempt advertised `FIXED_SIZE = Some(30)`, which also inherited the
object width and switched Principal Map packing/fanout. Its authorization wins
were real, but ordinary Map regressions disqualify it. Two generic branch policies
then passed the narrow Principal screen but failed independent fixed-key screens.
None remains in runtime source:

| Historical variant | Rejection |
| --- | --- |
| Fixed canonical capability alone | Retained 1,024-entry hit +75.63%, replacement +46.28%; stable 40-entry hit batch +5.01%. |
| Every fixed key wider than 16 capped at 32 branch separators | Independent width-64 screen: retained clear32 +9.97% with 1,024-byte values; clear/refill controls also regress. |
| Only fixed widths 17–32 capped at 32 separators | Independent 98-case boundary screen: 564/3,822 samples increase; stable 600-entry fixed30 get +123.67%, fixed32 +123.59%. Width16/33/64 controls are exactly equal. |

The narrow Principal fixture could not establish generic branch-policy safety.
The metadata lane's committed
[blanket report](../metadata/principal-branch32-report.md) and
[boundary report](../metadata/principal-tier-report.md) preserve their larger
matched screens. Own focused results and source patches remain in
[fixed-wire rejection](evidence/comparison.json),
[blanket focused result](evidence/comparison-geometry32.json),
[narrow focused result](evidence/comparison-geometry-tier32.json), and adjacent
runtime patches. These are evidence archives, not legacy adapters. Peer commits and exact report/summary
hashes are pinned in [rejected-peer-screens.json](evidence/rejected-peer-screens.json).

The IC reviewer identified an exact affine fit for the rejected retained hit:
`delta(1) = 160000 − 11043`, `delta(32) = 160000 − 32 × 11043`. The measured
PocketIC 16 replica charges 5,000 instructions for each of sixteen 4 KiB pages
in a first-accessed 64 KiB Wasm region; a dirty transition can add another 80,000.
This supports a tracking-cost interpretation, but there is no page-count
telemetry. No real cost is subtracted or normalized away; the single-call
regressions remain rejections. Pinned sources, binary provenance and the warning
against applying newer replica metering to this release are in the independent
[IC metering review](../ic-migration/IC-METERING.md).

## Provenance, validation and limits

Pinned compiler is `nightly-2026-10-15`; native target is
`x86_64-unknown-linux-gnu`. Builds use six jobs, incremental and dev/test debug
off, and cleared native Rust flags. Canonical `build-app.py` builds wasm64 with
the repository SIMD profile, thin LTO and one codegen unit. Final-artifact and
typed Candid checks pass. Each complete build freezes and verifies a source
manifest and retains toolchain/artifact metadata.

| Artifact/tool | SHA256 |
| --- | --- |
| Auth/map baseline Wasm | `99eed4be146d6f0e6d0a9607dcd2afbcc41cc6d9f3875492ff9653a97e3b7ea1` |
| Selected auth/map Wasm, 966,165 bytes | `6c1f998d38c0c94d2219cad04a522a6dc6674412c18b4c3583e77d743939915f` |
| Sequence baseline Wasm, 876,971 bytes | `5a1f5218d40dba786fc6faf676815bfa5268b7ff36265914437e1cfa829880b8` |
| Sequence candidate Wasm, 876,933 bytes | `6cf32224568cae4dd36b6771086e46d7cdff8b1127254c64e64436a1d22c6849` |
| Selected Principal source | `dba246a30e9a640676707605430d9869c892d827c53f695b83fe652a699b2657` |
| Auth/map Rust runner | `a7f26d7947e0972d774e8bf5b70205ace2c478c71dbd0c0daf7d099406fba3a0` |
| Sequence Rust runner | `1512577340fced534d22228a0883a3c48b6fa88dc4ed75a7bd7506283e1587a2` |
| PocketIC server 16.0.0 | `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` |

The native SDK coverage comprises 34 Store tests, 26 Collections unit tests,
eight bounded-codec tests, four packed-Map tests and three Principal collection
tests, plus the two ordinary typed service probes. The Principal feature also
compiles without default derive features. Formatting and whitespace checks pass.
The native counts are correctness/path evidence only. Logs are retained losslessly
as `.log.gz`, with original hashes in `evidence/log-archives.json`. Exact commands,
test groups and log hashes are in [native-object-summary.json](evidence/native-object-summary.json).
The source-only candidate is commit
`7233fe312c77a45fe4779bc0da91881fc4494001`. Full selected/rejected artifact hashes,
source manifests, changed-file hashes and unchanged Map/runtime-prefix proofs are
in [selected-source-and-artifacts.json](evidence/selected-source-and-artifacts.json).
The final source guards still match the checkout after both builds. The baseline
sequence wrapper restored the sole runtime file byte-for-byte on exit. No native
or shared-target builds remain active in this lane.

All completed/failed IC launches reap owned servers and remove temporary runtime
state. Later runs use the parent-authorized short `icrustmem/tmp/p1-*` path.
Earlier setup failures are preserved: a borrowed PathBuf in the runner compile,
an overlong Unix socket path and Candid tuple-return flattening. Every completed
auth comparison uses the same corrected runner. One native command selected a
filter unintentionally and another named a nonexistent target; corrected complete
runs are separately retained and used for the validation claims.

The evidence qualifies the stated fresh prototype layouts and workloads. It does
not qualify old-layout upgrades, universal Principal performance, a future
fixed-wire Map profile or the cause of historical Telemetry increases. No
transport, authorization semantics or async-CDK machinery changes. The parent
will run the frozen integrated compilation, architecture, recovery and ordinary
operation gates before acceptance.
