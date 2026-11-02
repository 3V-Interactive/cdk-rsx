# One synchronous upgrade: IC budget and qualification review

Reviewed 2 November 2026, 17:58 UTC. This is new research, not an amendment to
the frozen first-generation design or qualification evidence. No IC source,
SDK source, canister source, build target, or server was changed by this review.

## Decision

Use one synchronous `install_code` upgrade. Let the IC pause and resume that
operation through deterministic time slicing (DTS). Do not introduce application
continuation messages, background migration jobs, persistent progress cursors,
or a migration flag that denies ordinary application calls.

The current official application limits distinguish **300 billion instructions
per install/upgrade** from **40 billion per ordinary update**. The selected
frozen PocketIC runtime independently reports the same totals, with a 2-billion
instruction install slice. These are selected-runtime budgets, not a universal
constant to bake into Ashroot's API. [Official instruction limits](https://docs.internetcomputer.org/references/resource-limits/#instruction-limits).

All upgrade phases share the installation budget. Migration does not receive a
fresh 300 billion after compilation, pre-upgrade, startup, or admission. DTS
extends an execution across scheduler rounds; it does not reset its total
budget or turn it into multiple application transactions.

## Evidence: documentation, frozen executable, and current source

Keep these three kinds of evidence separate.

| Evidence | What it establishes |
| --- | --- |
| Official resource limits retrieved on the review date | Published application limits: update 40B, query 5B, install/upgrade 300B |
| Frozen executable's captured **effective** configuration | The actual selected application subnet used in our qualification had update 40B, query 5B, install/upgrade 300B, install slice 2B |
| Local IC working source | How the selected concepts are implemented in the inspected source; not proof that all current working bytes produced the frozen executable |

The frozen executable SHA-256 is
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
version `pocket-ic-server 16.1.0`. Its qualification session used a new application
subnet with `enableDeterministicTimeSlicing: true` and
`enableBenchmarkingInstructionLimits: false`.

The effective values below come from `runtime_configurations` in the existing
trace, rather than inferring the runtime from a defaults catalog:

`tests/tmp/ashroot-qualification-20261102-02/run-1-32/traces/native.000.seed/trace.json.gz`

Exact compressed trace SHA-256:
`41224e4ccb994dab2b4bee3d35734b499ba4446824f08ae8edcdcf292fca689f`.
The trace records the frozen server binary hash above.

| Captured field | Effective instructions |
| --- | ---: |
| `scheduler.max_instructions_per_install_code` | 300,000,000,000 |
| `scheduler.max_instructions_per_install_code_slice` | 2,000,000,000 |
| `scheduler.max_instructions_per_message` | 40,000,000,000 |
| `scheduler.max_instructions_per_slice` | 2,000,000,000 |
| `scheduler.max_instructions_per_query_message` | 5,000,000,000 |
| `scheduler.max_instructions_per_round` | 4,000,000,000 |
| `scheduler.install_code_rate_limit` | 2,000,000,000 |

The last value is a debit-repayment/rate-limit parameter, not a 2B total upgrade
limit. The per-round value is also not the total upgrade budget.

The existing `session/computation-catalog.json` reports catalog identity
`593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`.
The exact serialized catalog file has a different hash,
`bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229`.
Its `catalog_kind` is `compiled_source_defaults`; do not confuse either hash
or those defaults with the trace's effective runtime configuration.

The local IC source HEAD is
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Its working tree contains substantial
uncommitted work owned by another task. This review read it without changing it.
Inspected working-file hashes are:

| File under `/srv/shared/ic/` | SHA-256 |
| --- | --- |
| `rs/config/src/subnet_config.rs` | `e168eb929b47908879c25267334fb7105be7239f18590875760f3e27508ac4d6` |
| `rs/execution_environment/src/scheduler.rs` | `f4d47cc8344940ab9759add6e7ba1ee5e47a35f397da1d9a51139e18ae59b69b` |
| `rs/execution_environment/src/execution/upgrade.rs` | `cd2c70caeb97d391c9b11f08b94dd8269ec33de5a260959656364922752b1fb3` |
| `rs/execution_environment/src/execution/install_code.rs` | `b8ee4cc06cf84ef1cfbe63e33f897e0060541a78f2d000bb1c941d6cd9e97c13` |
| `rs/execution_environment/src/scheduler/round_schedule.rs` | `47dd8f0194901beba4eb04058616d7c36ac4eec7a1b21e533028a4999e209026` |

