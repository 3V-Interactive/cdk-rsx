# Tripwire receive iteration and detached publication — 30 October 2026

The selected receive-plus-publication combination completes matched Heavy16
with **576,414,532 fewer instructions (0.700239%) and 1,152,829,064 fewer
charged cycles (0.334716%)** than the accepted round-two runtime. Work, traffic,
latency, page charges and grown memory remain exact. Installed Wasm is
**3,659,913 bytes**, 10,733 above fresh control (0.294121%), within the
approximately 2% budget. Only validated receive iteration and detached-row
publication are selected; generated fixed writes and both streaming variants
are rejected and excluded from product source.

| Complete replicated workload plus ordinary maintenance | Instructions | Included page instructions | Charged cycles | Decision |
| --- | ---: | ---: | ---: | --- |
| Accepted round-two control / fresh control | 82,316,839,464 | 42,200,160,000 | 344,419,837,928 | Control |
| Direct fixed-write codegen | 82,318,369,464 | 42,200,160,000 | 344,422,897,928 | Reject |
| Validated receive iteration | 82,286,804,588 | 42,200,160,000 | 344,359,768,176 | Accept |
| Detached-row publication | 81,770,459,808 | 42,200,160,000 | 343,327,078,616 | Accept |
| Initial multipart streaming | 82,698,118,508 | 42,469,600,000 | 345,182,396,016 | Reject |
| Flat multipart streaming | 82,418,562,791 | 42,189,600,000 | 344,623,284,582 | Reject |
| Selected receive + publication | **81,740,424,932** | **42,200,160,000** | **343,267,008,864** | **Accept** |

Page instructions are already included in the instruction totals. Finished
replicated entries and ordinary maintenance are included; discarded query work,
aborted DTS and scheduler-only work are outside that total. Completed independent
audits check all 1,648 shards and 44,252 recorded entries per audited run, reconcile
cycles with zero residual, and rehash source archives and outputs. See the
[fresh-control comparison](../../experiments/2026-10-30-tripwire-round3/review/fresh-control-matched-comparison.json),
[codegen comparison](../../experiments/2026-10-30-tripwire-round3/review/codegen-matched-comparison.json),
[receive](../../experiments/2026-10-30-tripwire-round3/review/receive-matched-comparison.json),
[state-copy](../../experiments/2026-10-30-tripwire-round3/review/state-copy-matched-comparison.json)
and [initial streaming](../../experiments/2026-10-30-tripwire-round3/review/streaming-matched-comparison.json)
comparisons, plus the final
[flat](../../experiments/2026-10-30-tripwire-round3/review/streaming-flat-matched-comparison.json)
and [combined](../../experiments/2026-10-30-tripwire-round3/review/combined-matched-comparison.json)
audits. The combination has its own full measurement; its total is not inferred
by adding standalone savings.

| Image / installed SHA-256 prefix | Factory / SDK | Raw compiler Wasm bytes | Installed canonical Wasm bytes |
| --- | --- | ---: | ---: |
| Prior accepted `89c6f4fe6a9b` | `9c58a3e8` / `5f59c5b6` | 3,537,635 | 3,648,656 |
| Fresh control `6160b8fb71eb` | `c58f99e2` / `ca57c291` | 3,538,159 | 3,649,180 |
| Codegen `6d0df8b1120a` | `f60ed8b8` / `08d68794` | 3,538,833 | 3,649,854 |
| Receive `b827bbeb67a9` | `49225d7f` / `d0e53afc` | 3,537,548 | 3,648,569 |
| Publication `b1cef1bcdcc3` | `8567ee73` / `ca57c291` | 3,548,983 | 3,660,004 |
| Streaming `8669fb73065e` | `4305fc0f` / `6f9b0805` | 3,541,439 | 3,652,460 |
| Flat streaming `6954751d95f6` | `403ef79b` / `87586913` | 3,541,660 | 3,652,681 |
| Combined `12f01f912ba7` | `4851c084` / `d0e53afc` | 3,548,892 | 3,659,913 |

The [previous report](bench-2026-10-30-tripwire-optimization.md) preserves the
original control identity. The fresh checkout's source descends from that
accepted runtime through documentation/evidence changes; its relocated build
has a different hash and 524 additional installed bytes. A fresh full run
reproduces instructions, cycle ledger, traffic, work, latency and capacity
exactly. Comparisons use this freshly qualified control. Full raw/installed
hashes and build-source receipts are in the
[codegen](../../experiments/2026-10-30-tripwire-round3/review/codegen-canonical-review.json)
and [receive](../../experiments/2026-10-30-tripwire-round3/review/receive-canonical-review.json)
canonical audits. The other artifacts have separate
[publication](../../experiments/2026-10-30-tripwire-round3/review/state-copy-canonical-review.json),
[streaming](../../experiments/2026-10-30-tripwire-round3/review/streaming-canonical-review.json),
[flat](../../experiments/2026-10-30-tripwire-round3/review/streaming-flat-canonical-review.json)
and [combined](../../experiments/2026-10-30-tripwire-round3/review/combined-canonical-review.json)
audits. Receive is 611 installed bytes below fresh control; publication adds
10,824 bytes (0.296615%). Both fit the approximately 2% budget.

