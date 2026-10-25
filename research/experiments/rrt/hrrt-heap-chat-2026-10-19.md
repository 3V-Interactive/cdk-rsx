# Heap-only HRRT Chat: receive and callback regression

The first heap-only Chat port uses **60.05% more complete-entry instructions**
than selected persistent RRT on the matched 64-canister workload. Removing
Store is not a universal improvement. This result complements HRRT's
[48.66% instruction reduction in Fourcans](hrrt-heap-fourcans-2026-10-19.md);
neither result isolates ownership accounting from layout, allocation or adapters.

| Matched Chat workload | Persistent RRT, selected 623 | Heap HRRT candidate 1 |
|---|---:|---:|
| Complete returning-entry instructions | 1,390,344,540,736 | 2,225,286,334,815 |
| Ordinary cycles charged | 4,602,378,882,432 | 6,270,669,278,848 |
| Ordinary rounds / drain rounds | 129 / 9 | 129 / 9 |
| Ordinary physical batch calls | 111,418 | 111,256 |
| Measured admission-to-commit mean | 777.532 ms | 770.238 ms |
| Measured p95 histogram upper bound | 2,400 ms | 2,400 ms |
| Unique committed messages | 79,920 | 79,920 |
| Workflow visits / task attempts | 323,676 / 83,916 | 323,676 / 83,916 |
| Retention evictions | 9,037 | 9,037 |
| Final pending workflows / queued transport / active calls | 0 / 0 / 0 | 0 / 0 / 0 |

This fixed offered load does not measure maximum throughput. Slightly lower
latency at that load does not establish a capacity improvement. Ordinary cycle
charges rise 36.25%; they are not instruction estimates.

## Where the measured cost moves

These are complete entry means from the observer runs, including arguments,
replies, runtime work, allocation, memory tracking and teardown. They are not
timings of the named function body alone.

| Observer entry | RRT mean instructions | HRRT mean instructions | RRT / HRRT entry counts |
|---|---:|---:|---:|
| `reactor_receive` | 2.685M | 8.356M | 111,460 / 111,283 |
| SDK reply/reject callback | 1.959M | 6.165M | 111,460 / 111,283 |
| `send` | 4.386M | 5.942M | 79,920 / 79,920 |
| Timer executor | 128.719M | 31.686M | 4,014 / 4,010 |

The timer executor is substantially cheaper, but receive and callback entries
more than offset that saving. Work can move between entry kinds, so these means
do not independently price a workflow stage. Their totals identify where to
profile. They do not establish an allocator, Candid or GC cause. Separate
diagnostic probes are investigating entry allocation and memory locality.

Callback closure is checked on all 64 canisters: receive entries equal SDK
callbacks, timer executors equal timer callbacks, no self-continuations run, and
there are no trapped executions. The independent audit recomputes 1,920
before/after entry deltas. Ordinary and observer packing differ; each has its own
raw results rather than borrowing the other's scheduling statistics.

## Matched behavior and experimental scope

Both arms use PocketIC 16, eight application subnets with eight canisters each,
100,000 users, 2,000 channels, seed 42, 128-byte message payloads, 250 offered
messages per subnet per second, 40 warmup and 80 measurement rounds of 333 ms,
and a maximum 300-round drain. Batch limits are 1,024 items and 1,900,000 bytes;
the instruction budget is 500M, concurrency 4,096 and callback allowance 130.
The original workload and verification harness are unchanged.

The final mix is exactly 75,924 channel messages and 3,996 direct messages, with
3,996 sender copies. Both retain 3,000 messages per channel and 300 per user.
There are 157,352 wire frames, no workflow or call failures, and no pending
tails. Separate actual IC checks cover authorization, local and cross-subnet
delivery, duplicate identities, eviction and unrecorded reducer dispatch.

The measured heap source is frozen at
`bcda133a412feb3efed0894d26f9e16c5778d0cc` (Chat source plus workspace/build
glue). All 245 guarded input hashes match its Git blobs. Fresh generated Candid
matches selected RRT byte for byte. Plain HRRT Wasm is 2,271,076 bytes, SHA-256
`84d265b0ea545cbe0f8dfe71591817830cc2532515e81b9d2611b1d8d2c8d821`.
The observer preserves the original bodies and data/memory/table/import
definitions and instruments the actual SDK and timer callbacks.

Candidate 1 has a known failure-diagnostic formatting difference: its Rust
wrapper prints `Error(...)` where selected RRT prints `BoundedString(...)`.
The measured full workload has zero failed workflows; this does not qualify
general API parity. Candidate 2 (`b40d5953`) fixes that text and passes native
escaped-text tests, actual local/cross-subnet comparisons and the original
15 API checks. **Candidate 2 has no full64 performance qualification**; its
formatting fix does not relabel candidate 1's measurements.

HRRT remains an intentionally nonpersistent experiment. It has no Store or
retained startup; upgrades lose its state. Archive fleet and Reader remain
unported. The persistent SDK is unchanged by this report.

Ordinary aggregate logical Wasm length after drain is 592,445,440 bytes for
HRRT and 69,665,292,288 bytes for persistent RRT, whose total includes reserved
address space. Stable length is zero versus 4,194,304 bytes. These are not live
payload or RSS measurements. Both use the same 3 GiB management limit per
canister. Compilation limits and allocated lengths are distinct from that limit.

## Evidence

The [compact packet](qualification/hrrt-heap-chat-ic-2026-10-19/receipt.json)
preserves new raw ordinary/observer measurements, exact comparisons, launches,
build manifests, interface and observer receipts, API checks and the independent
review. Existing controls remain referenced by hash. Instructions use the same
complete returning-entry counter boundary as the selected control; observer
overhead is included, replica-only work is excluded, and these runs have no
traps. No state-dependent no-op subtraction or cycle-to-instruction conversion
is used.
