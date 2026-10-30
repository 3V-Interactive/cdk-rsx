# Compact Tripwire integers and stack-backed admission — 30 October 2026

The selected combination completes matched Heavy16 with **378,670,545 fewer
instructions (−0.457909%) and 6,150,626,090 fewer charged cycles (−1.754462%)**
than the fresh control. Work, calls, simulated latency and grown memory remain
exact. Its installed Wasm is **3,648,656 bytes**, 0.049659% above the fresh
control and 0.1234% above the prior 3,644,159-byte image, within the working
±2% size budget.
The 4,048-byte chunk policy and split-owner representation were rejected and
are excluded from this combination.

| Complete replicated workload plus ordinary maintenance | Instructions | Included page instructions | Charged cycles | Instructions / cycles vs control |
| --- | ---: | ---: | ---: | ---: |
| Fresh control | 82,695,510,009 | 42,319,040,000 | 350,570,464,018 | — |
| Checked copier inline | 82,561,390,153 | 42,319,040,000 | 350,302,224,306 | −0.162185% / −0.076515% |
| Batch-selected integer widths | 82,565,737,400 | 42,200,160,000 | 344,917,633,800 | −0.156928% / −1.612466% |
| Normalized stack-backed ingress | 82,570,242,489 | 42,319,040,000 | 350,319,928,978 | −0.151480% / −0.071465% |
| Combined, including generic stack encoder | **82,316,839,464** | **42,200,160,000** | **344,419,837,928** | **−0.457909% / −1.754462%** |
| 4,048-byte retained chunks, rejected | 83,294,601,418 | 42,924,960,000 | 351,768,646,836 | +0.724455% / +0.341781% |
| Split shared owner, rejected | 87,257,872,663 | 46,209,280,000 | 359,695,189,326 | +5.517062% / +2.602822% |

Page instructions are already included, never added to the instruction column.
These totals cover finished replicated entries and maintenance; discarded query
work is separate, and aborted DTS or scheduler-only instructions are outside
this trace scope. Each independent audit checks all 1,648 raw/gzip shards and
reconstructs the captured cycle balance with zero residual. See the
[control](../../experiments/2026-10-30-tripwire-optimization/review/fresh-control-raw-audit.json),
[inline](../../experiments/2026-10-30-tripwire-optimization/review/sdk-matched-comparison.json),
[width](../../experiments/2026-10-30-tripwire-optimization/review/encoding-matched-comparison.json),
[ingress](../../experiments/2026-10-30-tripwire-optimization/review/ingress-matched-comparison.json),
[combined](../../experiments/2026-10-30-tripwire-optimization/review/combined-matched-comparison.json),
[rejected-chunk](../../experiments/2026-10-30-tripwire-optimization/review/packets-matched-comparison.json)
and [split-owner](../../experiments/2026-10-30-tripwire-optimization/review/owner-matched-comparison.json)
receipts. The separately measured combination earns its own result; summing
standalone savings would overstate its instruction improvement by 10,489,440.

| Image | Raw compiler Wasm bytes | Installed canonical Wasm bytes | Charged peer request bytes |
| --- | ---: | ---: | ---: |
| Fresh control | 3,535,824 | 3,646,845 | 28,760,428 |
| Copier inline | 3,533,420 | 3,644,441 | 28,760,428 |
| Integer widths | 3,541,417 | 3,652,438 | 23,367,143 |
| Ingress | 3,533,505 | 3,644,526 | 28,760,428 |
| Combined | 3,537,635 | 3,648,656 | 23,367,143 |
| Rejected chunks | 3,535,807 | 3,646,828 | 28,760,428 |
| Rejected split owner | 3,548,201 | 3,659,222 | 28,760,428 |

“Installed” is the canonical transformed image supplied to PocketIC, distinct
from compiler output. The fresh control is factory `4287cf9c` / SDK `74b4e6c`,
installed SHA-256 `793174b35135577e30fa1dd0e6d897d00356f25b6728adc737009dd400db7b57`.
Its relocated build differs from the prior `ae002304` image, including source
path/address layout. A fresh complete run reproduces the prior instructions,
function/page totals, cycle ledger, traffic, work, latency and memory exactly;
all comparisons above use that new control. The
[identity analysis](../../experiments/2026-10-30-tripwire-optimization/review/fresh-control-identity.json)
and [matched audit](../../experiments/2026-10-30-tripwire-optimization/review/fresh-control-matched-comparison.json)
preserve this distinction.

The combined traffic reduction is **5,393,285 peer request bytes (18.7525%)**.
These charged peer bytes include method names; arguments alone are 23,330,723
bytes. The 42,704 self-request bytes, 33,696 actual reply bytes and 4,261,888
signed ingress bytes remain unchanged. The cycle saving reconciles exactly to
5,393,285,000 fewer transmission cycles plus 757,341,090 fewer execution cycles;
all other components match. Captured Normal/13-node pricing charges two cycles
per Wasm64 instruction and 1,000 per transmitted byte. These are separate fees.

