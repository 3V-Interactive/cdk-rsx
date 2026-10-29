# Tripwire input and final-storage qualification

[Benchmark report](../../benchmarks/bench-2026-10-29-tripwire-path.md),
[exact comparison](comparison.json), [compute fixture](../../../bench/protocols/tripwire-path/README.md)
and [storage fixture](../../../bench/protocols/tripwire-storage/CONTRACT.md).

## Three separate measured source sets

| Cohort | SDK source | Original result directory | Recorded calls |
| --- | --- | --- | ---: |
| Zero-initialized compute | `392ad8626d4167fec3d5c0eef7b8b658300174a1` | `/dev/shm/tripwire-path-20261029/results/run1` | 384 |
| Direct-initialized compute | `78fa70be4f30663a993804c944f2c03675e966b9` | `/dev/shm/tripwire-path-20261029/results/uninit1` | 384 |
| Final Nyxus/Hylix storage | `fe0bd48d72c939c81a5babd545b6d72027561d87` | `/dev/shm/tripwire-path-20261029/results/storage1` | 180 |

The factory receipt commit is `c09ceced2ad9475122d36ce0e414b52992c235d1`, distinct
from each SDK revision. Canonical wasm64 builds use pinned nightly 2026-10-15,
opt level 3, thin LTO, one codegen unit and panic abort. IC Wire is the unchanged
published 0.7.21 dependency. SDK, fixture and host changes are not relabelled as
measurements of current source.

Compute records three profiles × eight sizes × eight repetitions × two codecs
per cohort, plus two excluded startup calls. Its full-copy profile prepares all
bytes before a length/three-byte consumer; it does not hash or scan the body as
an application algorithm. Reject and prefix access remain separate tables.
Source-copy counts are source-level expectations checked by native SourceSpy
tests, not measured IC syscall counters. Every timed reply field is validated.

Storage records twenty first inserts (one per engine/size/codec), 160 replacements
(eight each), and two excluded startup uploads. First insert means the domain ID
is absent, not globally cold memory or codec state. Every stored byte is read
back outside the upload trace. The twelve additional lifecycle checks cover
same-artifact KEEP, completed replacement followed by trap rollback, and business
rejection preserving the old owner for each engine and codec. Neither these
checks nor the compute cohorts qualify RRT or cross-revision compatibility.

## Review and execution scope

- [Compute runtime review](review/runtime-review.md) independently audits all
  768 compute traces, payload digests, summaries and source/output receipts.
- [Storage runtime review](review/storage-runtime-review.md) audits 180 upload
  traces, full readback, twelve lifecycle checks and the exact storage source set.
- [API/ownership review](review/code-review.md) and [IC boundary review](review/ic-review.md)
  distinguish main-memory allocation from stable streaming and its charged work.
  Historical [Nyxus](review/nyxus-design.md) and [stable](review/stable-design.md)
  design notes are retained without rewriting their earlier proposals.

Root-owned logs are inside the packet. The initialized-span Tripwire run passes
36 checks: thirteen bounds, six generated-message, eleven owned-read tests and
six doctests, including four compile-fail lifetime examples. The later focused
bounds run passes sixteen cases, overlapping the prior thirteen and adding three
slice cases; it is not sixteen additional distinct tests. Hylix ownership passes
twelve tests. Each storage codec feature passes its one native owner integration
test. Compute fixture native feature tests and host oracle checks are retained
separately. The initial storage native failure from an ambiguous integer used
with `saturating_sub`, then the corrected passing run, are both preserved.

Complete instruction totals already include recorded heap-page charges. Stable
fees are not all present in `page_access_instructions`; total-minus-heap is not
a pure CPU measurement. Native checks are not actual IC performance evidence.

## Exact host and archive boundary

All six canonical artifact directories and their source archives are preserved
byte-for-byte. Verification checks 2,370 archived source records and 108 output
records before packaging. Frozen build manifests retain original absolute paths.
They are not rewritten to point into the packet or to claim a new build.

Baseline `run1` pins nineteen host files. Its exact closure was recovered from
`/dev/shm/tripwire-path-20261029/baseline-host`, including the older README and
contract text describing zero initialization. Candidate `uninit1` pins nineteen
files separately. The actual runner/oracle code is unchanged between those
compute cohorts; their documentation and SDK source identities remain distinct.

Storage's canonical guest archives captured older host scripts. Before its first
run, the host was corrected for Wire records with null prototypes and expanded
to pin its full seventeen-file closure. The guest images were unchanged. The
actual run's `sources.json` and `actual-host/storage1` capture those patched
scripts, while the canonical archives retain the older copies. Two generated
runtime files no longer present at the live path are preserved from the baseline
snapshot after exact hash/length agreement with each run's pins. The preservation
receipt records each copy's original path and recovered location.

## Packet and checksums

The [packet](evidence/packet.tar.xz) contains:

- `artifacts/{wire,tripwire,uninit-wire,uninit-tripwire,storage-wire,storage-tripwire}`:
  complete raw/prepared images, official tools, source archives and build receipts;
- `results/{run1,uninit1,storage1}`: every result, row stream, order, trace shard,
  raw/compressed trace receipt, cycle receipt, inspection, lifecycle and shutdown;
- `actual-host/<run>/...`: every exact pinned host source, including generated
  runtime files, and `logs/`: original build/native/host/run logs and failures;
- `review/`: independent reviews and historical design notes; preservation and
  comparison metadata, report and reproduction helpers.

The three 320,847,376-byte PocketIC executable copies are excluded. Their lengths,
verified SHA-256, original locations, server receipts and clean shutdown records
remain. Measured server: PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Each owned temporary directory was removed after shutdown.

[File inventory](evidence/files.json), [checksums](evidence/SHA256SUMS),
[preservation verification](evidence/preservation.json) and compact original
results under [evidence/results](evidence/results/).

## Reproduce or inspect

Extract `packet.tar.xz` into a fresh directory to inspect frozen inputs. Existing
absolute receipts qualify the original artifacts only. For a new execution,
select the intended SDK revision and the corresponding fixture snapshot from its
canonical source archive, prepare locked offline dependencies, then follow that
fixture's canonical build, native layout export and runner instructions into new
artifact/result directories. Use the preserved matching host closure and the
pinned server. Do not substitute current SDK source for an earlier result.

`preserve.mjs` performs read-only artifact/source/host-pin/trace verification and
copies evidence to a fresh staging directory; it does not build or execute guests.
`compare.mjs` regenerates machine summaries and the benchmark report from the
preserved result JSON. Raw rational means, minima, maxima, byte counts and first
observations remain available in `comparison.json` and the original results.
