# Compact Tripwire codec and variant rows — 29 October 2026

The later [Stage C message-byte result](bench-2026-10-29-tripwire-message-bytes.md)
has its own source and capture pins. The A/B measurements below remain frozen.

The two completed stages reduce Tripwire Heavy16 instructions by **5.9852%**
and cycles by **10.7892%** against its frozen packet control. Stage B Tripwire uses
**9.0833% fewer instructions than matched Stage B Wire**, while costing
**3.8477% more cycles**. Worst root receipt-to-completion is **600 ms slower**;
root p50/p95, workflow latency, complete work and grown memory match.

| Complete workload plus normal maintenance | Instructions | Included heap-page instructions | Included heap-page cycles | Other instructions by subtraction | Cycles charged |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original packet Tripwire | 90,207,425,197 | 45,600,320,000 | 91,200,640,000 | 44,607,105,197 | 419,634,857,394 |
| Stage A: compact codec | 86,850,614,108 | 43,760,560,000 | 87,521,120,000 | 43,090,054,108 | 397,495,200,216 |
| Stage B: compact codec + variant rows | **84,808,319,769** | **43,165,360,000** | **86,330,720,000** | **41,642,959,769** | **374,359,683,538** |
| Original Wire | 93,458,955,224 | 47,055,600,000 | 94,111,200,000 | 46,403,355,224 | 368,624,822,448 |
| Matched Stage B Wire | 93,281,376,994 | 48,283,200,000 | 96,566,400,000 | 44,998,176,994 | 360,489,265,988 |

Page instructions and their cycles are already included in the totals. Other instructions
include Wasm and system APIs. Matched Wire itself improves total instructions
by 0.1900% and cycles by 2.2070% against original Wire. Its page cost rises
1,227,600,000 instructions (**2.6088%**), offset by 1,405,178,230 fewer other
instructions. These aggregate captures do not attribute each page event to an
individual object or field.

Stage A was measured first with the original 114-byte transport rows, padded
principals, Response/Event origins and retained storage intact. It removes
per-message framing and compiles scalar positions plus cumulative payload ends:
`F + 4 × max(V − 1, 0)` fixed bytes, with the final end inferred from the exact
source length. Named getters stay constant time; selected bytes remain lazy or
borrowed and copy directly into their final retained destination.

Only after Stage A passed did Stage B move origin into Request/Notify variants
across Tripwire, Wire and retained state. Generated rows occupy 114/37/29/97/29
bytes for Request/Reply/Expired/Notify/Event, with one checked table scan and no
per-frame index. Publication also drops its unused origin. Producer/address/kind/
route checks, expiry, accepted-prefix ordering and exact retry snapshots remain
preserved. Principals on business frames still occupy 30 bytes each.

| Isolated change | Instruction reduction | Cycle reduction |
| --- | ---: | ---: |
| Original Tripwire → Stage A | 3.7212% | 5.2759% |
| Stage A → Stage B | 2.3515% | 5.8203% |
| Original Tripwire → Stage B, total | 5.9852% | 10.7892% |

| Charged traffic | All request bytes, including methods/self calls | Peer request subset, including methods | Actual reply bytes | Signed ingress bytes |
| --- | ---: | ---: | ---: | ---: |
| Original packet Tripwire | 81,294,895 | 81,252,391 | 111,096 | 5,053,888 |
| Stage A Tripwire | 67,417,660 | 67,374,956 | 33,696 | 4,261,888 |
| Stage B Tripwire | 48,366,732 | 48,324,028 | 33,696 | 4,261,888 |
| Original Wire | 27,563,962 | 27,521,158 | 48,254 | 3,091,888 |
| Matched Stage B Wire | 19,783,562 | 19,740,758 | 48,254 | 3,091,888 |

Stage B's isolated 23,135,516,678-cycle saving is exactly 4,084,588,678 fewer
instruction cycles plus 19,050,928,000 fewer request-byte cycles. Calls, fixed
execution fees, replies and ingress match Stage A. Stage B Tripwire still sends
2.4479× Wire's peer bytes, explaining its higher cycle charge despite fewer
instructions. The [complete cost comparison](../../experiments/2026-10-29-tripwire-compact/reviews/stage-b-comparison.json)
reconciles all five captures with zero residual, using captured Normal Application
13-node prices: 2 cycles/Wasm64 instruction, 5M/execution, 260k/call pair,
1000/request or actual reply byte, and ingress 1.2M + 2000/signed-envelope byte.
Reply allowances are settled after refunds; ingress bytes are inferred exactly
from those fees.

