# Tiny reference-free bounded vectors

Runtime candidate `76a54fcf` stores up to32 bytes of reference-free native vector
elements in the existing40-byte `BoundedSlot`. Larger, owning and zero-sized
elements retain the ordinary immutable NativeSlice path. The physical ABI changes
from1 to2; this is an unreleased layout replacement, with no compatibility reader
or migration. Candid, Codec, canonical blocks and application definitions do not
change. Adoption is **HOLD**: instructions and native materialization improve,
but the current Four workload takes more rounds. All authorized gates are now
complete. Chat is approximately unchanged; this is not an adoption record.

The raw area is always initialized, including padding. Inline element access uses
Retained's unaligned operations and checked length multiplication. The fallback
reference graph remains complete; external identities still receive ordinary
ownership/liveness admission. Pure inline elements have no durable capability.
The independent source review is recorded in `60a0e2e9`.

The mechanism follows a concrete Motoko/Rust difference. Motoko's immutable
request record can reuse its unchanged array, including at fanout branches; block
append explicitly uses `Array.concat`. Rust owns a detached Vec and lowering a
nonempty vector previously allocated a new retained NativeSlice every time. This
candidate removes that small retained resource, not the detached Vec or canonical
encoding. It preserves alias custody and does not introduce heap persistence.

The117 broader native checks pass, including unaligned u128, padding, invalid
bool bytes, length0/1/4/5/32, owning aliases, normal owner rejection, growth/shrink,
ZST/overflow fallback and old/new ABI distinction. Existing full-size Cell
fallback, over-aligned slots and recursive graph tests remain passing.

The native Engine probe uses actual Takt transitions, opaque module bindings,
retained completed results, TTL expiry and bounded reclamation. Both arms execute
the same32 executions×8 transitions, Control/Local paths and304/1072-byte data
slots. Twenty ABBA processes yield ten samples per arm. Primary time is work plus
cleanup; the separate untimed counters are identical in both arms.

| Vector shape |304-byte data |1072-byte fallback data |
| --- | ---: | ---: |
| Length1/4 |−53.7% to−55.2% |−36.8% to−38.1% |
| Mixed0/1/2/3/4/5/8/32 |−22.6% to−25.5% |−16.2% to−16.6% |
| Empty/external controls |−3.6% to−0.7% |−1.8% to+0.42% |

For32 retained results, length1/4 removes64 live resources in each data family:
127→63 and191→127. Every case returns to the same initial live-resource count and
matching allocated bytes after expiry/reclaim. This is native mechanism evidence,
not an IC projection. Build walls are recorded separately; unequal warm-cache
build times are not a compiler-speed claim.

The populated SDK gate uses fresh native `root::candid()` plus canonical Wasm for
all three RSX backends, the unchanged qualified runner/observer and the saved
upstream control. All96 rows,288 intervals and2,568 calls match instructions,
cycles, outputs, state and reported memory exactly. Build wall is21.260s;
execution wall18.991s. The independent audit verifies357 source inputs,
18 canonical files and12 prepared inputs. These apps do not themselves exercise
the changed vector representation.

The selected87e Four control and candidate complete identical work. Short work
is1,920 workflows/59,400 visits/18,000 deliveries/2,760 blocks; full8 work is
19,200/594,000/180,000/27,600. All attempts, frames, verified canonical samples,
configuration and drained tails match; errors and traps are zero.

| Four comparison | Instructions | Ordinary cycles | Ordinary rounds | Observer rounds |
| --- | ---: | ---: | ---: | ---: |
| Short8 |−0.84155% |−0.77437% |18→18 |18→18 |
| Full8 |−1.86314% |−1.44064% |212→214 |212→218 |
| Full16 |not measured |−1.59285% |167→174 |not run |

These are feed-plus-drain rounds. Short median/p95 latency improves7200/8400→
6600/7800ms, while maximum rises9000→9600ms. Full8 ordinary p50/p95/maximum rises
111000/121800/124200→112800/122400/125400ms. Candidate full8 ordinary and observer
placement differs; Counter0 instructions and ordinary throughput remain separate.
All8 ordinary logical Wasm allocation highwaters total9,286,713,344→9,282,519,040
bytes; observer saves2MiB. This is management allocation length, not Store live
payload or resident RAM. Four exposes no Store live-byte query.

Full16 ordinary p50/p95/maximum rises78600/93600/97200→85200/97800/102600ms.
Logical Wasm allocation highwater across16 saves5MiB; initial allocation and
stable memory match. The19200-workflow counts and1024 canonical samples pass.
This is a material throughput/latency regression despite fewer charged cycles.

