# Independent existing-profiler review

**PASS for diagnostic attribution, not an ordinary performance improvement.**
The existing `instruction-profile` feature on unchanged admission-aligned RSX
source identifies workflow-step and completion bodies as the largest measured
areas. Root acquisition/finalization spans are much smaller. These spans still
include Store work, allocation, codecs, observer work and incurred heap charges;
they do not isolate CPU or identify hot Rust functions.

Artifact `a98c4bd6757980a682cef7dd90dd82e00b4860d242ebf5396896745c0f838739`;
result SHA256 `454d6b7bca12aec059e7cc4edfb1e626682d8df9f4efdbc6404e4a67b70ef141`.
The [raw run](../2026-10-19-page-locality/runs/rrt-compute-profile-500m-complete)
uses the same server `1fc9e6f5`, 16 canisters, 500M cooperative cutoff, default
DTS and complete-trace accounting as ordinary `af2eb51d`. Canonical build receipt
records 245.3843s; run receipt records 158.0101s. Feature instrumentation is the
only compiled source/settings change.

| Native finished replicated entries | Instructions | Included heap charges |
| --- | ---: | ---: |
| Diagnostic primary, 63 rounds | 390,638,664,519 | 70,117,360,000 |
| Ordinary publication/maintenance tail, 2 rounds | 8,169,582 | 7,120,000 |
| Diagnostic complete, 65 rounds | 390,646,834,101 | 70,124,480,000 |
| Ordinary control complete, 64 rounds | 386,486,115,834 | 69,843,600,000 |

Observed complete instructions rise **1.07655%**; the different round/packing
outcome means this is observer disturbance, not a fixed correction to subtract
from every span. Both complete exactly 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 deliveries, 360,000 accepted frames and 27,600 blocks.
The diagnostic has 2,382 peer batches, zero reoffered frames/errors/traps, 1,024
verified sampled blocks and sixteen final certified tips 1724. Its final
workflow, transport, callback, permit and runnable state drains; Store debt is
false before and after the normal tail.

| Existing operation body, primary only | Calls | Inclusive instructions |
| --- | ---: | ---: |
| WorkflowStep | 970,800 | 208,327,019,639 |
| WorkflowCompletion | 178,800 | 53,534,394,815 |
| Process | 360,000 | 35,030,308,961 |
| Receive | 2,382 | 15,719,678,325 |
| WorkflowReadiness | 245,879 | 10,091,643,509 |
| Prepare | 2,382 | 4,380,642,852 |
| Finish | 2,382 | 3,692,226,748 |
| Fanout | 1,200 | 241,533,001 |
| WorkflowNativeReply | 0 | 0 |

Across these operations, entry+exit spans sum to **9,151,750,370** instructions
(2.343% of primary). Bodies sum to 331,017,447,850; 50,469,466,299 primary
instructions lie outside those measured spans. The source's benchmark operation
wrappers open separate synchronous root scopes and do not invoke one another;
this operation sum excludes the nested phase counters. It is not a general
profiler exclusivity guarantee for arbitrary application callbacks.

`WorkflowCommand` is **161,915,054,210** instructions nested within WorkflowStep.
It must not be added to the 208.327B body. The 46.412B difference includes other
driver work within that body. The 970,800 interpreter invocations exceed the
594,000 completed visits; this is a useful multiplicity target, not proof that
the extra invocations are unnecessary. `ControllerTurn` is an enclosing phase
at 338,577,860,560. Peer Wire encode/decode phases total 5,491,248,995 (1.406% of
primary), which does not cover every application/block/saved-value codec.

The [reproducible independent auditor](profile-audit.py) checked 694 frozen build
inputs, 46 host/run guarded inputs, artifact/manifest/server hashes, all 44,367
raw trace rows and per-file/fleet primary+complete totals. It validated sorted
in-bounds page ranges, dirty subsets, every `80000*(access64+dirty64)` charge,
query exclusion, tail subtraction, exact work/closure, and every profile delta
against raw before/after snapshots. [Exact audit output](profile-audit.json)
contains all operation/phase/function totals. Run with:

```sh
python3 research/experiments/2026-10-20-compute-reset/profile-audit.py
```

Default historical replay uses committed `profile-build/` receipts, the exact
base64 source archive in `motoko-current/rsx/build/source-before.json.gz`, embedded
harness sources and raw traces. It validates recorded artifact/server hashes and
the original unchanged-source guard receipt without requiring the disposable
build worktree or binaries. Add `--verify-live` to recheck all 694 original build
files and 46 guarded run files/binaries while they remain available. Both modes
passed during this review; the saved output uses historical replay mode.

The harness snapshots the profiler before maintenance; use native **primary**
totals for its denominator. Query inspection between the native-primary capture
and final profiler snapshot advances no rounds. Native traces omit aborted DTS
attempts and scheduler-only accounting. The server/source binary correspondence
remains user-reported. These results support investigating persistent access,
ownership and driver work inside the workflow bodies; they do not causally
assign the residual to Store or justify weakening behavior for a faster result.
