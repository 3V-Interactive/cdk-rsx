# Heap Reactor lane

`hrrt-reactor` derives from `rrt/crates/cdk-rsx-reactor` and its read-only
Motoko n-reactor source (see crate `UPSTREAM.md`). It uses ordinary Rust heap
records, BTreeMap/BTreeSet/VecDeque indexes, and Rc immutable frames/payloads.
There is no Store, persisted memory contract, retained allocator, root macro,
resource ownership graph, conversion, or upgrade recovery in the crate.
**Upgrade/reinstall intentionally loses peers, delivery cursors, all queued work,
completion addresses, subscriptions and scheduler registrations.**

The shared scheduler preserves priority ceilings, coalesced readiness/deadlines,
32-command fair batches, rotation after every physical launch, whole-message
instruction budgets and callback permits retained until physical completion.
Transport keeps source peer authentication, typed producer/kind/route checks,
strict prefix acknowledgements, immutable retry bytes/backoff, blocked inputs,
reader-version gating, one-shot completion consumption and detached publication
fanout. New request/notification admission is size-bounded; owed responses and
publications never use that quota. Oversized owed output remains queued and may
be rejected by the receiver indefinitely, matching the source behavior.

`Runtime::new(canister, reader_version, scheduler)` and
`Reactor::new(settings, runtime)` bind once. Takt uses direct Rc<[u8]> request
arguments and `shared_result`/`take_shared_result`, avoiding copies of admitted
payloads and completion bodies. Exchange frames and publication recipients share
the same immutable body allocation; the IC encoder borrows it. `SharedBatch::to_batch`
is the copying native transport bridge only. `ic::Host` and `ic::start` retain
the source zero-timer wake plus serial self-call continuation and parallel peer
calls, without the old Store root macro.

Initial pinned-compiler native run: 22 tests passed using the original SDK before
its heap-only isolation. The final run and heap-specific tests are recorded below
when complete. Native tests establish protocol/scheduler behavior, not actual IC
execution, timers or benchmark parity; parent integration owns those gates. Native
callbacks returning an error do not provide transaction rollback; the IC host must
trap on infrastructure/handler failure, as `ic` does. No native rollback layer was
added. Source reopen/resource-reclamation tests are intentionally omitted because
HRRT has no persistence; heap identity/drop tests replace their ownership checks.

Final heap-SDK native checks (2026-10-19):

- `source ver1/tools/env.sh`; isolated target
  `/srv/shared/code/icrustmem/rrt/tmp/hrrt/reactor-native-target`, with
  `CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and `CARGO_BUILD_FINGERPRINT=content`.
- `cargo test --manifest-path hrrt/Cargo.toml -p hrrt-reactor --offline`:
  **27 unit tests and two compile-fail doctests passed**.
- The same command with `--features instruction-profile`:
  **28 unit tests and two compile-fail doctests passed**.
- Final SDK dependency is `hrrt-cdk`, which excludes Store entirely and uses
  Rust's ordinary heap allocator. No Wasm/IC result is claimed by these tests.

Fourcans integration is in this lane too: plain Rc root, original public
endpoints/wire/settings/config/metrics, custom-section-only Wasm packer, fresh
release native Candid driver, and a runner selecting the original unchanged
benchmark harness. Native Fourcans initially passed three ledger tests. The
candidate1 plain Wasm and its source guard passed; it is **unqualified** because
review then found logical enum-size framing differences in Takt/workflow size
calculations. It was never benchmarked. Candidate2 follows those fixes.

The selected normal RRT Candid and candidate1 differ only in a final newline;
the native writer now emits that newline. Whole-entry observer instrumentation
stays a separate artifact. The heap SDK's Rust library name is `cdk_rsx`, so the
exact reviewed observer binary can identify all four original SDK/timer callbacks
without any instrumentation fork. An unused local observer-tool copy was discarded.

Candidate2, after exact Source/Progress/Error enum framing correction, is the
qualified plain heap artifact for this lane. Ordinary Wasm SHA-256
`76455088ee63a11aa0a4190047f94fbbf1d04427c7becf997ce853a700859d91`;
outer observer SHA-256
`2f7161d660c43b7a752664e8b8afed25839d4b9e9a0fac6a271b1066ba47f3bc`.
Its generated ordinary and observer Candid files are byte-identical to the selected
623 RRT controls. The builder's source guard passed; root independently matched
all 271 recorded source hashes to committed Git blobs at
`cbd5bc27440b693cb0b044897d9d6e88b859f1aa` before later workspace changes.
The original observer binary was reused unchanged, with all four SDK/timer callback
identities checked; original function bodies and data/memory definitions remain
unchanged by that observer. The normal heap build only appends generated Candid.

Actual IC short and full8 runs used the unchanged original Bun harness, selected
PocketIC binary, fresh instances, and existing controls by raw SHA; no control was
rebuilt. Settings: eight canisters, heavy workload, 1,000 roots/s, 600 ms rounds,
1,024-item/1,900,000-byte batches, 500M instruction budget, 4,096 concurrency and 40
callback units. Short has three arrival rounds; full8 has 30. All original work,
canonical-block/certificate, recovery-tail and callback-count assertions passed.

| Metric | Heap short | RRT short | Heap full8 | RRT full8 |
|---|---:|---:|---:|---:|
| Whole returning-entry instructions |22,525,222,444|65,729,539,381|364,588,405,984|710,154,671,751|
| Ordinary whole-workload cycles |67,887,996,611|154,730,974,446|908,448,750,974|1,630,116,780,500|
| Ordinary rounds |19|20|75|149|
| Ordinary physical batches |372|421|992|2,938|

Full8 completed exactly 18,000 root/1,200 child workflows, 594,000 steps,
180,000 endpoint messages, 27,600 dispatches, 202,800 task attempts and 360,000 wire
frames; no reoffers, failures, rejections, traps, pending tails or callback cleanup.
It verified 512 canonical blocks. Heap full8 ordinary and observer have identical
placement and latency. Heap full8 p95 admission-to-completion is 27,000 ms versus
83,400 ms ordinary RRT control. Short p95 is 8,400 ms versus7,800 ms control, retained
as a real short-screen regression.

Population-dependent cost remains: full8 instructions are 1.61858 times tenfold
short instructions. `start` grows from 2.477M to 9.730M instructions/entry and
contributes 130.547B of the 139.336B excess; explicit `reactor_turn` continuations
add 37.838B, while timer-executor entries are 37.618B below tenfold short cost.
Work placement among entry kinds changes too. These counters do not identify a
specific allocator/Candid/heap mechanism; no GC explanation is inferred.

Compact raw evidence, exact command launches, build manifests and comparisons are
outside the sparse checkout under `/srv/shared/code/icrustmem/rrt/tmp/hrrt/`:
`fourcans-candidate2{,-outer}`, `fourcans-short-{ordinary,observer}`,
`fourcans-full8-{ordinary,observer}`, `fourcans-{short,full8}-comparison.json` and
`fourcans-population-attribution.json`. Candidate1 remains unqualified and was
never benchmarked. Full16 and Chat are not claimed by this lane.
