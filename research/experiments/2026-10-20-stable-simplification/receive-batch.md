# Bounded Reactor peer edits

Source candidate `52d42a3c47982981a4ca790954597229eec37fbb`, based exactly on
`fe4e703de1ece4bdf3dbe0fb622a530bef8650a0` (all selected earlier changes,
including Box caches and allocator classes). Preserve the old frozen trees.
The paired control is artifact
`83a9b6160df001ae634572421027d1c5e618b2e973ba9d6784b37cf64045d632`:
**782,170,673,574 complete instructions / 126 rounds**. The same complete Heavy16 workload selects this candidate below; no additive
attribution to earlier changes.

## Cost and ownership reasoning

For N fresh frames across S segments, old receive performs N accepted-cursor
peer reads, N peer edits/publications, and S final-prefix peer reads, plus the
initial authorization lookup. FrameRecords caches State, but not these peer
rows. The candidate keeps one State and Peer edit through the already bounded
batch (at most three distinct segments, configured count and bytes limits).
There is one post-authorization peer lookup and one fixed-size Peer publication.
Incoming Map operations, exact admitted stable bytes and per-frame indexes stay
in their original order. A duplicate-only, gap-first or exhausted batch now also
publishes the one unchanged peer row: this is a bounded cost tradeoff.

Every fresh frame still reads the current-message counter before conversion,
allocation or insertion. Duplicates skip the meter; a gap or budget boundary
stops only its segment. Sorted priorities, last.min(accepted) acknowledgements,
reader gating, authorization/shape/size rejections and retry suffixes remain.
The final Peer publication moves after the last per-frame budget check; the
budget remains a soft boundary including normal finalization, not a hard
whole-message ceiling. Complete replica totals and maxima include that cost.

The old arbitrary FnMut counter cannot safely run under a peer/module loan.
Public receive now takes sender, borrowed BatchRef and time; kernel instrumentation
reads counter0 internally on **target_family=wasm**, including wasm64 (native
uses zero). No legacy overload remains. Concrete private native samples test
threshold behavior without callbacks. Fourcans' host and native fixtures adopt
the API. The raw public Wire contract is unchanged. No application route, wake
or scheduler callback runs until explicit Peer and State drops; process_one is
still one frame with its existing callback boundaries.

Two SharedFrame encode/decode snapshots become exhaustive typed nonowning
snapshots, preserving every variant/tag, ID, origin, expiry, reader and descriptor.
They do not read storage, retain edges or clone hot caches. The incoming owner
remains through the last routing use; outgoing owns prepared aliases through
the existing async Exchange protocol until acknowledgement/removal ends usable
alias lifetime. This adds no lifetime extension, durable cache or stable layout.
Root/module loans, generation validation and rollback remain unchanged.

## Qualification before freeze

Complete RRts native workspace: **182 tests + 5 doctests pass**. Reactor has
38 tests + 2 doctests. New tests count the actual Storage provider and prove
64 fresh frames produce exactly one decoded Peer publication; exercise sorted
three-priority prefixes, duplicates without samples, gap/budget suffix retention,
per-fresh-frame equality threshold and older-ack clamping; and check all six
payload/expiry/outcome cases with hot source caches, byte-identical descriptors,
zero snapshot provider operations and no added stable edges or leaked owners.
Existing route/wake reentry, incoming/outgoing growth, borrowed raw-buffer drop,
future-reader rebind, partial/lost acknowledgements and exact-byte retry pass.

A native-only Reactor example encodes/decodes the actual raw transport types
with the shared Rust Wire codec. The separate ignored-output IC script uses the
existing session/install/typed application client and PIC call machinery. It
tests budget1 zero prefixes on repeated exact bytes, a normal-budget
positive control, a strict partial prefix under a low host-configured budget,
and subsequent original decoded suffix retries. No copied protocol schema or
custom PIC transport is introduced. This is a correctness screen, outside
ordinary Heavy16.

All logs, helper executable and screen script are under
`rrt/tmp/stable-round3/receive-batch/`. Native builds use exclusive
`rrt/tmp/perf-round12/const-sha`, selected before sourcing pinned
`ver1/tools/env.sh`; checksum freshness/content fingerprints are enabled.
Canonical build and full matched Heavy16 pass with all sources/report frozen
through completion. The source-after guard reports no changed inputs.


