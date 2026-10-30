# Takt detached-row publication experiment

The isolated factory worktree is
`/srv/shared/code/newstack/playground/tripwire-r3-20261030/state-copy`, based on
factory `c58f99e2b32d8f8eb08455253633440dafe77adc`. It has the same sparse pattern
as the combined experiment; historical research was not checked out. Its SDK is
a separate local Git worktree at unchanged
`ca57c29142bb71a427f379d04dbde19eabb5be72`. Only compiler/dependency caches are
linked. The completed codegen worktree and the main checkout's unrelated edits
are untouched.

## Profile target and limits

The bounded control profile is
`playground/tripwire-r3-20261030/profiling/on4/trace.json.gz`, summarized by
`../review/control-profile-on4-flat.json` and
`../review/control-profile-on4-bulk-proofs.json`. Its installed artifact is
`89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60` on the pinned
PocketIC binary `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Flat function attribution is valid; the bounded profile does not justify full
PC-origin or caller-inclusive totals.

One timer execution totals 38,723,579 instructions: 19,088,550 static,
5,170,322 dynamic bulk, 5,984,707 API and 8,480,000 page instructions. Its fanout
`process` accounts for 1,969,344 flat instructions, `save_node` 1,387,104 and
`save_execution` 1,204,060. Selected WABT-matched bulk proofs show the existing
node replacement copying 432 and 428 bytes 888 times each, and execution
replacement copying 184 bytes twice 888 times. Caller-side copies are additional
targets. These are profile observations, not savings attributed to this candidate.

## Candidate and invariants

Factory commit `8567ee73553d30f5814d0a0f2eee25a3439211bd` changes only
`rrt/crates/cdk-rsx-takt/src/engine.rs` and two new files under `engine/`:
`commit.rs` and `save_tests.rs`. SDK source stays unchanged.

Existing-row publication takes a mutable reference to the detached row. After
one `get_mut` lookup, a callback-free helper copies plain metadata into the
existing slot and swaps owning fields into caller scratch. Every fallible guard
acquisition and lookup precedes the first edit. Callers immediately drop the
displaced row after the saved guards end. The complete Task option remains one
authoritative value; retry, uncertainty, exact request, outcome, external
address and physical-call fields are not independently reconstructed.

Initial execution admission and new parallel children keep their existing
owned-insert path. A missing existing row keeps the prior insertion semantics
through a cold clone/insert fallback. The hot replacement path has no duplicate
lookup, allocation, application callback or owning destructor. Exhaustive
destructuring without `..` ensures a new saved field fails compilation until the
commit helper accounts for it.

Execution, Node, Task, Progress, NodeTable, Cell, saved byte contracts and all
persisted declarations remain unchanged. No guard or Data reference crosses a
callback or await. Ready queues, accounting, history, revisions, deadlines,
timeouts, replay, joins, migration and business behavior are not shortened or
special-cased. There is no new runtime cache or persistence layer and no new
production unsafe code.

The new native checks force node/state write-loan refusal and verify both saved
and detached values stay unchanged, exercise missing-row restoration, and check
that owning payloads move without clone or destructor execution until detached
release. Existing Takt behavior, recovery and migration tests plus the real
Fourcans history/replay and seven generated graph tests remain required.

## Complexity and open hypothesis

The candidate adds private publication code and explicit caller drops. This is
more source than whole-row `insert`, so its value depends on measured code and
runtime savings. Field lists are exhaustive compiler contracts, not a second
schema. The whole Task swap may still compile into sizeable copies; no claim is
made that field-wise source eliminates every move. The cold fallback copies an
owner snapshot only when the current slot is absent. Known creation paths avoid
that extra clone.

Boxing rows or changing persisted carriers was excluded. Rewriting every graph
transition as an in-place operation was also excluded: callbacks must run with
no row loans, and preserving all transition/recovery semantics would add much
more complexity. This first candidate targets only publication machinery.

## Verification status

The source is frozen and clean at factory `8567ee73`, SDK `ca57c291`. New helper
files pass pinned direct rustfmt; `git diff --check` passes. The baseline engine
file has pre-existing rustfmt differences, left unchanged outside the edited
regions. Runtime source hashes are:

| File | SHA-256 |
| --- | --- |
| `engine.rs` | `568c7e6271a19118dfb78e2b63510146ca751dc33d66df81cc2edf561ced6601` |
| `engine/commit.rs` | `81a2fb2f3180a5bd5eedb22a5ffa961c232cc23909984664cf92445ff67092cb` |
| `engine/save_tests.rs` | `7591274132dd10bd97d5bc31fd38d85c4c7b26347104ef46a6a63eef86120931` |

The [complete source guard](source-before.json) covers 1,881 materialized tracked
factory files and all 429 tracked SDK files. Its normalized content manifest
SHA-256 is `c29c2d51853a20d229a77ced0221017beb5b30f1abde839867c692fcafd37188`;
the receipt records the exact algorithm, commits and tree identities. Sparse
unmaterialized historical factory files are excluded rather than checked out.

Independent source review passes the frozen candidate: all fallible
loans/lookups precede the commit; exhaustive field coverage preserves identity,
sort position and complete Task state; fresh insertion and missing-row fallback
remain; displaced owners leave after guard release. This is source review only,
with native and compiled behavior gates still outstanding.

The root granted the shared target lease after its streaming canonical build.
No Cargo/build command ran before that grant. Full locked/offline RRT metadata
passed with 16 workspace members and 202 resolved packages. Native checks passed:

| Scope | Passed | Ignored |
| --- | ---: | ---: |
| Takt default | 72 | 0 |
| Takt `tripwire-workload` | 72 | 0 |
| Fourcans `tripwire-workload` | 44 | 1 |

The ignored test is the existing explicit corpus printer. The 188 passing
checks include new failure-before-edit/fallback/Drop checks; existing timeout,
retry, uncertainty, reentrancy and migration checks; and the real composed root
rebind/history/replay plus all seven generated graphs. No source fix was needed.

The [native receipt](native-receipt.json) records exact commands, freshness
controls and hashes. [Default Takt](takt-default.log), [Tripwire Takt](takt-tripwire.log)
and [Fourcans logs](fourcans-tripwire.log), [full metadata](native-metadata.json.gz)
and [compiler identity](native-toolchain.txt) preserve the run. Every file in
[the after guard](source-after.json) matches the before guard, and both Git roots
remain clean. The target lease was returned immediately afterward.

Native tests do not establish actual install/KEEP or performance. The standalone
canonical and Heavy16 results below are separate evidence; the combined artifact
and actual lifecycle checks remain integration gates.

## Standalone Heavy16 result: pass

The [independent matched comparison](../review/state-copy-matched-comparison.json)
passes for candidate artifact
`b1cef1bcdcc3d18d725e811049d5615ec5d2a3911d816deadf773eb0c80073a5`
against fresh control `6160b8fb71ebe323f89cd7cd32b1ae5a95fdf4408312ed4fd404159e5db9f695`.
The [complete raw audit](../review/state-copy-raw-audit.json) records
81,770,459,808 instructions and 343,327,078,616 cycles: reductions of
546,379,656 instructions (0.66375%) and 1,092,759,312 cycles (0.31728%). The
instruction change is entirely timer-executor computation outside the page
bucket. Cycle differences reconcile entirely to execution costs.

Exact work, calls, request/reply bytes, configuration, page instructions,
execution counts, 29.4-second simulated duration, all latency summaries and grown
memory are unchanged. Root p50/p95/max remain 4.8/12.6/19.8 seconds; drained Wasm
memory remains 269,484,032 bytes and stable memory remains zero. Installed Wasm
is 3,660,004 bytes, +10,824 bytes (0.29661%) versus fresh control.

[Canonical review](../review/state-copy-canonical-review.json) and
[bounded WABT review](../review/state-copy-and-flat-static-review.json) preserve
artifact/source and compiler evidence. This standalone win does not predict the
combined receive/state-copy result by adding individual savings. Combined
measurement and actual lifecycle qualification remain with the root.