## What consumes the budget

The inspected `scheduler.rs` selects
`max_instructions_per_install_code` and
`max_instructions_per_install_code_slice` for both `InstallCode` and
`InstallChunkedCode`. Resumption of long installation uses the same pair.
`SchedulerConfig::application_subnet()` supplies 300B and 2B respectively.
System-subnet source defaults differ; they are not the application configuration
used by this qualification.

`execution/upgrade.rs` carries one `InstallCodeHelper` through the old
`canister_pre_upgrade`, new execution-state construction, `(start)`, and
`canister_post_upgrade`. It charges Wasm assembly and compilation through that
helper. `InstallCodeHelper::handle_wasm_execution` updates the remaining message
instructions after each Wasm phase, including its DTS slices. Source admission,
SDK rebind, owner conversion, index construction, final validation, and cleanup
must fit in what remains.

Keep measured upgrade costs as a whole-operation ledger: Wasm execution stages,
included page/API work, non-Wasm management/compilation charges, cycles, and
elapsed scope. A post-upgrade body counter alone cannot establish the total
installation cost. A successful migration below the total budget also does not
establish the maximum safe row count for another schema or projection.

## Atomicity and visibility

The formal interface specification defines the upgrade sequence as old
pre-upgrade, new instantiation including `(start)`, then new post-upgrade. It
forbids other canister entry points within that sequence and specifies atomic
rollback on a trap. With KEEP, the selected old heap image participates in that
same transaction. [Canister upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades).

The inspected source returns the clean original canister on `finish_err` and
keeps provisional upgrade state in its helper while paused. A failed conversion
therefore cannot publish a partly rebuilt database. Platform scheduling may
delay ordinary calls during a long upgrade; Ashroot does not need an application
call-denial mode to implement this.

Rollback concerns code and application state. It does not promise a free failed
attempt: the source retains relevant canister logs, charges consumed execution,
refunds unused prepaid execution, and accounts installation debit. Preserve
those observations separately from old-code/row/index/heap/stable-state checks.

The current general canister-overview page contains contradictory post-upgrade
failure prose. This review relies on the formal interface specification, the
inspected execution path, and the actual first-generation rollback checks,
rather than propagating that overview's contradictory statement.

