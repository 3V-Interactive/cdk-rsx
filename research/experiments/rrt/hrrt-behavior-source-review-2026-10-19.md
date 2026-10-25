# HRRT first behavioral source review

This is a focused read-only review of the new ordinary-heap experiment in
`rrt/tmp/hrrt/worktree/hrrt`, compared with that checkout's selected
`rrt/{crates,bench/fourcans}` source. The source checks are not a complete library parity claim. The later matched
short and full-eight measurements below qualify their exact successful workload,
with persistence deliberately excluded.

## Concrete findings sent to the authors

The heap SDK initially selected endpoint inventory by package name alone, while
the reused endpoint macros key descriptors by name, version and manifest path.
That would generate an empty service. Root confirmed correcting the key. The
plain build must derive its interface afresh and validate exact public method
coverage; copying a previous DID would hide this mistake.

The first hand-written logical sizes used an 8-byte enum frame. The selected
`Persistent` encoder uses 8 bytes schema, 4 bytes ordinal and 4 bytes payload
length, totaling 16. Therefore Fourcans `Error` is 16 rather than 8;
`Progress` adds 16 to its selected payload rather than 8. The prepared Takt
request's eight-field record contributes 76 bytes, its two principals 60,
reader version 4, expiry presence 1, and two enum frames 32: fixed base **173**,
plus route bytes, argument bytes and 8 when expiry is present. The initial 157
base silently relaxed near-limit admission. Candidate 2 includes the correction: all seven workflow enum/error implementations
use 16-byte frames and the prepared request uses base 173. These are logical
admission checks, independent of heap layout.

Generic `PayloadSize` Vec/String helpers currently express a different framing
policy than the old bounded codecs. The actual Fourcans record formulas account
for block vectors as `4 + 12*n`, raw topic bytes and 30-byte principals. Keep the
generic policy explicit; agreement for this app does not establish generic
admission parity for every possible Data type.

## Paths checked without finding a work shortcut

The Reactor scheduler's executable logic is mechanically unchanged after type
and import relocation; the comparison diff consists of imports and comments.
Root passes the same instruction budget, callback limit/reserved control,
batch limits and concurrency settings. Receive still validates authorization,
version and aggregate count/byte bounds, accepts only the sequential prefix
under the absolute entry Counter0 budget, then queues later handlers. Preparation
acquires two physical callback units; ordinary Candid serialization remains in
the migratory future's first poll. ACK handling removes only an acknowledged
prefix and retains/backoffs unsuccessful work indefinitely. Publication captures
the recipient set and schedules one recipient per fanout turn; no business-block
quota was introduced.

Takt still separates logical timeout from physical callback/handler exit. Due
deadlines run before addressed completions. Retry consumes the original saved
request and expiry, with unresolved addresses preventing replacement. Child
receive subscribes before admission/send and removes that subscription on a
rejected admission. Parallel outcomes are keyed by branch index, wait for every
branch and select the ordered first failure. Shared runtime settings remain
4096 pending/results per graph, 20,000 global pending, the configured logical
concurrency and 40 physical calls.

Rechain `block.rs` and `certification.rs` are byte-identical to the selected
implementation. Business dispatch retains ordinary canonical CandidX encoding,
the chained `rc` hash format, bounded local record/byte limits and synchronous
reducers/listeners. Replay fingerprints retain framed caller/identity/metadata,
the original 24-hour creation window, duplicate-before-expiry/capacity ordering,
and bounded 1000-entry pruning through the separate unrecorded chain. The heap
runtime explicitly rejects archive configurations; Fourcans has `archive=None`.
This is not fleet/Reader qualification.

## Qualification boundary

