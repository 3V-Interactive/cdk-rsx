# Native Cell value-root: mixed IC screens

The frozen Cell value-root candidate is **rejected as a standalone throughput
change**. It reduces complete-entry
instructions by 3.9123% on the exact short Fourcans workload, but both ordinary
and observed variants require 25 feed plus drain rounds instead of 20. This result is an
instruction saving together with a short-run completion/latency regression, not
a throughput improvement. A separately authorized single ordinary full-eight
exploratory run also costs fewer cycles but takes more rounds and has higher
latency. The candidate remains unselected; no canonical rebuild, lifecycle gate
or merge follows from these results.

## Matched short result

Every run finishes 1,800 root and 120 child workflows, 59,400 visits, 18,000
logical endpoint deliveries, 2,760 blocks and 36,000 wire frames. All workflow
waits, delivery queues, physical handlers and scheduler/callback permits drain to
zero. Ingress rejections, traps, failed workflows/calls and cleanup callbacks
are zero. The ordinary harness's existing canonical-block/certificate checks
pass. These successful counts do not substitute for recovery/KEEP qualification.

| Metric | Phase-four control | Cell candidate | Change |
| --- | ---: | ---: | ---: |
| Complete-entry observer instructions | 109,746,636,650 | 105,453,059,981 | −3.9123% |
| Feed plus drain rounds, ordinary and observed | 20 | 25 | +5 |
| Simulated workload time | 12,000 ms | 15,000 ms | +25% |
| Physical batches, ordinary and observed | 525 | 502 | −23 |
| Ordinary IC cycles charged | 243,800,592,020 | 235,026,573,865 | −3.5989% |
| Returning observed entries | 3,324 | 3,302 | −22 |
| Ordinary p50 admission-to-completion | 9,600 ms | 10,800 ms | +1,200 ms |
| Ordinary p95 / maximum | 10,800 / 10,800 ms | 12,000 / 13,800 ms | +1,200 / +3,000 ms |

Whole returning-entry Counter0 totals include receive, timer/self-call
processing, workflows/reducers/blocks, ACK and callbacks, plus the small matched
observer overhead. Original function bodies and data/memory/table/import
definitions remain unchanged by instrumentation. Ordinary cycle charges are
separate IC accounting; they are not instruction counts. Native timing ratios
are also a separate measurement and cannot project RRT throughput.

## Entry composition and tail

The observer uses 164 `reactor_turn` entries instead of 175, saving 4.807 billion
instructions in that label. Mean turn cost increases from 487.811 to 491.218
million, so fewer budget-limited turns do not mean each turn becomes cheaper.
Timer-executor entries increase from 28 to 44 and cost another 410.072 million;
receive entries decrease from 525 to 502 while their total rises 100.033 million.
These composition changes explain where the aggregate moves; they do not isolate
the getter or prove a scheduling cause. All entry deltas and per-round raw series
are in the [packet](qualification/native-cell-root-short-ic-2026-10-19/receipt.json).

The ordinary control completes every workflow in round 19 and drains ACKs in
round 20. The candidate has 1,879 completed in round 21, 1,900 in round 22,
1,916 in round 24 and all 1,920 in round 25. The regression includes unfinished
workflows, rather than only post-completion ACK cleanup. Ordinary task attempts
are identical at 20,280; scheduler turns change 201 to 204, instruction yields
175 to 163 and packing improves from 68.57 to 71.71 frames per physical call.
A finite short trace can rank differently from the full workload; this result
does not establish that the slower tail persists at full scale.

## Full-eight ordinary exploratory result

One authorized full-eight ordinary run reused the same provisional Wasm without
recompilation. Every configuration field matches the existing phase-four control,
and all 11 ordinary harness source hashes match before and after execution.
Exactly 18,000 root plus 1,200 child workflows, 594,000 visits, 180,000 logical
endpoint deliveries, 27,600 blocks and 360,000 wire frames finish. Both controls
and candidate pass existing canonical-block/certificate checks and finish with
all workflow, event, transport, physical-handler and callback tails zero, and no
traps, rejections or failed workflows/calls.

| Full-eight ordinary metric | Phase-four control | Cell candidate | Change |
| --- | ---: | ---: | ---: |
| Feed plus drain rounds | 217 | 225 | +3.6866% |
| Simulated workload time | 130,200 ms | 135,000 ms | +4,800 ms |
| Post-feed drain time | 112,200 ms | 117,000 ms | +4,800 ms |
| Physical batches | 4,610 | 4,254 | −356 |
| IC cycles charged | 2,627,581,502,115 | 2,508,966,368,896 | −4.5142% |
| p50 admission-to-completion | 111,600 ms | 119,400 ms | +7,800 ms |
| p95 / maximum | 124,200 / 127,200 ms | 129,600 / 132,000 ms | +5,400 / +4,800 ms |

No whole-entry instruction observer was run at full scale. The cycle saving
cannot be relabeled as an instruction saving. The full trial does not reverse
the short throughput ordering, although its relative total-round regression is
smaller. Packing increases from 78.09 to 84.63 frames per batch, scheduler turns
fall from 1,848 to 1,740 and instruction yields from 1,830 to 1,723; task attempts
remain exactly 202,800. These are observations, not proof of the scheduler cause.