Every run completes 18,000 roots and 1,200 children: **19,200 workflows, 594,000
steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000
frames and 1,024 verified canonical blocks**, with zero traps, rejected ingress
or reoffered frames. Calls remain 2,428 peer and 856 self calls. Complete model
time is 29.4 seconds; root p50/p95/max is 4.8/12.6/19.8 seconds. Workflow and
queue latency also match. Grown fleet Wasm/stable memory after drain remains
269,484,032/0 bytes. Model time is simulated IC time, not a wall-clock or mainnet
throughput claim; grown capacity is not live payload size.

The three retained changes remove work within their original boundaries:

- [Copier inline](../../experiments/2026-10-30-tripwire-optimization/sdk/README.md):
  factory `6807e264`, SDK `fa4477a4` adds one inline annotation to the checked
  slice copier. Actual
  [iterator disassembly](../../experiments/2026-10-30-tripwire-optimization/review/sdk-frame-list-static-review.json)
  removes the five out-of-line copier calls. All 134,119,856 saved instructions
  are non-page work; bytes and bounds remain exact. Its native gate passes 99
  tests/doctests.
- [Integer widths](../../experiments/2026-10-30-tripwire-optimization/encoding/NATIVE.md):
  factory `a1216972`, SDK `74b4e6c` chooses one 1/2/4/8-byte sequence/ID width
  and 1/2/4-byte reader width per batch. Full integer domains, exact principal
  tails, expiry and cumulative payload bounds remain available. The complete
  gain includes 118,880,000 fewer page instructions; receive non-page work rises
  83,027,011 while timer non-page work falls 93,918,132. Wider-value performance
  is unmeasured. Its native gate passes 63 Reactor and 36 Fourcans tests,
  including the unchanged 75-case, 4,324-byte application producer corpus.
  One stale fixture length assertion was corrected; the initial failure is
  preserved. This replaces the outer peer byte contract for fresh installs;
  there is no old-byte reader or runtime schema registry.
- [Ingress normalization](../../experiments/2026-10-30-tripwire-optimization/ingress/README.md):
  factory `1fb8676b`, SDK `74b4e6c` avoids temporary owned Nats and retains the
  owner's native receipt through reply encoding. Arbitrary-width external Nats,
  validation/error order, owner admission and exact public bytes remain intact.
  Its 125,267,520-instruction saving is non-page work; native gates pass 65 tests.
  The combination uses SDK `StackEncoded<10>` / `encode_stack` in place of the
  standalone application's ten-byte reply owner.

The [4,048-byte chunk experiment](../../experiments/2026-10-30-tripwire-optimization/packets/README.md),
factory `1e523c3a` / SDK `74b4e6c`, passes native ownership/admission tests but
adds 605,920,000 page instructions despite removing 6,828,591 non-page
instructions. Receive and transport-reply page costs rise 219,360,000 and
392,400,000 respectively. It is rejected; the combined candidate retains the
ordinary 65,520-byte chunk bound.

The [split-owner prototype](../../experiments/2026-10-30-tripwire-optimization/packets-owner/README.md),
factory `73cbc111` / SDK `5ea57ab4`, retains that chunk bound but places counted
metadata and its immutable element buffer in separate Nyxus allocations. Native
and physical/catalog checks pass, but complete Heavy16 adds 3,890,240,000 page
instructions and 672,122,654 non-page instructions. Transport replies alone add
3,331,011,732 instructions, including 3,179,200,000 page instructions. It is
rejected and unmerged. Its different persisted pointee layout has no IC KEEP
or old-layout compatibility qualification. The
[argument-parts streaming note](../../experiments/2026-10-30-tripwire-optimization/encoding/STREAM-FEASIBILITY.md)
remains read-only feasibility research, with no implementation or benchmark claim.

The measured combination is factory
`9c58a3e8339656e9016a00bb55665a6a255290e6`, SDK
`5f59c5b6d464869ff4b0b7f900ed3320c77f2e00`, installed SHA-256
`89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60`.
Its [composition proof](../../experiments/2026-10-30-tripwire-optimization/combined/source-composition.json),
[169-test native gate](../../experiments/2026-10-30-tripwire-optimization/combined/native-summary.json),
[canonical build audit](../../experiments/2026-10-30-tripwire-optimization/review/combined-canonical-review.json)
and [independent raw audit](../../experiments/2026-10-30-tripwire-optimization/review/combined-raw-audit.json)
verify 996 archived source receipts and 18 outputs with no source mutation,
trace drops, truncation or cycle residual.

Fresh [callback qualification](../../experiments/2026-10-30-tripwire-optimization/callback/qualification.json)
on the same factory/SDK passes 15 recovery/retry/KEEP checks and all four
intended callback traps (Reactor/native mapper/handler counts 1/1/2). Its
prepared callback fixture SHA-256 is
`8d9cb73b6859629a23f9461bf5fe48a4dcf6d8e21f14cf2e9797f3d06a37e1ae`,
separate from the Fourcans Heavy image. That fixture qualifies transport/native/
handler recovery; its scope does not include the Fourcans public stack-backed
admission endpoint. All Heavy runs use frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`;
current IC source research remains separate from the measured binary.

Later SDK `ca57c291` changes only `docs/initpath.md`; these measurements remain
on the exact `5f59c5b6` source and artifacts.