All independently audited full runs finish 18,000 roots and 1,200 children: **19,200
workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600
dispatches, 360,000 frames and 1,024 verified canonical blocks**. Traps, rejected
ingress and reoffered frames remain zero. Traffic remains 2,428 peer calls /
23,367,143 charged request bytes, 856 self calls / 42,704 bytes, and 33,696 actual
reply bytes. Model time remains 29.4 seconds; root p50/p95/max remains
4.8/12.6/19.8 seconds. Workflow and queue latency also match. Fleet grown
Wasm/stable capacity remains 269,484,032/0 bytes. Simulated IC time is not wall
throughput; capacity is not live payload size.

Receive replaces repeated typed fixed-header opening with direct scalar reads
behind a private validated-row capability. Complete external geometry,
principal lengths, boolean representation and monotone data bounds are checked
before iteration/admission. Compiler-derived scalar offsets retain one typed
layout; synchronous ownership and checked payload selection remain. The
[source review](../../experiments/2026-10-30-tripwire-round3/review/receive-source-review.json)
and [170-test native receipt](../../experiments/2026-10-30-tripwire-round3/receive/native-summary.json)
cover malformed suffixes, all 48 width codes, principal boundaries, default
Reactor and application recipes. `reactor_receive` saves 30,036,076 non-page
instructions; timer execution adds 1,200. The entire net cycle saving is twice
the instruction saving under unchanged captured pricing.

Detached publication replaces existing-row whole-value insertion with a guarded,
callback-free update and owning-field swaps. All fallible loans/lookups precede
mutation; displaced owners drop after guards release. Fresh/missing-row
insertion and the complete Task value remain intact. Engine Data representation,
memory versions and accounting are unchanged. Its
[188 native checks and compiled proofs](../../experiments/2026-10-30-tripwire-round3/review/2026-10-30-state-copy-result.md)
cover failure/Drop ordering, recovery, migration and seven graphs. The full
saving is timer non-page work. Local exact catalog hooks agree with control;
that diagnostic does not qualify IC KEEP or replace drain rules.

Codegen's native checks and compiled inspection pass, and its target encoder
shrinks from 743 to 508 body bytes. Nevertheless, the complete run adds
1,530,000 non-page instructions and 3,060,000 cycles, all in timer execution,
while installed size grows 674 bytes. It is rejected. Outlining changes are
observed, but no candidate instruction profile proves a cause. The
[result and WABT evidence](../../experiments/2026-10-30-tripwire-round3/review/2026-10-30-codegen-result.md)
keep static code size separate from measured runtime cost. The scalar-offset
prerequisite remains independent of that rejected builder optimization.

The bounded [control profile](../../experiments/2026-10-30-tripwire-round3/review/2026-10-30-bounded-profile-findings.md)
validates 15 profiling on/off entries, 2,400 admitted roots and eight instruction
profiles with reconciled exclusive function/block/API ledgers. Origin-map and
some stack details remain truncated: complete physical-stack, Rust-inline and
source-line attribution are unavailable. This diagnostic prefix does not
represent whole-application performance or justify removing scheduling checks.

Both streaming variants preserve bytes and pass 181 native checks each, but
fail the whole-workload objective. Initial streaming adds 381,279,044
instructions / 762,558,088 cycles, including 269,440,000 additional page
instructions. Flat streaming adds 101,723,327 instructions / 203,446,654 cycles
despite saving 10,560,000 page instructions. Both independent audits pass. The
[initial result](../../experiments/2026-10-30-tripwire-round3/review/2026-10-30-streaming-result.md)
and [compiled flat review](../../experiments/2026-10-30-tripwire-round3/review/streaming-flat-wasm-review.json)
distinguish observed shared-Call layout/stack changes from unproved causal
attribution. No ordinary Wire/RRts performance win is claimed.

The exact [selected union](../../experiments/2026-10-30-tripwire-round3/review/combined-source-review.json)
is factory `4851c0849387d9cd8a1d151bc5707a93398c2498`, SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, installed SHA-256
`12f01f912ba783fd001a8644b2d5a657cdf496f911b3d869cd8f24f5cf842e7a`.
Its [186-check native gate](../../experiments/2026-10-30-tripwire-round3/combined/native-receipt.json)
passes. Actual
[IC qualification](../../experiments/2026-10-30-tripwire-round3/final-qualification/qualification.json)
passes five Fourcans lifecycle checks on that same Heavy image, including
drained KEEP, history/replay, new work and pending-work rejection/resumption.
A separate callback image `b24be8a02990…` passes 15 checks and expected
Reactor/mapper/handler trap counts 1/1/2; its narrower recovery scope does not
replace the Heavy or application lifecycle run.

Persisted record fields are unchanged, but SDK `SCALAR_OFFSETS` changes the
tooling fingerprint used by compiler-class admission. The fresh `ca57c291`
control/state-only catalog `5f69e9fc…` differs from receive/combined `d0e53afc`
catalog `a38fcd69…`. The [catalog proof](../../experiments/2026-10-30-tripwire-round3/review/combined-catalog-review.json)
shows only the tooling context input changed: state-only shares the control
class, and combined shares accepted receive's class. Old `ca`→`d0` cross-KEEP
remains unqualified and its saved class is rejected. No alias, compatibility
waiver or legacy adapter was added; this prototype uses fresh installs.
Same-image KEEP proves only the final image's own lifecycle, not old-class
compatibility.

All runs use frozen PocketIC `6a9a75ad…`; current IC source research remains
separate from that binary.
