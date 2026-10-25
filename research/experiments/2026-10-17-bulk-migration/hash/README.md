# Hash conversion and owned batches

Selected SDK source: `1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b`.
Baseline: `1eadee26811bbee62521ae24abee52154adda695`.
This is the isolated Hash lane; the parent owns the integrated SDK gate.

The accepted implementation admits a frozen HashMap source once, reads the
selected value directly, and omits a redundant destination membership probe.
Destination writes use ordinary `put` in the original cursor order. Public
`extend_batch` owns at most 64 inputs before borrowing its scoped writer and
calls ordinary inserts in input order. It amortizes that borrow only. There is
no grouped destination writer, sorting, geometry change, new normal-operation
metadata/check, pool transfer, journal, or compatibility path.

The initial grouped implementation was correct but changed allocation history
and caused real later-operation regressions. It and the attempted narrow-write
and profile policies are rejected. Their exact source patches and emitted raw
measurements remain archived. [Research](research.md) records the primary sources
and the reasoning; [source-chain/README.md](evidence/source-chain/README.md)
describes reconstruction.

## Actual IC result

The final gate ran the same typed `pocket-ic=16.0.0` client against both frozen
artifacts. Eight independent servers received disjoint source cohorts. Each
cohort compares migration from an identical V1 snapshot, then separate fresh V2
construction. No baseline result was copied from a different runner. All 480
rows passed their response assertions: 120 source cohorts, 6,552 comparisons,
and 4,080 equal allocation/backing comparisons. Fixed, variable, reference and
ordinary collision profiles cover 100/10k/100k entries, both placements and three
fresh trials. Pure full-hash collision chains cover 100/1,000 entries. Additional
0/1/32 populations exercise small conversions and mixed batches.

Every one of the 120 migration instruction prefixes is lower. At the largest
population, all three trials give these identical prefix counts:

| Profile | Population | Retained: baseline → candidate | Change | Stable: baseline → candidate | Change |
| --- | ---: | ---: | ---: | ---: | ---: |
| `u64` values, `u32` → `u64` | 100,000 | 2,639,122,129 → 1,638,331,504 | −37.921% | 3,632,279,998 → 1,951,541,741 | −46.272% |
| Variable bytes, append one byte | 100,000 | 9,325,081,952 → 8,185,620,852 | −12.219% | 10,326,699,624 → 8,483,499,257 | −17.849% |
| Eight keys per full hash | 100,000 | 4,597,424,148 → 3,064,451,178 | −33.344% | 5,616,335,629 → 3,354,541,901 | −40.272% |
| Shared Blob reference values | 100,000 | 7,730,937,723 → 6,614,385,387 | −14.443% | 8,606,904,019 → 6,796,829,856 | −21.030% |
| All keys share one hash | 1,000 | 1,267,314,962 → 488,128,067 | −61.483% | 1,474,705,929 → 556,909,310 | −62.236% |

The prefix begins at post-upgrade entry and stops in root binding after
conversion, activation and source cleanup. It includes the conversion machinery
and payload work, but excludes pre-upgrade, compilation and the lifecycle tail.
Ordinary operation counters cover the complete root read/write body and exclude
Candid decode/reply. The binding prefix is not a complete management-install
instruction count. Set migration is an adoption control: its identity stays unchanged, while
the fixture's empty HashMaps still convert. It is not evidence of a HashSet
rebuild optimization.

All 2,352 later query and update-executed-read comparisons are exactly equal,
including hit/miss at repetitions 1/32 and first-256/full scans. Ordinary mutation
comparisons are 1,200 equal and 240 numeric Set cases higher by six instructions
(worst +0.00626%). Public batch comparisons are 2,040 lower, 216 equal and 144
reference cases slightly higher (worst +0.0394%). Fresh builds are 94 lower,
eight equal and 18 reference cases slightly higher (worst +0.0352%). These small
residuals are retained. This is not a zero-regression or universal speedup claim.
No later-operation tracking-region step remains in the final candidate.

Raw management-install charged cycles are measured immediately before/after
`upgrade_eop_canister`, with no observer calls between: 110 comparisons lower,
10 higher. They are not converted into instructions. The IC peer found a pinned
source path for full/reduced compilation charging and checkpoint reset of the
expected-compiled-module set. The peer’s [pinned source review](../ic/compilation-charge-review.md)
records the exact lines and source hashes. It is a possible explanation for cycle variation
with identical binding prefixes. Cache/checkpoint state was not observed, so no
individual outlier is attributed or normalized, and no universal complete-cycle
saving is claimed. All raw samples, including higher ones, are in
[qualification.json](evidence/qualification.json).

