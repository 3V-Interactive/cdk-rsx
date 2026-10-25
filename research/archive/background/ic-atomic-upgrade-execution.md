# Atomic IC upgrades across deterministic execution slices

Research date: 15 October 2026. Local replica evidence is pinned to
`60344996b38c27481445fb45b8f4372cb2673768` (31 March 2026), under `/srv/shared/ic`.
Sources and committed tests were inspected read-only, not built or rerun.
Public contracts were checked separately on that research date. This note complements
[Motoko's generated upgrade path](motoko-actor-upgrades.md).
The current Rust implementation and its subsequently executed qualification are
described in [actor-root installation](actor-root-installation.md),
[convention](../docs/convention.md) and [verification](../docs/ver1/docs/verification.md).
The pinned source analysis below is distinct from those tests.

## A long actor initializer can remain one atomic upgrade

The IC runs pre-upgrade, new Wasm start and post-upgrade under installation's
transactional boundary. Its deterministic time slicing (DTS) can pause these
computations and schedule them again across execution rounds. Canister code
does not need an async executor, a self-call or an application migration cursor
just because one upgrade takes several rounds.

The upgrade state machine explicitly represents paused pre-upgrade, start and
post-upgrade phases in
[upgrade.rs](../../../ic/rs/execution_environment/src/execution/upgrade.rs),
lines 42–96. The corresponding phases invoke `execute_dts` at lines 157, 357
and 482. Generated Motoko actor-body initialization runs inside the last phase.
The same scheduling facility applies to Rust-generated Wasm.

An ordinary pause preserves the running invocation. Injected instruction-budget
checks enter a host callback, whose sandbox execution thread waits for the
control thread to grant another slice. Resuming returns from that callback into
the same computation. Stack/local preservation follows from this mechanism;
the application has not returned or committed a checkpoint.
Sources: [instrumentation.rs](../../../ic/rs/embedders/src/wasm_utils/instrumentation.rs),
lines 983–997; [linker.rs](../../../ic/rs/embedders/src/wasmtime_embedder/linker.rs),
lines 940–951; [sandbox DTS](../../../ic/rs/canister_sandbox/src/dts.rs),
lines 150–161, 251–269 and 325–332.

The helper operates on staged state. Paused execution returns the clean canister
to replicated state, retaining unfinished changes privately; success publishes
the changed state, and failure discards this upgrade's staged changes while
retaining the clean state. Independently applied system/management changes are
not part of that rollback.
See [install_code.rs](../../../ic/rs/execution_environment/src/execution/install_code.rs),
lines 133–145, 470–501 and 857–912, and
[upgrade.rs](../../../ic/rs/execution_environment/src/execution/upgrade.rs),
lines 508–562. Execution charges, logs and certain system bookkeeping are not
all rolled back. The [system API contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
specifies lifecycle ordering and upgrade atomicity independently of language.

## Slices are neither unlimited work nor durable migration checkpoints

The [resource reference](https://docs.internetcomputer.org/references/resource-limits/)
checked on 15 October listed 300 billion instructions per install/upgrade, 6 GiB Wasm64 heap and
8 GiB stable-memory read/write limits for upgrade messages. These are distinct
limits. They do not promise that a custom transformation of an arbitrarily large
stable-memory database fits one upgrade.

The local application-subnet configuration has a 300-billion total installation
budget and a 2-billion maximum individual slice. Its system-subnet values are
different. The total is reduced across phases and includes charged compilation;
a fresh slice does not replenish the total. The public per-round/thread budget
is not the same parameter as a maximum Wasm slice. Some general documentation
still quotes older instruction totals, so use the dedicated resource reference
and the intended deployment configuration for capacity planning.
Sources: [subnet_config.rs](../../../ic/rs/config/src/subnet_config.rs),
lines 67–75 and 294–355;
[instruction limits](../../../ic/rs/embedders/src/wasmtime_embedder/system_api.rs),
lines 112 onward; [install accounting](../../../ic/rs/execution_environment/src/execution/install_code.rs),
lines 639 onward. No separate Wasm64 installation-instruction cap appears in
this local dispatch; its different cycle fee is a separate matter.

Replica checkpoints are also distinct from ordinary DTS pauses. The local
implementation does not serialize a paused Wasm stack. Before a replica
checkpoint it aborts paused executions, records an `AbortedInstallCode` with
the original request, and later restarts that request from clean state.
Application migration progress from the aborted attempt is not committed.
Sources: [task documentation](../../../ic/rs/replicated_state/src/canister_state/system_state.rs),
lines 520–547; [checkpoint abort](../../../ic/rs/execution_environment/src/scheduler.rs),
lines 1062–1072; [restart](../../../ic/rs/execution_environment/src/execution_environment.rs),
lines 4071–4084 and 4118–4126.

Execution rounds are associated with delivered consensus batches/block heights.
It is reasonable to say a computation spans several rounds/blocks, but not to
assume exactly one slice or one upgrade phase per block. A phase can finish and
the next begin in the same round.

## Which calls can run while an upgrade is paused?

| Work | Local implementation behavior |
| --- | --- |
| Target canister's replicated Wasm update, ingress method or response callback | Waits behind paused or aborted installation |
| Replicated query | Waits like other replicated work |
| Heartbeat/global timer | Not scheduled while installation remains pending |
| Incoming messages | May still be inducted into queues under normal admission rules |
| Nonreplicated ordinary/composite query | May execute against old committed application state from a certified snapshot |
| Already-issued remote effect | Not cancelled or drained by installation |

Paused and aborted install tasks take precedence over inputs
([canister_state.rs](../../../ic/rs/replicated_state/src/canister_state.rs),
lines 171–186). The ordinary scheduler excludes `ContinueInstallCode`
([round_schedule.rs](../../../ic/rs/execution_environment/src/scheduler/round_schedule.rs),
lines 291–299), and the input-pop path asserts there is no such task
([system_state.rs](../../../ic/rs/replicated_state/src/canister_state/system_state.rs),
lines 1071–1084). Thus no update can observe the conversion halfway through.
This is a statement about the target canister's Wasm execution, not a lock on
all management activity. The inspected
[upgrade regression](../../../ic/rs/execution_environment/src/execution/upgrade/tests.rs),
lines 936–965, for example uninstalls code after abort and checks retry failure.

The query qualification is an inference from a separate source path: the
[query handler](../../../ic/rs/execution_environment/src/query_handler.rs),
lines 449–478, obtains certified state; the
[query context](../../../ic/rs/execution_environment/src/query_handler/query_context.rs),
lines 205–249 and 819–851, clones it. Its validation checks running status and
method availability, without a paused-install guard
([nonreplicated_query.rs](../../../ic/rs/execution_environment/src/execution/nonreplicated_query.rs),
lines 44–67). Since installation publishes no partial application state, such a
query can see old state, never the staged half-converted heap. Certification may
also lag a completed upgrade. No direct upgrade-plus-query regression was found;
this is source-derived, not newly measured behavior.

Replica installation does not require the canister to be stopped, and atomicity
does not prove old callbacks are ABI-compatible with the new binary. Motoko
adds its own generated pre-upgrade guard against outstanding callbacks when
not stopped ([compile.ml](../../motoko_experiments/motoko_sha/src/codegen/compile.ml),
lines 5231–5244). This is separate from memory migration; this research proposes
no changes to the application's async machinery.

## Direct regression evidence in the replica repository

Inspected [upgrade tests](../../../ic/rs/execution_environment/src/execution/upgrade/tests.rs)
cover long pre-upgrade (line 295), long start (489), long post-upgrade (599),
post-upgrade trap after resumption (635), total-limit failure (655), abort/retry
(883), and all three long phases (908). Their failure helper compares the
original execution state while allowing system-accounting differences.

The [scheduler checkpoint test](../../../ic/rs/execution_environment/src/scheduler/tests/dts.rs),
lines 583–630, demonstrates abort at an actual checkpoint round followed by a
fresh multi-slice installation. The
[pending-install message test](../../../ic/rs/execution_environment/tests/dts.rs),
lines 1154–1216, keeps a queued update unexecuted while installation is pending.

The practical result is one bounded, atomic upgrade with automatic scheduling.
Persistent application cursors are needed when progress must survive successful
returns across separate messages, not merely because the IC pauses one execution.
