# NativeMap actual-IC mechanism screen

This small canister compares `retained::NativeMap<u32, Head>` with
`retained::Map<u32, Cell<Head>>` using ordinary root/memory/bindings. It is a
mechanism screen, not Takt throughput or lifecycle qualification. The executable
contains four map fields, but each fresh canister populates only its selected
representation and head width; the unused empty fields add common setup cost.

The two concrete native slot widths are 1632 and 968 bytes, matching the current
Takt Node/Execution heads. They contain scalar/padding words and three aliases to
one immutable byte payload. The shape is synthetic; it does not reproduce every
Takt field, reference target or graph degree. Populations are 1 and 128, with
zero or 304 payload bytes. Static assertions check the slot sizes.

`populate` commits the initial values in a separate update. Each measured sequence
restores that population snapshot and performs one untimed no-op update before
taking counter/cycle baselines. It compares 32 operations in one call with 32
consecutive one-operation calls, without intermediate warmups or probes. Read,
scalar edit, head lookup plus three immutable body lifts, clone-and-insert and
monotonic-key remove/create churn use
the same domain values, checksums, DTOs and root bindings. The baseline retains
the original Cell location for edit. Existing-entry replacement is explicit;
missing replacement is checked before timing and must not create a key.

Clone-and-insert first reads an existing head and then inserts its cloned value;
it is not an isolated insertion measurement. A separate `clear` removes every
head while its Map owner remains attached, then bounded cleanup drains retired
resources. This captures the empty-owner lifetime that occurs for retained
completed Takt executions. Logical Wasm memory sizes do not measure live pool
slack; native allocation evidence and actual application behavior remain separate.

The public `run` reply is `[checksum, length, bodyInstructions, scopeInstructions]`.
Body cost covers the selected map views and operation loop. Scope cost starts
before `root::with` and ends after its finalization, before reply allocation.
Neither is a complete endpoint total. A returning-entry observer separately
includes decoding, guard, root access, reply allocation/encoding and teardown,
with its small matched overhead. Cycle debits are a separate metric. A bounded
cleanup sequence follows the measured operations; its complete-entry cost is
reported separately and added when assessing complete sequence work. Nothing is
subtracted as a fixed no-op base.

The harness reuses the existing pic-js session/install/observer helpers. Its
snapshot calls use the existing client's management-call API, with the records
from pinned `ic-management-canister-types` 0.11.0 and PocketIC 16's Rust wrapper;
there is no new HTTP client. Both modes have independent fresh canisters and
snapshots. It checks every returned checksum, final keys/counts/counters, full
padding and all three complete payload bytes, including after bounded cleanup.

The original mechanism evidence used Collections `e757e488` on phase-four
`e44b8efd`; it is historical evidence for those sources. The scripts now build
the current checkout, generate `.wire.json` from its typed endpoints, and use
the shared Wire client. The separate lifecycle runner covers late-trap rollback,
KEEP and 2 MB aliases. Real Takt behavior requires its full application gate.