A separate [matched first-V2 control](cold-control.md) uses 12 independent fresh
servers, with no earlier V2 installation or snapshot restore before the measured
upgrade. Each artifact/profile has three fresh trials, all identical. For the
worst-outlier profile (retained adopted Set10k), candidate charged cycles are
0.762218% lower; for retained fixed100k they are 11.107308% lower. This adds a
controlled complete-charge comparison for those profiles while retaining all
original outliers and the limit on attributing their cache/checkpoint state.

The full/smoke matrix disables the replica's instruction/install-code and
heap-delta rate-limiting flags. Per-execution instruction, page and memory limits
remain unchanged; the [IC constraints review](../ic/ic-constraints.md) pins the
flag mapping and rate-credit mechanism. A separate default-configuration control passed 16 rows at
100 entries for fixed/variable values in both placements after 256 actual
read-only update messages before each upgrade, outside its measured interval.
Those messages advance real rounds without changing logical source contents.
The immediate and idle-time/tick attempts that hit install rate limits remain
archived. This small control does not establish a default-configuration 100k
install limit.

## Boundaries and recovery

The maximum static input control owns
`[([u8; 512], [u8; 4096]); 64]` (294,912 Rust bytes) through the bound module and
canonical 1 MiB Wasm stack. Both placements and three trials passed Map and Set
first/duplicate insertion, exact key/value byte verification and whole-message
trap rollback. The batch path saves about 1,640 instructions versus successive
scoped calls on this control; allocation/backing metrics are equal.

A separate 12-case control traps immediately after complete conversion,
activation and source cleanup. Both placements, fixed/variable/reference maps
and 100/10k populations restore the exact V1 executable, root information,
resource metrics and both backing capacities; all V1 values and a follow-up
insert pass. Native encoder failure tests cover an in-flight late batch error.
There is no actual-IC early/mid-converter trap in this lane.

Native qualification passes 50 tests plus a compile-fail check for array size 65.
Tests cover Eq representatives, Map last-value and Set duplicate/cursor semantics,
collisions, reopen/resume with small budgets, exact reference ledger counts,
aliases, snapshot rollback, and nested children created during conversion.
The nested test verifies 49 shared target children remain callable after cleanup;
its exact inbound counts are not separately asserted. Actual IC variable checks
verify every entry's length and checksum; native variable tests compare complete
payload bytes. The maximum fixed control compares all bytes on IC.

The native 10k/budget-256 path probe records hashes 30,039 → 10,039, key decodes
20,117 → 10,117 and memory borrows 103,280 → 34,109. All 58,260 writes, 4,654,139
written bytes, grows and allocated totals match the baseline. These are source
path/allocation evidence, not IC performance measurements. Full-hash cursor
resume can still rescan collision-chain prefixes across bounded turns; no
linear-time claim is made for repeated tiny collision turns.

## Frozen attribution and reproduction

[final-attribution.json](evidence/final-attribution.json) verifies all baseline
runtime source bytes against `1eadee2`, identical fixture bytes and generated DID,
six changed runtime files, both native/Wasm root compilations per final artifact,
canonical preparation and Candid/export checks. The toolchain is the workspace
`nightly-2026-10-15`; all final Wasms are memory64 with the canonical memory
profile and SIMD flags. The official PocketIC16 binary SHA256 is
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

| Artifact/receipt | SHA256 |
| --- | --- |
| V1 Wasm | `4f0fb79e833be399198697101253ee2a722500d10b313c18e40bbf9bdb3adbe3` |
| Baseline V2 Wasm | `7d6bab45a12a7d95ba61f1f39a3d2ed473b0f1cdbb3f9c113daa1964ae826d82` |
| Candidate V2 Wasm | `766c7f6918a444d37e54da416e190e6fde3d52584e76fc1dfe328de105135f4d` |
| Runtime inventory | `f2a72f91b543cb575bd2a104a82a6f9836195377e1c0c300e682aed82d46cfad` |
| Full raw IC JSON | `57c6cc9783478197607dbcc025f42f062674a56f3ac2025ccc26af35b807d8ea` |
| Default-config raw IC JSON | `7e8588f5a6a9fdab4e3fe9a054457cd9475aeac426d940c26356791ef0da3a3a` |
| Maximum fixed control | `0a2e9ea756d1d90ee0e6d4ee54ceebe3da02eaaf0a62dbe06f43980a4895a862` |
| Post-cleanup rollback | `13b4345287ade350bd41c7a6a9399b5674dbe696d9c92488c57a55e3c23b46bb` |

Raw large receipts and logs are stored losslessly as `.gz`; the archive manifest
records compressed and original SHA256 values. Wasms, binaries, target caches and
runtime state are not committed. See [reproduce.md](reproduce.md) for exact
commands. The separate canonical bench change is `c9e0488`; it inventories and
times mixed/new/duplicate arrays of 1/4/16/32/64 for both Hash families. The parent
owns its integrated standard-catalog measurements and global documentation.
