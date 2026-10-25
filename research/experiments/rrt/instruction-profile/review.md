# Independent instruction-profile review

Review started 2026-10-18. This lane reads the isolated profiling implementation and existing source/receipts; it does not modify implementation, build artifacts, or run tests/benchmarks. The profiling owners perform qualification. Status: **reviewed instrumentation source is ready for artifact qualification; no open source-level blocker identified. Matched measurement results remain pending.**

The experiment starts from the native priority candidate, SHA-256 `123d76be86626358da4447d15b8b2afbec0677f915b413857ec4da6bacae594d`. That candidate differs from the earlier native benchmark baseline only by the prepared-call priority correction in Takt's `engine.rs`. Profiling changes belong only under `rrt/tmp/instruction-profile/`; their eventual receipt must list every added/changed source and feature, not reuse the uninstrumented provenance claim.

## Blocking issue found

The first outer observer exported `canister_query benchmark_message_instructions` while preserving the original Candid service metadata. This is valid Wasm, but **fails the SDK's Candid contract check**: [`check_candid`](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-wasm/src/lib.rs:524) requires declared and exported public methods/modes to match exactly. The first receipt explicitly said the query was absent from metadata.

The IC lane repaired the diagnostic metadata and matching `.did`. The repaired source and receipt add only this query, with original/new metadata hashes. The new outer-only artifact is 5,918,248 bytes, SHA-256 `406429f4218f3266c31b31f2e2d8a72c78cdc01f7a4dcfef8734f9caaaf0a706`. This closes the source-level mismatch; normal SDK `check-candid` qualification must also be recorded. Business methods and their wire contracts are unchanged. The artifact is a rewritten diagnostic, not the original canonical artifact.

## Initial detail probes

Reviewed source: `rrt/tmp/instruction-profile/source/ver1/crates/cdk-rsx-store/src/instruction_profile.rs`; initial insertion patch: `rrt/tmp/instruction-profile/takt-store/takt-store.patch`. These probes cover Takt's synchronous interpreter and Store/collection function bodies. The patch adds no effect, transport operation, timer, persistent field, or altered branch condition to those bodies.

The accounting algorithm is sound for synchronous, properly nested spans:

- Each entry records Counter0 and pushes a fixed-size frame.
- Each exit records elapsed instructions and adds that duration to its direct parent's child total.
- Exclusive time is elapsed minus immediate-child durations. Nested instances of the same category are counted separately without double-counting exclusive instructions.
- Inclusive rows overlap and **must never be added**. Exclusive rows in this one stack are disjoint, including when disabled categories are folded into an enabled ancestor.
- Probe bookkeeping is not removed. Entry bookkeeping can appear in the span itself; exit bookkeeping can appear in the parent/unattributed remainder. These are instrumented costs.
- Collection `with_reader`/`with_writer` rows are sessions including their supplied closure, not pure tree-operation costs. Nested ownership/allocation work is separated only in the exclusive view.

All initial insertion sites are synchronous. `span`'s `Rc` marker prevents thread transfer, but it does not by itself prevent holding a guard in an IC future. Counter subtraction rejects a reset only when the new value is smaller; that alone cannot prove no cross-message span. Therefore future/poll extensions must be checked structurally: acquire and drop a guard inside **each synchronous `Future::poll`**, never around an entire `.await`. The wrapper must forward the original `Context`/waker and return the original `Poll` unchanged.

Require stack depth zero and overflow count zero before trusting a snapshot. The fixed stack explicitly reports overflow rather than corrupting a parent, but an overflowed run is incomplete attribution. Counters/guards are experimental telemetry; traps roll them back with the failed execution.

A scope guard covers function-body local destruction but can drop before owned argument destruction. Thus a leaf such as `ReferenceChanges::apply` or `Cell::new` does not necessarily capture all destruction/freeing associated with that operation. An enclosing span or outer observer still covers it. Use the term **function-body span**, not total allocation lifecycle cost.

## Outer observer

Reviewed implementation: `rrt/tmp/instruction-profile/instrument/src/lib.rs`; first artifact receipt: `rrt/tmp/instruction-profile/outer-only-receipt.json`.

The observer appends functions and mutable i64 globals, redirects update/timer exports to wrappers, and redirects callback references in the element table to wrappers. Original function bodies are checked byte-for-byte unchanged. Original indexes remain stable because new functions/globals are appended. Wrapper signatures match the original void exports or single-i64 callback ABI. The wrapper calls the original entry, then samples Counter0 before updating its cumulative globals.

The first receipt covers nine update exports, including the SDK timer executor, the global timer, and four callback functions: ordinary reply/reject, ordinary cleanup, timer-scope reply/reject, and timer-scope cleanup. This includes executor draining and argument/reply work before the original entry returns, including costs that an inner operation timer misses. It does not cover init/upgrade/query methods, the observer's subsequent counter-bookkeeping tail, or replica-only round accounting. Those exclusions must remain explicit.

Callback coverage is artifact-specific. The current callsites use callback table indexes 1249/1250 and 1266/1267; another branch passes -1 for no callbacks. The repaired receipt records decoded table-slot-to-original/wrapper mappings: 1249→3969→5039, 1250→3970→5040, 1266→4052→5041, and 1267→4051→5042. These tie the actual `call_new`/`call_on_cleanup` operands to wrapped functions. Hard-coded name fragments are acceptable for this isolated, fail-closed audit tool only if missing/ambiguous callbacks fail instrumentation and every callsite is reviewed.