## Actual wasm64 budget gate

Frozen build source `a2c857938fcf16621edf659a996be62d13a674b0`; ordinary artifact
`949bc8a1d6a95ec5708e0048f842248148353327a21dc3105a99c916903e7635`.
Public interface equality and canonical content fingerprints pass. On three
actual IC cells, a budget of 1 acknowledges zero twice for the identical
1,024-frame packet and stores no frames. A normal 500M budget accepts all 1,024.
A 20M budget accepts a strict prefix of **112**. Thirteen later messages retry
suffixes selected from the actual decoded original frames and progress through
201, 283, 360, 434, 505, 573, 648, 722, 793, 872, 946, 1,022 and 1,024.
Incoming and accepted metrics match every prefix. An older seq1 retry clamps
its acknowledgement to 1 without replacing or readmitting any frame. Future
reader versions keep application handlers outside this meter screen.

Independent IC review verifies the saved helper/runner hashes and all 18
request/reply records, decodes every reply with the exact helper, and passes
this actual Wasm counter gate. The current receive export is raw Wire, matching
the existing raw endpoint directly. This separate correctness screen changes
no ordinary Heavy16 flag and makes no performance claim.

## Complete matched Heavy16

| Complete workload | Instructions | Rounds |
| --- | ---: | ---: |
| Exact fe4e control | 782,170,673,574 | 126 |
| Bounded receive + typed snapshots | 761,359,564,380 | 127 |
| Retained control | 105,261,812,195 | 49 |

Net saving: **20,811,109,194 instructions (2.6607%)**. This selects the whole
candidate, including meter API, batched peer edit, typed snapshots, all final
publications and changed scheduling. It does not isolate their contributions.
The cumulative result is 32.7961% below the original final stable control and
still 7.2330 times retained instructions; near-retained cost is not achieved.

All 19,200 workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages,
360,000 frames and 27,600 blocks complete, with seven identical graphs, 1,024
canonical block samples and zero traps, rejected admissions or reoffered frames.
All 593 archived source inputs and 18 outputs pass byte verification. The sole
auditor and independent IC review pass all 49,607 raw trace rows, function totals,
page fees, result/work parity, Wire checks, drain and capacities. The normal maintenance tail is already fully
published/quiescent at primary drain: zero extra rounds, independently checked
from balances, time, certification, reclamation and final states.

Reactor receive falls from 107,224,919,393 / 3,982 calls to 90,214,558,207 /
3,912 calls. Its maximum complete entry falls from 172,931,359 to 108,783,812
instructions, including end publication; p95 falls from 76,157,037 to 64,345,229.
Both ordinary maxima are below 500M, so the separate actual low-budget gate is
required evidence that metering works. Reactor turns total 588,049,188,033
over 1,181 entries; the maximum whole turn is 505,906,490 vs 505,981,784, retaining
the existing 500M soft-budget plus finalization behavior. No hard ceiling claim
is made.

Tradeoffs: one extra complete round; admission-to-completion p50/p95/max move
from 55.8/67.8/71.4 to **58.8/69.0/70.8 seconds**. Included heap-page instructions
rise 253,840,000 to 47,991,440,000, so page tracking does not explain the saving.
Fleet grown Wasm stays 269,484,032 bytes; stable rises 720,896 bytes (704 KiB)
to 378,535,936. Unchanged stable codecs mean this capacity difference reflects
run scheduling/lifetimes, not encoded width. Capacity is not live payload/RSS.
Select on the authorized lower-complete-instructions objective. Final combined
application lifecycle qualification belongs to integration; no new KEEP/rollback
claim is made by this isolated screen. Preserve all outputs and stop builds.


The [compact receipt](receive-batch-receipt.json) pins source/build/run evidence,
the independent-audit result, native qualification, actual meter fixtures and
paired maxima under the ignored output directory. Integration commits are
`52d42a3c` (code), `a2c85793` (initial frozen report), then this final report/receipt.
The exact parent fe4e already contains every supporting API; no new dependency
commit is required. The exclusive const-sha target is released.