The official execution-layer description explains DTS as subdivision of one
execution into deterministic slices across rounds. This is compatible with one
synchronous Rust migration loop and does not require application `await`.
[DTS execution model](https://docs.internetcomputer.org/concepts/protocol/execution/#deterministic-time-slicing).

## Other limits still apply

DTS does not split a single arbitrarily large memory copy into smaller copies.
A memory operation may overrun the slice even if the complete algorithm would
fit its total budget. Use bounded synchronous copies/visits with ordinary loop
boundaries inside the same upgrade. This does not require subsequent application
messages. [Slice-overrun behavior](https://docs.internetcomputer.org/references/execution-errors/#slice-overrun).

The published upgrade stable-memory access limits are 8 GiB read and 8 GiB
written, while the wasm64 heap maximum is 6 GiB; a canister's configured memory
limit can be smaller. Source and target allocations, work buffers, decoded
owners, index builds, and retirement must also fit their applicable limits.
Instruction headroom alone is insufficient. [Memory limits](https://docs.internetcomputer.org/references/resource-limits/#memory-limits).

Install-code rate limiting is separate from exhausting one upgrade's budget.
The frozen first-generation 1,000-row attempt hit
`CanisterInstallCodeRateLimited` after several installation attempts. Its error
and 44 captured ordinary-operation measurements remain preserved. A fresh
complete run of the same binaries passed after two bounded host retries, each
executing 100 ordinary scheduler rounds to repay debit. No instruction-limit
configuration was raised and no application migration was resumed in another
message. The official error guidance likewise distinguishes this temporary
installation refusal. [Install-code rate limiting](https://docs.internetcomputer.org/references/execution-errors/#install-code-rate-limited).

In the inspected source, successful and failed installation executions add their
consumed instructions to `install_code_debit`; scheduler accounting repays it
using saturating subtraction each round. Normal-round repayment is a host test
operation, not evidence that an application exceeded or extended the 300B total.

## Next qualification: preserve old evidence, prove a new generation

The first-generation native/mixed/manual artifacts and dated evidence remain
unchanged. They prove their recorded CRUD, integrity, KEEP, index rebuild,
engine-change, uniqueness-refusal, and late-trap cases. They did **not** capture
a complete upgrade instruction ledger or prove that one conversion crossed a
DTS slice boundary. Do not infer that from a cumulative install-debit refusal.

Changing Ashroot's implementation policy can change an otherwise unchanged
V1 schema's admitted contract. Newly compiling the same V1 source with an evolved
library is a new artifact generation. Qualifying that fresh V1 image against a
new V3 image must not be relabelled as admission of the old frozen binaries.
If old-binary admission is required, explicitly include its old interpretation
and test the actual old artifact.

A new evolution fixture can use paged primary/index snapshots and larger
populations without editing frozen fixture snapshots. Its migration matrix
should include:

| Change | Required evidence |
| --- | --- |
| Add/drop/reorder tables | Explicit source/target association, exact retained/transformed rows, new-table population, complete dropped-owner retirement |
| Add/change/drop indexes | Complete target indexes rebuilt from authoritative target rows, with old index storage retired |
| Add/change/drop FK or deletion policy | Target references validated against the final target domain; correct reverse entries and Cascade/Restrict behavior after upgrade |
| Change row encoding or engine | Explicit owner transfer, exact IDs/data as declared, no orphan storage, fresh indexed writes after KEEP |
| Invalid conversion | Duplicate new uniqueness, missing new parent, or invalid target row refuses atomically and preserves usable old code/data |
| Late failure | Trap after target construction/validation and before successful upgrade return restores the complete source image |
| Actual DTS | Real populated conversion exceeding the captured install-slice budget, multiple platform slices under one install call, exact final oracle and no application continuation state |
| Total/other limit refusal | Where feasible, a controlled failure preserves the old image; report actual reason and complete charged attempts |

Do not add an artificial spin loop merely to label a small migration as a
scaling result. Capture the effective subnet configuration and the complete
upgrade stages. A separate mechanism-only DTS probe may be useful, but it must
be labelled separately from real database conversion work.

## Second-phase CRUD stream and batch screen

After the new APIs settle, use a deterministic host-generated operation stream
and an independent complete-state oracle. Both candidate and handwritten
control must receive the same initial rows, keys, score ties, unique conflicts,
FK graph, operation order, successful work, expected refusals, and checkpoints.
Include repeated scalar updates, unchanged/changed projections, secondary top
100/range reads, primary pagination, FK moves, cascades, clear/repopulate, and
normal operations after an actual schema conversion.

Measure separate N1, N16 and N100 same-message cohorts, bounded by the declared
input/work limit. Establish batch semantics before implementation: prefix
completion and all-or-nothing admission are different contracts. Test expected
failure at the first, middle and last operation under the selected contract;
an explicit final trap must roll back the entire current IC execution in either
case. Do not compare different successful prefixes or silently skip refused
operations to improve totals.

Record body intervals separately from complete replicated instructions,
included page/API charges, completed work, cycles, final capacity/accounting
memory, and prepared/code/gzip bytes. Preserve per-operation samples and failed
attempts. Two independent fresh-state samples can check deterministic counters;
a separate sufficiently sampled timing cohort is needed before making latency
claims. The earlier counter-boundary/page-charge effect remains a reason to
avoid interpreting a body percentage as isolated computation overhead.

This review changed no fixture or runner source. Their next implementation
waits for settled core APIs and an exclusively owned target.