Candidate process wall time is 170.479 seconds and its measured replica-execution
host interval is 160.492 seconds, versus 180.541 and 169.757 seconds for the
reused control. Shared host load prevents interpreting these elapsed times as
an isolated speedup. The simulated workload and completion latency remain slower.
No further full, observer, canonical or lifecycle run was launched.

The [full-eight receipt](qualification/native-cell-root-full8-ic-2026-10-19/receipt.json)
archives both raw results, exact launch/configuration and harness provenance,
per-round final tails, audit code, logs and the comparison. It references the
short packet for the frozen source, provisional build and artifact provenance.
The prepared artifacts and warm build target are retained.

## Source and build boundary

Candidate source is `37f90357`, the frozen runtime change `23257306` applied alone
to phase-four main `e44b8efd`. The rejected singleton replacement runtime is
absent. `Cell::slot` keeps typed descriptor/current-allocation admission and
reads the admitted live retained bytes directly, avoiding a second Cell payload
copy in the control-header cache. Kind/schema/owner/liveness, current root,
allocation identity/flags, range and complete native-slot checks remain. Owning
mutation, multiplicity, disposal, layout and upgrade contracts are unchanged.

The native author archives a 336-process measured matrix and a separate 24-process
sanity screen of the exact final freeze, because test/tracer-only changes produce
a different binary. Six focused authority/coherence/replacement tests and locality
compilation pass at the frozen source. This IC artifact is independently compiled;
those host ratios are not treated as this Wasm's performance evidence.

Control is the canonical phase-four build from `3a2c1606`, Wasm SHA-256
`7008dad6af2541132faa95e36f46649290cddf9ad9ac5ecdae8feb49d257e08e`.
All 334 captured source paths exist. Exactly five reviewed code/test/forwarding
files and the approved Python builder refactor differ. All endpoint, DTO,
serializer, generated JSON/build and Cargo feature inputs match the control.
The frozen interface manifest derives 328 unchanged-file hashes from the saved
canonical source snapshot and verifies all seven control artifacts. All 334
candidate source files stay unchanged through compilation. The source-input
closure is explicitly reviewed; matching exports is not a Candid type proof.

The provisional builder omits the native application/descriptor compilation and
reuses the saved DID. It publishes an explicitly unqualified build receipt and
`SCREEN_SHA256SUMS`, with no canonical marker. Wasm SHA-256 is
`2896319a6e252a1a863e4448c3cd36ed55cccc0fb5174bf0e97383ef76a11b1b`;
the observed artifact is
`329ef6c6f072e4f3bed6e521a21f60969d0c95f2501f96827b71917378563cda`.
The DID is byte-identical to control. A selected candidate still requires fresh
canonical native DID equality and the full behavioral/lifecycle gates.

The saved phase-four short observer and fresh ordinary control are reused.
All 12 diagnostic harness files and four observer source inputs match. The
current instrumenter also reproduces the saved observer Wasm and DID byte for
byte, directly validating the common transformation. PIC is the same pinned
16.0.0 binary. Both candidate manifests verify 15 artifact/provenance hash records.

## Motoko comparison and experiment cost

Motoko Takt's `Engine.advanceVia` bounds the fresh data and then assigns
`node.data`; coordinated preparation similarly checks `dataFits` before replacing
it (`src/Engine.mo`, commit `b7d42910`, lines 318 and 561 onward). Those ordinary
managed reads/assignments do not introduce the Rust Store's Cell control-header
payload cache. Removing that redundant copy is therefore a Rust implementation
choice, not a reason to change immutable payloads, admission, retry identities,
workflow ordering or any delivery/recovery guarantee. This screen supports lower
whole-entry instruction cost, while its slower short tail prevents claiming that
the implementation choice improves application throughput yet.

The provisional build took 349.446 seconds using 16 jobs, both checksum/content
freshness settings and the exclusive warm `sdk-app-target`. Native application
compilation was omitted; the Wasm application compile remained CPU-active with
compile-time contract hashing. An initial sparse-workspace metadata preflight
failed in 0.164 seconds before compilation; expanding checkout paths fixed it
without source changes. The failure log and receipt are archived separately.

Ordinary and observed candidate processes took 17.733 and 18.258 seconds;
measured replica-execution host intervals were 13.163 and 13.478 seconds. The
reused fresh ordinary control process took 16.628 seconds with a 12.017-second
execution interval. These wall times share a machine with other work and are
not an isolated host-speed comparison. Simulated IC time, process wall, execution
host time and compilation time remain separate.

The [receipt](qualification/native-cell-root-short-ic-2026-10-19/receipt.json)
archives raw compressed results, exact settings/count/tail audits, per-entry and
per-round comparisons, frozen source/interface review, verbose Cargo provenance,
publication marker, commands, packaging code and observer structural evidence.
Prepared artifacts and the assigned warm build target remain available. No
expensive gate was launched automatically from this result.