Ordinary Rust containers, `Rc`, owned values and their allocation/clone/Drop costs
are intentional implementation choices. Persistence, root conversion and KEEP
are intentionally absent; within-binary wire, scheduling, replay, admission and
recovery behavior remain requirements. The separate tracing-arena mechanism is
not part of HRRT. Source checks above still require the unchanged workload's
actual IC counts, canonical bytes/certificates, physical callback closure,
timeouts/retry tests and whole-returning-entry measurements before interpreting
throughput. The [plain build review](hrrt-heap-ic-build-boundary-2026-10-19.md)
records the required startup and Candid pipeline.

## Matched IC evidence after the corrections

Candidate 2 is the ordinary raw Wasm plus one fresh Candid custom section, built
from the 271 frozen inputs independently matched against Git commit
`cbd5bc27440b693cb0b044897d9d6e88b859f1aa`. Wasm SHA starts `76455088`; the
unchanged complete-entry instrumenter produces `2f7161d6`. Independent binary
framing checks confirm all 3,194 original function bodies and import/table/memory/
start/data sections remain unchanged by the observer. The four callback table
slots are redirected; the fifth recorded IC callsite is the existing one-way
all-`-1` sentinel, which has no callback. Normal Rust allocation, cloning,
serialization, Drop and executor teardown remain inside returning-entry Counter0.

| Same heavy work | Persistent selected623 | Ordinary heap | Interpretation |
|---|---:|---:|---|
| Short instructions | 65,729,539,381|22,525,222,444|−65.73%|
| Short rounds / batches | 20 / 421 | 19 / 372 | p95 latency 7.8→8.4s worsens |
| Full8 instructions | 710,154,671,751|364,588,405,984|−48.66%|
| Full8 ordinary rounds / batches | 149 / 2,938 | 75 / 992 | same 600 ms rounds |
| Full8 ordinary p50 / p95 / max | 75 / 83.4 / 85.8s | 21 / 27 / 38.4s | admission to completion |

The full work is 19,200 workflows, 594,000 visits, 180,000 endpoint deliveries,
27,600 blocks, 360,000 wire frames and 202,800 attempts. All transport, callback,
scheduler and workflow tails are zero; all 512 retained canonical block samples
passed. Both heap ordinary/observer runs have identical per-round work, placement
and latency. The persistent full observer takes 150 rounds while its ordinary
control takes 149; instruction and ordinary throughput comparisons retain those
separate executions. No trapped update was observed, so rollback-lost trapped
instructions are not missing from this successful-work total.

All eight before/after endpoint sum/count deltas and aggregate counters were
replayed independently. Reactor callback count equals outgoing batches plus
self-turn entries; timer-scope replies equal timer-executor entries rather than
all global-timer entries. Five source callsites and four callback slots use the
same reviewed observer. Queries are outside its measurement window.

The historical ordinary/full observer controls predate the output-reservation,
explicit artifact-hash and argument-helper change at 7bb84623. Exact source diffs
change only file reservation, selected artifact verification and argument parsing;
actual workload/settings match. The requalified short diagnostic control is
byte-identical to the heap diagnostic harness. Later Chat workspace registration
changes current Cargo.toml/lock; all frozen inputs match the historical Git blobs
and the already executed artifact remains unchanged.

Both arms have the same 3 GiB management Wasm limit. After full drain, summed
logical Wasm lengths are 337,117,184 heap bytes versus 9,245,818,880 persistent
ordinary bytes; the latter includes the retained reservation. These are allocated
memory lengths, not live application payload, RSS or allocator-released capacity.
Heap stable memory is 0; persistent reports 524,288 bytes. The measurement does not
turn these different storage models into persistence parity.

The [independent short receipt](qualification/hrrt-heap-ic-2026-10-19/short-review.json)
and [full-eight receipt](qualification/hrrt-heap-ic-2026-10-19/full8-review.json)
retain exact raw/artifact hashes, endpoint sums/counts, source proof and memory labels.
No extra build or workload execution was performed for this audit. The result
establishes the ordinary-heap reference point; within-binary fault/retry coverage
and the separate persistent tracing IC/KEEP gate remain necessary work.
