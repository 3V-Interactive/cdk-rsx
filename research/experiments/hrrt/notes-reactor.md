# Heap Reactor lane

> Historical Candid-phase port/profiling notes. Current Wire contracts, selected
> features and qualified heavy results are in [notes-icwire.md](notes-icwire.md).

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
