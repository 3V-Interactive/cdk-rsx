# Typed Tripwire contracts and preserved RRT bytes — 30 October 2026

The selected implementation completes Heavy16 with **82,695,510,009 instructions**,
**0.0757% fewer than frozen Stage C**, while preserving its exact traffic, work,
latency and memory. Independent reconstruction of every captured cycle charge
has zero residual.

| Complete workload plus ordinary maintenance | Stage C | Initial typed usage, rejected | Selected typed usage |
| --- | ---: | ---: | ---: |
| Instructions | 82,758,138,650 | 83,003,300,813 | 82,695,510,009 |
| Included page instructions | 42,319,040,000 | 42,513,280,000 | 42,319,040,000 |
| Included page-cycle component | 84,638,080,000 | 85,026,560,000 | 84,638,080,000 |
| Other instructions by subtraction | 40,439,098,650 | 40,490,020,813 | 40,376,470,009 |
| Charged cycles | 350,695,721,300 | 351,186,045,626 | 350,570,464,018 |

Page costs are already included. The selected saving is exactly **62,628,641
instructions and 125,257,282 cycles**; all other cycle components match Stage C.
All three captures send 28,803,132 request bytes including methods/self calls,
of which 28,760,428 are peer bytes and 28,724,008 are peer arguments. Actual
reply bytes remain 33,696 and signed ingress bytes remain 4,261,888. This stage
preserves [Stage C's byte reduction](bench-2026-10-29-tripwire-message-bytes.md).

Work remains 18,000 roots, 1,200 children, 19,200 workflows, 594,000 steps,
202,800 attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000 protocol
items and 1,024 verified canonical blocks, with zero traps, rejected ingress or
reoffered frames. Peer/self-inclusive calls remain 2,428/3,284; complete model
time remains 29,400 ms. Root p50/p95/max is 4,800/12,600/19,800 ms. The original
**600 ms root-maximum regression** against the packet controls remains.
Workflow and queue latency also match; grown fleet Wasm/stable memory remains
269,484,032/0 bytes. These are simulated IC time and logical grown memory.

The initial `b8` usage candidate regressed 0.2962% and was rejected. Matching
all 2,428 receive calls localized one extra readonly 64 KiB region per call to
virtual source-window length/copy dispatch. Three `#[inline]` annotations let
the compiler call the known checked slice copier directly, preserving every
range check, lifetime, layout and wire byte. The first length-only experiment
was stopped as **partial, not qualification**, after disassembly proved the
copy dispatch remained. The [localization](../../experiments/2026-10-29-tripwire-typed/reviews/usage-peer-page-localization.json),
[partial receipt](../../experiments/2026-10-29-tripwire-typed/inline-one-partial.json),
[corrected source/static proof](../../experiments/2026-10-29-tripwire-typed/reviews/usage-inline2-static-review.json)
and [final comparison](../../experiments/2026-10-29-tripwire-typed/reviews/usage-inline2-comparison.json)
preserve that distinction. Instruction effects qualify the combined typed
SDK, usage migration, caller-order hardening and inlining change.

Fresh controls protect the ordinary Wire paths:

| Fresh SDK `b8` workload | Instructions | Included page instructions | Charged cycles | Against frozen SDK `484` control |
| --- | ---: | ---: | ---: | --- |
| Default RRT Wire | 93,281,376,994 | 48,283,200,000 | 360,489,265,988 | All counters and cycles exact |
| Hylix | 370,092,289,418 | 52,755,120,000 | 917,787,615,855 | Instructions/work/traffic/latency/memory exact; +92 storage cycles |

The [Wire audit](../../experiments/2026-10-29-tripwire-typed/reviews/usage-wire-comparison.json)
and [Hylix audit](../../experiments/2026-10-29-tripwire-typed/reviews/hylix-b8-comparison.json)
verify 1,648 and 1,920 raw/gzip shards respectively, both with zero cycle
residual. Hylix storage fees are 11,029,985 versus 11,029,893; every other cycle
component matches. These actual `b8` images contain no linked Tripwire source-window
functions. The later annotations are not represented as new Wire/Hylix runs.
Selected Tripwire is 11.3483% lower in instructions and 2.7515% lower in cycles
than this fresh RRT Wire control, while sending more peer bytes.

The [API](https://github.com/Neutrinomic/cdk-rsx/blob/74b4e6c93212dd927525aeb70a293509b557fb8d/docs/tripwire.md) provides typed `Nested` and bounded
`List` views/Args, exact original-source windows, direct fixed-record indexing,
and monotone variable-item metadata admission before child reads. Selected
limits, bool and UTF-8 validation remain lazy. Known children encode directly
into final destinations with checked length/pointer publication. No child
`Vec`, owned message reconstruction, unchecked mode, runtime schema registry or
transmitted descriptor is introduced. The maintained
[producer migration](../../../rrt/bench/fourcans/src/protocol.rs) matches all
75 frozen producer recipes, totaling 4,324 bytes, on old/new native producers.
[Source/native evidence](../../experiments/2026-10-29-tripwire-typed/reviews/usage-source-native-review.json)
and [SDK evidence](../../experiments/2026-10-29-tripwire-typed/reviews/typed-source-native-review.json)
cover the 122-test/doc foundation; the corrected annotations add a guarded
31-test gate. The [actual callback receipt](../../experiments/2026-10-29-tripwire-typed/final-callback-54d/qualification.json)
passes 15 recovery/retry/KEEP checks and observes the intentional Reactor,
native-mapper and handler traps at counts 1/1/2.

The separate authenticated-order fixture is frozen at factory
`c20304fe7cb28cf47bd5e79a1fbe4e766b20b2e4`, SDK
`b8a844092dc47fa36fc7d3065d0a3fdb03d05c07`. Its 256 timed calls use eight
counterbalanced repetitions per cohort, two separate codec images and one
excluded warmup each; 27 functional probes preserve state on refusal.
The [independent audit](../../experiments/2026-10-29-tripwire-typed/reviews/typed-results-v2-review.json)
checks every raw trace, native request hash, flat reply hash and independent
total/tax/selection/digest/revision oracle.

| Items | Fixed full-call instruction change versus Wire | Variable full-call instruction change versus Wire |
| --- | ---: | ---: |
| 1 | −14.54% | −14.67% |
| 8 | −14.64% | −13.85% |
| 32 | −14.69% | −11.86% |
| 128 | −12.76% | −6.06% |

Early rejection saves 33.9–65.8% instructions. These results include 80,000 fewer
page instructions per full call; variable 128-item non-page work rises 1.97%.
The byte/cycle tradeoff matters: at 128 items, fixed requests grow
802→2,743 bytes and variable requests 3,344→6,049 bytes. Their actual charged
cycles rise **38.34%/34.17%**, because larger signed ingress outweighs the
instruction savings. These frozen `b8` fixture results are not a blanket claim
about typed full-list scans or a new measurement of the selected SDK.

The separate [selected-SDK row matrix](../../experiments/2026-10-29-tripwire-typed/final-bench-54d/qualification.json)
passes 330 calls: 60 smoke calls and 270 matrix calls across Tripwire, Wire and
Candid, with three excluded warmups. Against Wire, full typed iteration
(`case13`) saves 26.43% whole-call instructions at 512 rows, but costs **4.23%
more at 1,024 and 43.72% more at 4,096**. Count-only admission (`case14`) uses
about 165,046 instructions and saves 75.79%/76.88%/88.13% at those counts.
The [matrix table](../../experiments/2026-10-29-tripwire-typed/final-bench-54d/matrix-table.csv)
and [raw index](../../experiments/2026-10-29-tripwire-typed/final-bench-54d/raw-trace-index.json)
retain the scope and byte/page/cycle results. Typed selection helps early
admission; full scans of large lists retain a measured cost tradeoff.

The selected Heavy artifact is factory
`74097538053e61286544fc120b5d3518e52181f0`, measured SDK
`54d7c40cd69aaa6d0c97fa84f780515a500a6c03`, installed Wasm
`ae0023042551eaec4a45bb153853d0147716d5db9d9c73463e956e03b85b03ae`.
All captures use frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`;
captured Normal/13-node pricing charges two cycles per Wasm64 instruction.
The integrated SDK is now `74b4e6c93212dd927525aeb70a293509b557fb8d`;
its later changes affect documentation and two test files only, with
[no runtime implementation delta](../../experiments/2026-10-29-tripwire-typed/integration-source-scope.json).
This does not rename the measured `54d7` artifact.

The [manifest](../../experiments/2026-10-29-tripwire-typed/evidence/usage-inline2/manifest.json),
[exact source archive](../../experiments/2026-10-29-tripwire-typed/evidence/usage-inline2/reactor_cell.source-archive.json.gz),
[launch](../../experiments/2026-10-29-tripwire-typed/evidence/usage-inline2/launch.json),
[complete result](../../experiments/2026-10-29-tripwire-typed/evidence/usage-inline2/result-packet.json.gz),
[trace audit](../../experiments/2026-10-29-tripwire-typed/reviews/usage-inline2-trace-audit.json),
[cycle ledger](../../experiments/2026-10-29-tripwire-typed/reviews/usage-inline2-cost.json)
and [archive hashes](../../experiments/2026-10-29-tripwire-typed/evidence/usage-inline2/SHA256SUMS)
retain source/build/run identity without compiled binaries. The artifact audit
verifies 994 source inputs, 24 outputs, 19 canonical hashes and zero aliases;
the final raw audit checks all 1,648 shards. Compact evidence also preserves
the rejected [initial usage](../../experiments/2026-10-29-tripwire-typed/evidence/usage-b8/archive-receipt.json),
[fresh Wire](../../experiments/2026-10-29-tripwire-typed/evidence/wire-b8/archive-receipt.json)
and [Hylix](../../experiments/2026-10-29-tripwire-typed/evidence/hylix-b8/archive-receipt.json)
captures. Current IC source research remains separate from the frozen measured binary.
