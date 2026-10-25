# SDK cached Store growth qualification

Source baseline: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.
Patch: `sdk-growth-qualification.patch` (independent of `cached-host.patch`).
This patch is a proposed qualification fixture, not executed evidence. It has
been formatted and passed `git apply --check`; the build owner must apply it to
the accepted candidate, build fresh wasm64 artifacts, and run the app harness.
Do not infer a passing IC execution from this document.

## Scope and expected proof

The existing async-probe canister gains a child Growth module with an opaque
root attachment. Its two `Map<u64, Blob>` collections use retained and stable
placement. Each successful growth message appends 1,280,000 bytes per backing.
Payloads vary by ID, offset and backing, generated in 16,000-byte chunks inside
the canister. `growth_state` reads and checks every rooted payload byte; transport
messages contain only small counters. The harness independently checks counts,
bytes and checksum. No raw platform memory adapters are used.

The actual PocketIC app harness `async_probe::qualify` calls `qualify_growth`:

- `grow_both`: three separate normal `root::with` updates, each increasing actual
  Wasm and stable memory capacity as observed through IC canister status.
- `growth_query_discard`: two query executions grow both persisted blob maps
  through the existing trusted `with_store`/`Module::update` path. The query
  returns larger Store backend lengths and asserts increased arena counts.
  The next normal read must verify the old payloads; host physical capacities
  and the entire stable image must equal the pre-query snapshot. Both query
  executions must report the same temporary sizes. This endpoint deliberately
  bypasses the generated query-write guard solely to qualify IC query discard
  of a mutated SDK-owned Store. It is not an app pattern or new API.
- `growth_scope_trap`: mutates both maps and traps before the normal root write
  frame finalizes, with the SDK Store still checked out.
- `growth_capacity_trap`: uses the same SDK Store and installed root, explicitly
  verifies both Store arena counts and backend lengths grew, then traps while
  HostedStore remains checked out. The inner Module update has finalized; the
  enclosing IC execution has not committed. Both trap cases must restore all
  rooted payloads, physical capacity counts and the entire stable image.
- `grow_both`: retries successfully as batch four, proving the restored runtime
  can reuse its cached allocator bounds and backend state.
- Existing inflight keep-upgrade rejection is followed by exact Growth-state
  validation and batch five using the old runtime.
- Existing stopped/drained keep-upgrade preserves the full stable image and
  every Growth payload, then batch six grows both memories with the new runtime.

Retained evidence is all rooted payload bytes plus physical page counts; this
fixture does not claim a byte-exact snapshot of the whole retained memory.
Store `StorageStats.physical_bytes` describes backend-accessible lengths, which
are separately distinguished from host physical Wasm/stable page capacities.
The fixture forces allocator arena/backend growth, not a descriptor-page-cache
rollover at 64 resource slots. The failed upgrade here is a pre-upgrade quiescence
rejection, not a new-binary post-upgrade trap; the broader upgrade suite must
cover startup failure and restoration as well.

## Running

Apply `sdk-growth-qualification.patch` to the chosen candidate. Build both
async-probe revisions and the native app harness through the existing
`ver1/tools/wasm-retain/build-apps.sh` / `ver1/tools/run-examples.sh` flow, or the
current qualification orchestrator. The final app JSON adds
`sdk_cached_store_growth`, `growth_after_rejected_pre_upgrade`, and
`growth_after_successful_keep_upgrade` under async-probe evidence. Archive the
actual applied sources, compiler inputs, Wasm hashes, harness hash and results.
