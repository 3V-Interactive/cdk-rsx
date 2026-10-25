# IC execution and measurement boundaries

The source review was refreshed on 18 October 2026. The measured server is
PocketIC 16.0.0, binary SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
Its release source is `fc21803c3c3a8dd452b3b58b959751c41fecb89c`.
The neighboring IC checkout is newer; its cost model does not describe this
binary. [The inventory](evidence/ic-execution-source-review.json) pins the
reviewed files and their exact digests. The preceding experiment's
[asset provenance](../../2026-10-17-store-next/ic-migration/provenance.json)
records the original official release-asset verification.

## Atomic installation and continuations

An upgrade's pre-upgrade, executable replacement and post-upgrade form one atomic
installation operation. Application mutation failure restores the preceding
executable and application state. Charged cycles and diagnostics are separate;
this is not a promise that every management status field is unchanged. The
[interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
defines the upgrade boundary. Our rollback probes additionally check callable V1,
all source values, adopted identities, Store counters, both memory capacities and
the executable hash.

DTS resumes the same paused Wasm execution. A Rust stack, closure and bounded
continuation can remain live between those slices. At the pinned source,
[post-upgrade resume](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/upgrade.rs#L800)
passes the paused execution back to its execution state; the sandbox
[resume request](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/replica_controller/sandboxed_execution_controller.rs#L750)
retains its execution identity. This does not imply a durable exactly-once
converter: replica abort/restart paths may discard a paused attempt and execute
again from its original state. An outer `FnOnce` is once per execution attempt.
Converters must remain deterministic without external effects.

Queued updates cannot inspect partially committed conversion. During a pending
upgrade, queries may execute against a previously committed snapshot. Observed
query results and queued update results are evidence for the particular run;
tick counts are not a DTS slice count. Explicit staged migration is a different
API: each message commits progress, admits observers according to its policy and
needs its own source-read and abort contract. Atomic consuming authority cannot
silently weaken that contract.

## Finite limits and reuse

The current official [limits](https://docs.internetcomputer.org/references/resource-limits/)
list a 300-billion-instruction upgrade budget and 8 GiB each for stable memory
access/read and write/dirty accounting during an upgrade. The stable-memory
capacity limit is a separate quantity. Wasm growth uses 64 KiB pages; the pinned
replica's distinct stable access/dirty tracking uses 4 KiB pages, with writes also
counted as accessed. The pinned deterministic tracker charges 64 KiB fault regions in both retained
and native stable memory through the live instruction counter. Stable hard-
limit bytemaps remain 4 KiB; the [body-counter source review](body-counter-metering-review.md)
traces these separate paths. These units must not be interchanged.

Source reads, destination writes and cleanup all share the installation's finite
budget. Freeing source chunks neither resets those budgets nor shrinks memory
already grown. Destination reuse can avoid additional backing growth and lower
live allocations. Only exact destination addresses or equivalent allocator
evidence establish reuse; a falling source live count alone does not.

Consuming source blocks requires collection-owned traversal and explicit proof
that no retained alias or later callback needs the destroyed bytes. The first
driver proposal limits authority to a direct, sole-inbound, reference-free Map
named once in a flat source root. Unchanged root handles may be adopted, but the
target cannot also adopt the consumed handle. Declaration-time source reads must
finish before destruction. A pure entry mapper receives values without Store
read authority. Nested opaque ancestors, dynamic child construction and private
collection pools require separate proofs; regular Map allocation-group results
do not establish HashMap private-pool handoff.

## What the receipts measure

The research `startup_instructions` counter runs from entry into post-upgrade
through the bind hook after conversion, activation and source cleanup. It
excludes module compilation, pre-upgrade and the lifecycle tail after that hook.
It is a useful conversion-and-cleanup prefix, not the exact complete install
instruction count. Charged cycles and observed elapsed time have their own
boundaries. The large-case cycle interval explicitly includes any queued observer.

Ordinary operation counters enclose the Store access scope, excluding ingress
Candid decoding and reply serialization. Mutation cases restore the stated
snapshot independently. Three restores of one completed population are repeated
states, not three independently populated canisters.

Store allocated/reserved counters and public management memory sizes are distinct.
Before/after backing extents are not measured peaks. Separate research artifacts
may instrument allocator high-water counters or events; their instructions are
not compared to uninstrumented performance artifacts. None of these measurements
is the replica's physical memory peak, checkpoint storage peak or a production
limit-boundary qualification. A 128/256 MiB logical payload is explicitly a bounded
sample, and can occupy much more backing space.

Repeated performance runs set `IcpConfig.canister_execution_rate_limiting` to
`Disabled`. At the pinned [PocketIC source](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/pocket_ic_server/src/pocket_ic.rs#L686),
this disables both instruction/install-code debit throttling and heap-delta
modified-memory rate throttling. Earlier raw metadata's installation-only label
is shorthand corrected here; the immutable measurements and actual flag stay
unchanged. This is a scheduling/admission exception, not a per-execution
instruction/page/memory-limit override. The distinct Benchmarking instruction
configuration is unused. [Source hashes and reviewed lines](evidence/ic-rate-configuration-review.json)
pin this correction.

The pinned [round scheduler](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler/round_schedule.rs#L711)
grants debit credits over scheduled entries. Advancing wall time alone is not a
promise that an idle canister drains its debit. The separate fresh/default
128 MiB control uses no scheduling exception and succeeds after its actual
bounded population updates. It is not an immediate empty-install control.
The public PocketIC 16 configuration does not expose a stable-access limit
override; a custom lower-limit fixture would qualify only that accounting
scenario, not the production boundary.