Every audit passes with 18,000 roots, 1,200 children, 19,200 workflows, 594,000
steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000
protocol items and 1024 verified canonical blocks. There are no recorded traps,
rejected ingress or reoffered frames. Complete model time is 29,400 ms and fleet
grown Wasm/stable memory is 269,484,032/0 bytes for every capture.

Root p50/p95 is 4800/12,600 ms throughout. Maximum is 19,200 ms for original
Tripwire and both Wire controls, versus 19,800 ms for Stage A/B Tripwire.
Workflow p50/p95/max is 4800/11,400/18,600 ms and queue delay is 600/600/1200 ms
throughout. Final peer calls are 2428 Tripwire and 2434 Wire; including self calls,
3284 and 3292. Model time is not host wall throughput or a mainnet capacity
prediction; grown memory is address high-water, not live payload or resident RAM.

The [frozen packet controls](bench-2026-10-29-tripwire-packets.md) retain recorded
factory `4f60af6a7cae5ae68aab0ac7b1db33059c474760`, consolidated as `a5417109`,
and SDK `09e68c714fa7966704d2d776df4d7e89a9091efc`. Stage A is factory
`98534b453104890c534132b38c8785d20baa0eb0`; both Stage B builds are factory
`f756fca53a40f6271bf0b5d22ac0e1d1d769f6b1`. A/B use fixed SDK
`4847007fcd6bd95c41b98a179f3affe77cf065d4` and measured PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Current IC source research is separate from that measured executable.

| Installed artifact | Wasm SHA-256 | Build receipt and exact source |
| --- | --- | --- |
| Original Tripwire | `b0b376ffede2583af3415664d3e807fabebbb3fa24c5f0d047d70d17035d912c` | [Manifest](../../experiments/2026-10-29-tripwire-packets/evidence/packet/manifest.json), [source](../../experiments/2026-10-29-tripwire-packets/evidence/source-archive.json.gz) |
| Original Wire | `f897844375f458494e915634959ab14a8aec7e657f9ae0efcc8ee4b20c77a4c1` | [Manifest](../../experiments/2026-10-29-tripwire-packets/evidence/wire/manifest.json), [source](../../experiments/2026-10-29-tripwire-packets/evidence/source-archive.json.gz) |
| Stage A Tripwire | `066e09fd6ba90b4bedd672b78da835ad0f92aff50ad659947e67e79e3b901537` | [Manifest](../../experiments/2026-10-29-tripwire-compact/evidence/a/manifest.json), [source](../../experiments/2026-10-29-tripwire-compact/evidence/a/reactor_cell.source-archive.json.gz) |
| Stage B Tripwire | `7b325efa05752e12aa3a70031d76b2bee9730211552ba374e85d4c055d4c2d81` | [Manifest](../../experiments/2026-10-29-tripwire-compact/evidence/b/manifest.json), [source](../../experiments/2026-10-29-tripwire-compact/evidence/b/reactor_cell.source-archive.json.gz) |
| Stage B Wire | `86699d8e110a7986aad48c2981249650dcf026402a2610c6c8b83b2dab655d09` | [Manifest](../../experiments/2026-10-29-tripwire-compact/evidence/wire-b/manifest.json), [source](../../experiments/2026-10-29-tripwire-compact/evidence/wire-b/reactor_cell.source-archive.json.gz) |

Independent audits verify 1648 compressed/raw shards per capture, unchanged
source during builds/runs, complete work and actual cycle events. Exact completed
trace indexes retain local raw-shard paths and hashes for
[original Tripwire](../../experiments/2026-10-29-tripwire-compact/reviews/raw-indexes/original-tripwire.completed-index.json.gz),
[original Wire](../../experiments/2026-10-29-tripwire-compact/reviews/raw-indexes/original-wire.completed-index.json.gz),
[Stage A](../../experiments/2026-10-29-tripwire-compact/reviews/raw-indexes/stage-a.completed-index.json.gz),
[Stage B Tripwire](../../experiments/2026-10-29-tripwire-compact/reviews/raw-indexes/stage-b-tripwire.completed-index.json.gz)
and [Stage B Wire](../../experiments/2026-10-29-tripwire-compact/reviews/raw-indexes/stage-b-wire.completed-index.json.gz).
Finished replicated entries include ordinary maintenance; discarded queries and
scheduler capacity stay separate. Native checks, actual callback/recovery,
KEEP/storage fixtures and compact receipts are indexed in the
[experiment](../../experiments/2026-10-29-tripwire-compact/README.md).

The independent [100-method build receipt](../../experiments/2026-10-29-tripwire-compact/methods-100/build-summary.json)
is pending whole-endpoint behavior/instruction and macro selection qualification.
Its SDK candidates are outside these A/B results.
