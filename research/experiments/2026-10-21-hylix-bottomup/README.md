# Selected MAIN: Hylix bottom-up insertion

Runtime `691ea2f9` integrates the exact Map implementation from `5a9cee40`.
One read-only search retains the leaf and ancestor suffix needed to absorb splits; provider
loans end before encoding or publication. Persisted capacities, full-node
extents, Arena/WorkingSet and Storage APIs are unchanged. Smaller leaves,
prefix/extent APIs, dense controls and SIMD changes remain unselected.

## Actual MAIN qualification

| Complete Heavy16 metric | Selected Hylix `4698ffea` | Protected Nyxus `43e09f4f` |
| --- | ---: | ---: |
| Instructions, including maintenance | 382,011,879,541 | 105,264,785,076 |
| Rounds | 66 | 49 |
| Admission p50 /p95 /max, s | 21.0 / 29.4 / 33.0 | 4.8 / 11.4 / 18.6 |
| Root receipt p50 /p95 /max, s | 22.2 / 30.0 / 34.8 | 4.8 / 12.6 / 19.2 |
| Physical calls | 1,995 | 2,434 |
| Included heap-page instructions | 61,634,880,000 | 61,367,040,000 |
| Grown heap /stable bytes | 269,484,032 /285,736,960 | 269,484,032 /0 |
| Same-artifact lifecycle | PASS 5/5 | PASS 5/5 |

Versus [previous removal MAIN](../2026-10-21-hylix-encoded-removal/README.md),
Hylix saves **9,393,370,959 instructions (2.40%)** at
66 rounds. Admission changes **+0.6/+0.6/+1.2s**, receipt
**0/+0.6/+1.8s**, stable capacity **+6,225,920 bytes**.
Final MAIN matches the selected `5a9cee40` comparison vectors and configuration;
its complete cycle charge is **670 higher**, so cycle equality is not claimed.

Both final artifacts use matched Heavy16 on pinned PocketIC `1fc9e6f5` and the
frozen v1 host: 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000
endpoint messages, 360,000 frames and 27,600 blocks, with zero errors. Nyxus
retains 14 audit /67 workload vectors,
25,091 replicated rows except sequence IDs, across 48 raw comparison groups. Query equality is
outside that claim. Fresh native suites pass **345 checks**: SDK 176+30 docs and
RRts 134+five docs, with **958 source guards unchanged**.

- [Independent final audit](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/independent_final_audit.json)
- [Final dual-engine audit and protection](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/final_core_aggregate.json)
- [Hylix comparison](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/hylix_comparison.json)
- [Native review](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/native_review.json)
- [Integration source review](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/source_review.json)
- [Compact identities and review hashes](selected-main.json)

Complete instructions include maintenance and memory fees; queries, aborted DTS
and scheduler-only accounting are excluded. Exported fees cover heap only; the
residual is not pure CPU. Capacities are grown logical memory, not live data/RSS.
The cooperative 500M body threshold does not cap finalization. Historical IC probes retain their
own exact source/artifact scopes.

## Separate tradeoffs and closed work

The older ascending-map probe uses three maps, 753 measured calls and 15 loading
noops recorded separately without subtraction. Bottom-up costs **3.09% more at
300k total rows** and **35.90% fewer at 3M**; individual operations are mixed.
These are separate probe artifacts, not a new final-MAIN map measurement.
[Mutation results](../2026-10-21-hylix-map-mutation/results.md).

| Unselected screen | Complete Heavy16 instructions /rounds | Lifecycle |
| --- | ---: | --- |
| Shape-preserving insertion + leaf prefixes | 385,380,186,301 /66 | PASS 5/5 |
| Bottom-up insertion + leaf prefixes | 382,888,534,880 /70 | Not run |
| Dense-fast cache controls | 393,455,396,610 /69 | Not run |

The audited existing leaf-prefix 300k artifact saves **3.04%** and uses
**21,823,488 stable bytes** versus 41,025,536; several reads/single transfers
regress. Its separate 3M screen saves 6.55%/46.87% instructions/capacity, but
Heavy16 is +0.033% at 68 rounds. The layout remains unselected.
[Exact 300k audit](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/leaf-prefix-review.json).

The repetition capture failed a host assertion before its planned trace ticks.
Its partial receipt, query inspection and fresh snapshots from all 16 canisters
do not qualify the planned two-tick repetition comparison or cache savings.
Class-fit stopped before implementation. Population fixtures
reached preparation/native/host checks; canonical Wasm/IC runs were cancelled.
All further experiments are cancelled. [Capture receipt](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/repetition-capture.json)
and [batch closure](../../benchmarks/heavy16/evidence/2026-10-21-bottomup/batch-closure.json).