Existing ordinary16 traces place the delay before the final tail. Both admit all
roots by round32. Endpoint delivery50%/90%/100% moves84/130/152→89/132/161;
workflow completion50% moves145→159. Candidate finishes its non-fanout4800
workflows but still has no fanout completion at round130, when control has5711
completed workflows. Transport incoming+outgoing backlog is12361 versus10865.
Both peak at6 physical handlers and12 callback units against the40-unit limit.
Candidate turns1668→1627 and instruction yields1601→1580 fall, while scheduler
steps1433451→1442404 rise. Full8 observer continuation entries1643→1609 remain
about502.7M instructions each; global timer entries533→567 and timer executors
149→150. No call failures or reoffered frames occur. These facts establish a
different batch/turn trajectory and delayed fanout cohorts, not merely idle final
rounds. Exact causal attribution remains open: successful raw traces omit
per-round driver-ready, physical-ledger and deadline/backoff state. No layout or
timer-policy cause is claimed.

The separate actual-IC fixture persists a real small `Cell<BoundedVec>`. ABI1
small-external state rejects ABI2 KEEP before interpretation, preserving the old
module hash, memory, values and post-failure operability. ABI2 passes boundary
growth/shrink, owning fallback, late post-scope trap rollback, pre-mutation bound
rejection, two changed-binary KEEP rounds and post-KEEP writes. Three churn batches
each drain160 explicit work units at budget1, ending with exact child custody.
All9 checks and the independent audit pass. Canonical builds take38.409s and
the final run6.163s. The initial host fixture's unequal-start cleanup assumption
and wrong shutdown method are preserved; fixing those required no Wasm rebuild.

Original Chat API15 and full100k-user/64-canister ordinary/observer runs pass:
79,920 commits,75,924 channel messages,3,996 direct messages/copies and9,037
evictions, with all errors, traps and tails zero. Whole-entry instructions change
−0.0331193%, ordinary cycles+0.0154511%, total/drain rounds remain129/9. Measured
commits/s changes1998.3859→1998.0105. The ordinary all-message latency mean rises
778.221→779.754ms; p95 bound remains2400ms. Control and candidate both have
ordinary/observer placement differences. Concurrent process walls are372.984s
and374.120s; canonical build52.855s is separate. Independent audits cover SDK,
ABI, Four8, Four16, Chat and its15 API checks. No further builds or runs are
planned. Runtime76 remains
isolated from reply sharing, fence, descriptor cache, terminal-map and Rechain
snapshot candidates.

The source-derived shape audit corrects the earlier fanout13 assumption: read-only
fanout merges observations and ends with only its Close block. Its branches carry
empty vectors. Child spawns Scheduled. One heavy cycle contains12 Fanout,
one Relay, one root Scheduled, one Child and its Scheduled child, totaling495
entered states. The histogram is322 empty vectors,144 Reply values with no vector,
22 vectors of length1–4 and7 of length5–8. Multiplying by1200 exactly gives594,000
full visits. These are semantic state entries, not Native::lower/allocation counts;
phase changes and merges can write a value more than once.

Calculated Progress sizes at vector inline payload32/64/96 bytes are264/296/328
for simple graphs,304/336/368 for Parallel/Relay, and320/352/384 for Fanout.
ValueSlot currently reserves a fixed384-byte union, so these fit without widening
Takt heads. Generic direct vector slots elsewhere would widen and empty lowering
would initialize more bytes. Capacity64 captures only7/495 extra entries;
capacity96 adds no fresh-success eligibility. Capacity widening is not selected.

[Native raw packet and hashes](experiments/tiny-vectors/evidence/native-index.json),
[replay audit](experiments/tiny-vectors/verify-native.py),
[exact transition shapes/source pins](experiments/tiny-vectors/evidence/transition-shapes.json),
[production diff](experiments/tiny-vectors/evidence/production.patch), and
[independent SDK audit](experiments/tiny-vectors/evidence/sdk-independent-review.json)
provide the compact screening evidence. The [final receipt](experiments/tiny-vectors/evidence/receipt.json)
indexes the1.72MB [IC raw/provenance packet](experiments/tiny-vectors/evidence/ic-raw-and-provenance.tar.gz)
and its [file hashes](experiments/tiny-vectors/evidence/ic-index.json). It includes
all candidate measured raw output, canonical build/provenance records, executed
tools and exact lifecycle fixture. Frozen Wasm images and large source blobs
remain at their shared raw paths under `rrt/tmp/perf-round3/tiny-vectors-*`;
their hashes are preserved without duplicate images or control packets. The
archive verifies statistics and receipt bytes; it does not claim standalone
binary-body revalidation without those recorded images.