No measured update allocates an observer buffer or writes observer data into original linear memory; totals live in added globals. The query grows one temporary 64 KiB page to return Candid `vec nat64`; ordinary query state is discarded. This diagnostic query can fail near the Wasm memory limit, so it is not an unlimited-memory production telemetry API. Query timing is excluded from workload totals.

## Traps and cleanup

A trapped update/callback never reaches its observer epilogue, and its counters do not commit. Therefore summed rows are **committed, returning execution samples**, not all instructions charged for failed attempts. Successful cleanup is a separate row; do not attribute it to the callback body or claim it recovers the lost failed-callback cost.

Read-only IC evidence: local revision `60344996b38c27481445fb45b8f4372cb2673768`, [`response.rs:1065`](/srv/shared/ic/rs/execution_environment/src/execution/response.rs:1065), starts cleanup through a new `execute_dts(ApiType::Cleanup)` using the remaining instruction budget. SystemApi initializes its per-execution counter history to zero. The already-fetched PocketIC16 SystemApi source also starts that history at zero (`rrt/tmp/ic-source/current_pic16-system_api.rs:1269–1282`) and implements Counter0 from current-message execution (`:2079`, `:3426`). The pinned response-path source itself was not present in the inspected checkout, so this review distinguishes local path evidence from the fetched pinned counter implementation. The benchmark should establish zero traps/cleanup failures for any table presented as a full successful workload total.

## Reporting and comparison gates

Use three explicitly different artifacts: unchanged priority candidate; exact priority bytes with outer observer; same priority source with phase probes plus outer observer. Coarse and fine masks within the detailed artifact are diagnostic configurations, not an uninstrumented baseline. Instrumentation can change code layout, memory accesses, budget yields, timer turns, and callback batching even when business outcomes are unchanged.

Before publishing attribution:

1. Preserve final source snapshots, complete input hashes, features/mask, compiler/builder identity, rewritten artifact hash, observer source/hash, and before/after transformation receipts. The early `applied-files.json` is a patching aid, not final provenance: it initially predated later pool/placement and runtime probe additions.
2. Run normal SDK Wasm and Candid checks on final diagnostic bytes; verify root/schema and all business method contracts remain unchanged. Record the added diagnostic methods separately.
3. Use the same workload, topology, payloads, budget, tracing setting, and completion assertions. Drain setup/mask/reset/warmup work before taking baseline snapshots. Do not inject query-driven ticks into just one run.
4. Compare work totals, message counts, scheduler turns/yields, whole-message sums, and completion time between observer-only and phase-instrumented runs. Probe cost can change the execution schedule; a single empty-span calibration cannot undo that.
5. Derive workload sums/counts from before/after differences. A cumulative maximum is not subtractable: reset it for the interval or label it as lifetime maximum. Report the full sequence and any separately labeled first-message data.
6. Divide detail **exclusive** rows by the complete instruction total of that same instrumented workload. Keep the unclassified remainder. Existing Reactor entry/body/exit and nine inclusive phases form a separate overlapping ledger; do not add them to the detail exclusive totals.
7. Reject attribution snapshots with active/overflowed spans or unexpected traps. Do not infer an unseen layer's zero cost from an absent probe.

## Remaining review

The copied runtime additions now cover argument copying, generic Candid helpers, call encode/decode/dispatch, callback byte copying, Store acquisition/release, transport wire conversion, scheduler execution/reconciliation, global timer dispatch, and executor draining. These are synchronous function-body guards; no guard encloses an awaited future. `ExecutorPoll` measures the entire synchronous `poll_all` drain, not an individual poll. Nested future work is attributed to its own detail spans when present, and remaining future work stays in executor-exclusive time.

A second review finding was fixed in the copied source: the initially unconditional executor guard enclosed the profile query itself, causing a false nonzero stack depth. The current probe skips query execution with `!QUERY_EXECUTION.get()`. Mask changes requested inside the update's executor span are deferred until the outermost span exits; this preserves active LIFO accounting and applies the mask to subsequent workload execution.

Naming matters: `memory::encode_reply` and `decode_arguments` are also used by Reactor request/reply and coordination payload helpers. Their rows describe generic Candid encoding/decoding, not exclusively ingress argument or endpoint reply cost. The reviewed labels are now `candid_cached_encode`, `candid_cached_decode`, and `executor_drain`, matching those actual scopes.

A read-only source comparison against the priority snapshot found no missing baseline inputs. The current changes consist of instrumentation/control-query additions, diagnostic dependencies, and workspace pruning. The copied RRT lockfile removes 186 unused packages, adds no package versions, and changes no surviving registry source/checksum; the SDK lockfile is unchanged. Final source receipts must still capture the subsequently finalized telemetry source, including pool/placement/adapters and runtime additions.

The repaired metadata and callback table mappings have been inspected. Final SDK validation records, phase-artifact provenance, and matched measurements remain qualification gates. The source review found no additional blocker; it does not approve a performance conclusion before those results exist.
