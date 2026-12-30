# Root upgrades

An upgrade admits a compiled source contract, converts owner-local state and
rebuilds transient services. Replacing the executable does not convert saved
bytes. The default application policy requires logical and transport work to
drain before KEEP. See [conventions](authoring.md) for file ownership and
[status](../../../../docs/status.md) for supported boundaries.
Choose the application phase and its supported baseline in
[application evolution](../../../../docs/evolution.md) before planning a migration.

## Single-upgrade migration policy

Complete memory conversion in one synchronous canister upgrade. Deterministic
time slicing may pause and resume installation across scheduling rounds; those
rounds remain part of the same atomic upgrade. They introduce no application
await or separately committed migration step. The IC publishes the successor
code/application state only after the upgrade succeeds, and application entry
points do not observe intermediate conversion state. The
[formal IC upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
defines the old pre-upgrade, new instantiation/start and post-upgrade sequence
and restoration of prior state when it fails. Execution charges and diagnostic
logs follow the IC's own rules; rollback is not a promise to refund work.

The SDK does not provide background migration, a multi-message migration state
machine, dual live schemas or an application call-denial protocol for partially
converted memory. Normal scheduling may delay calls while installation runs.
Applications still establish their ordinary business/transport drain before
starting the upgrade, as described under [lifecycle](#lifecycle-and-pending-work).

Choose changes whose complete installed upgrade fits the selected runtime and
subnet limits. Include old teardown, compilation/installation overhead, new
startup/static replay, catalog admission, all owner conversions, target
validation/reindexing, source retirement/provider flush and transient rebinding.
The row-mapping loop alone is not the upgrade cost. Reserve temporary heap and
stable capacity and account for bytes read/written while old and new owners
coexist. Check the actual total install/upgrade budget and its slice limits;
neither an ordinary-update allowance nor a universal library constant is the
correct budget. See the IC [resource limits](https://docs.internetcomputer.org/references/resource-limits/#instruction-limits)
and [qualification guidance](../../../../docs/profiling.md).

Bounded synchronous loops and copy chunks may keep individual operations and
workspace manageable without splitting the upgrade into application messages.
For large stable structures, choose a representation and supported migration
scope that can preserve/move unchanged payloads where possible. A required full
rewrite that exceeds the complete upgrade budget is unsupported by this policy;
it does not silently become a resumable background conversion.

Conversion callbacks are pure owner-local transformations. Their helpers and
active configuration belong in the frozen interpretation policy, and their
custom work must be bounded by the author. Types and source contracts do not
prove arbitrary Rust effects or execution cost. There is no runtime purity
monitor or local undo journal. A failure after conversion starts traps for IC
rollback; a native host must restore/discard its whole failed Store/provider
image rather than continue from a caught panic. See
[authoring obligations](authoring.md#discharge-authoring-obligations-explicitly).

## Contract admission

Admission checks two independent properties:

- **Physical representation:** actual target layouts, including module cells,
  private collection nodes, allocator metadata and kernel records.
- **Interpretation:** frozen owner declarations, selected child versions,
  codecs, key ordering/equality/hash behavior, drop behavior and relevant
  configuration. Equal field sizes do not establish semantic compatibility.

The memory attribute includes its declaration file by default. Add interpretation
sources through `sources` and precomputed contracts through `dependencies`.
Generic markers require explicit, nonempty semantic dependencies. The author
must declare the complete relevant inputs; the macro cannot discover arbitrary
business dependencies or prove semantic equivalence. Active configuration must
be pinned explicitly when it changes interpretation.

Extra `sources` entries capture exact file bytes. Including a whole implementation
file also captures query helpers and formatting, so an application refactor can
change admission even when physical layouts stay equal. Prefer complete, frozen
interpretation inputs with explicit dependencies; review that closure before
narrowing a capture. Equal layouts never authorize dropping semantic policies.

Keep key aliases, tuple order and the concrete arguments of generic records
in the frozen memory file. For a separate `v1/types.rs`, add
`sources = [include_str!("v1/types.rs")]` to the memory declaration. The
compiler can give `u64` and `i64` keys the same layout and policy even though
they sort differently. Reflection can also omit a generic Hylix record's
codec or ownership policy. Include the sources that select the actual
fields, including the choice between `Cell` and `Shared`.

For an already installed version, keep the exact predecessor declaration
and its inputs. Adding a source or dependency changes its contract. Freeze
the new inputs on the successor and use the ordinary owner conversion.

The generated root catalog follows the owning module type closure and includes
kernel and allocator policies. Its compiled physical graph collects required
`NyxusData` recipes visible to reflection. A reflected Hylix `Record<Data>`
separately seeds the encoded `Codec` closure of `Data`, including erased
collection key/value types. An
incidental `Codec` implementation on native data does not enter that native
policy closure. Minima's opaque carriers include concrete encoded `Fixed`
contracts in their own recipes. Pin [QSketch and filter configuration](../../cdk-rsx-collections-minima/README.md#root-ownership-and-admission)
explicitly. Each child module's catalog entry owns its closure. There is
no automatic root-wide Collections or Wire policy. Unused
implementation families and tests do not enter another carrier's recipe; a
shared implementation family may deliberately use one complete source recipe.

Owning child groups are traversed at build time in field order. Nesting a
by-value group to compose many sibling attachments does not impose a separate
group-depth limit. Repeated group occurrences each retain their edges; module
types are interned separately so recursive child maps terminate.

Derived proofs capture the selected type declaration. They do not infer custom
Ord/Eq/Hash/Drop bodies, external helpers or arbitrary serializer equivalence;
keep those in the frozen owner's `sources` and `dependencies`. Manual opaque
`NyxusData` and `Codec` implementations must provide their own complete,
nonrecursive interpretation policy. Library recipes include implementation,
helper, engine and concrete encoded-key/value contracts as needed. The build-time
walk handles recursive typed edges; do not recursively evaluate child policy
constants through `Self`.

Add other application policies with `policies = [digest, ...]` or the owning
memory's dependencies. Libraries retaining interpreted Wire bytes declare
`wire::WIRE_POLICY` in their own frozen contracts; their DTO schema, custom
serializer meaning and exact peer schema also need owner/peer contracts. Plain
byte containers cannot reveal which Wire contract their bytes use. See
[Wire](../../cdk-rsx-wire/docs/guide.md).

Explicit SDK source recipes hash normalized production tokens and exclude
test-only items, comments and documentation. They do not expand arbitrary
`include!`, `env!` or feature-dependent expressions. Declare external files and
active semantic configuration explicitly. These build-host recipes and the
separate compiler/physical qualification are complementary. The emitted policy
metadata is used only during catalog admission; ordinary physical bindings do
not traverse or hash it.

The compiler/ABI fingerprint hashes selected files and standard-library sources
as raw bytes; owner `sources` also capture raw text. Those inputs can change even
when layouts stay equal. [Persistence qualification](../../../../docs/compatibility.md) can give
an exact reviewed SDK/compiler fingerprint an existing interpretation identity.
It cannot alias owner declarations or measured layouts. Unknown fingerprints
remain distinct; ordinary application code does not acquire a blanket waiver.

The [graph guide](../../cdk-rsx-graph/docs/guide.md#admission-and-current-scope) explains graph and saved
cursor dependencies. They pin interpretation within the root's complete physical
and semantic catalog; they do not validate external record IDs.

Declare a supported predecessor on the root attribute:

```rust
#[cdk_rsx::root(
    state = App,
    init = install,
    restore = reopen,
    previous = [memory::v1::Memory]
)]
pub mod memory;
```

When the Wasm restore callback compares a predecessor declared with
`module_memory!`, use
`<memory::v1::Memory as cdk_rsx_store::ModuleMemory>::CONTRACT`. This selects
the marker's default child group. Build the successor for the actual target
and install it over populated V1 state to exercise the Wasm restore branch.
[Ashroot restore example](../../../../tests/canisters/ashroot-probe/src/root/mod.rs#L54)

Only the current catalog or an exact declared predecessor is admitted. The
predecessor is compiled with the same selected root policies; changing a policy
does not silently authorize old bytes. Checked startup runs after static replay
and before opening saved native pointers. The target catalog is published only
after the callback succeeds with the app installed. Use the
[canonical builder](../../../../docs/building.md); raw Cargo Wasm lacks this startup guard.

Source and target must use the same
[memory profile](../../../../docs/runtime-memory.md#target-memory-profiles). Memory32 and
memory64 have different native pointers, private collection layouts and saved
platform geometry. KEEP does not convert between them. Keeping a platform
format number also does not waive physical or interpretation admission after
SDK source changes.

## Kernel and allocator freeze boundary

Owner V1→V2 conversion assumes the same admitted Store kernel, allocator and
compiler class. There is no general allocator, Store-directory or native-image
conversion path. Declaring a previous application memory version recompiles
its catalog with the current kernel policies; it does not restore the former
SDK implementation contract.

An eventual production freeze must define the complete persisted invariant,
including allocator/provider and Store rules, relevant macro and compiler/std
representation assumptions, used carrier contracts and semantic configuration.
Compatible implementation changes can share that identity only through the
[qualification tool](../../../../docs/compatibility.md). Exact implementation, dependency,
builder, startup and artifact identities remain reproducible provenance;
catalog equality is not a hash of the whole executable or proof of all SDK
behavior. A different invariant needs explicit migration, which is not supplied
for the kernel/allocators. Application business code and owner-local memory
upgrades remain separate from this boundary.

## Convert within each owner

Keep source and target contracts frozen in their owner's `memory/vN.rs` files.
The successor owns an explicit typed converter. Root conversion handles root
fields and delegates opaque children to their owners, recursively.

`Actor::upgrade` converts the root; `Upgrade::convert` consumes a child's
`Detached` ticket. Each data callback consumes only its own source data. Its child
callback takes old attachments, delegates changed children and attaches the
results. Read no ancestor, sibling, unrelated state, service or selector, and
never depend on sibling conversion order. Conversion is synchronous and
deterministic, without calls, clocks or unrelated global writes.

Move unchanged native collections into the target record without rebuilding
rows. A converter in the owning module can move a field directly:

```rust
fn convert_data(_: &cdk_rsx_store::Upgrade<'_>, old: v1::Data)
    -> cdk_rsx_store::Result<v2::Data>
{
    Ok(v2::Data { scores: old.scores, revision: 0 })
}
```

Here `v1` and `v2` are that owner's frozen memory modules; the target adds a
`revision` field and keeps the same `scores` type. Convert changed element
representations explicitly. Rebuild indexes when ordering, hashing or
interpretation changes. See the source for
[`Actor::upgrade`](../src/lib.rs) and
[`Upgrade::convert`](../src/scope.rs), and the
[owner-local Hylix conversion test](../tests/hylix.rs).
Converters do not reconstruct a historical migration chain at startup.

For changed Hylix rows, derive `Codec`, fieldwise `HylixValue` and `OwnedRecord`
on named structs. `Row::split_owned` yields nonpersistable `RowFields<'scope>`;
`Row::from_owned_fields` reconstructs the target. Move unchanged field owners,
construct added fields, and let discarded owners retire. The derive preserves
field visibility and requires the fieldwise ownership proof; a custom aliasing
contract cannot acquire safe transfers accidentally.

`hylix::transform::values` consumes a map while preserving keys, order and count.
It frees exhausted source nodes and builds balanced target nodes once, with
decoded scratch bounded by tree spines. `transform::map` supports filtering and
key changes through the general pop/insert path. Neither promises constant
temporary stable space for arbitrary target growth. See the executable
[named-row conversion](../../cdk-rsx-collections/tests/hylix_named.rs)
and [ownership API](../../cdk-rsx-collections/src/hylix/ownership.rs).

## Lifecycle and pending work

Reducer plans and their loans expire in the synchronous frame that
prepared them. For recorded actions, preserve the rules needed to replay
each supported payload version. Reopening the stored balances successfully
does not check whether the new reducer computes the old fees. Replay
original actions from a known starting point and compare the resulting
balances and indexes with the installed state. See `cdk-rsx docs
cdk-rsx-rechain docs/history-evolution.md` for reader compatibility.

Use root `check`/`shutdown` callbacks to enforce the app's supported pending-work
boundary. The generated controller switch holds new dispatch while SDK
callbacks retire. The installed root still checks executor quiescence and each
owner's retained work. Generated teardown releases registered transient roots.
[Pause outgoing dispatch for KEEP](../../cdk-rsx/docs/dispatch.md)

Library cache teardown follows SDK destructors.
[runtime memory](../../../../docs/runtime-memory.md) explains the typed persistent/Runtime boundary
and final owner/provider checks. A task timeout does not end a physical remote
handler or free its slot. No scope, guard, future or arbitrary Rust static becomes
a valid restored object merely because KEEP preserved its bytes. Rebuild service
bindings after conversion; see [runtime memory](../../../../docs/runtime-memory.md).

Teardown checks execute in the installed old program. A failed upgrade rolls
back to that program; compiling a replacement does not prove its teardown can
succeed. Once meaningful owners and physical work are quiescent, the admitted
new executable reclaims leftover transient page runs. Build-time persistent-data
admission excludes references into that domain. See
[runtime recovery](../../../../docs/runtime-memory.md#keep-and-measurement) for the boundary and
the separate possibility of leaked retained owners.

The generated root opens dispatch before calling restore. The app rebinds its
owners and rebuilds transient services for admitted pending work. A root
`check` callback must reject upgrade while work depends on live handlers or
transient bindings. `shutdown` releases explicit application resources before
generated teardown clears registered roots.

## Qualification

Compile both schemas and their declared conversion. Verify wrong source/layout
and semantic contracts reject before interpretation. Exercise ownership moves,
retirement and failed conversion, then actual matching-target install, KEEP, restoration
and trap rollback with populated state. The IC supplies rollback and installation
time slicing within its limits; queued updates cannot observe an intermediate
root. Native tests do not establish IC endpoint or lifecycle behavior.

Documentation-only changes do not require rerunning unchanged code tests.
[Building](../../../../docs/building.md), [testing](../../../../docs/sdk-testing.md) and [kernel](architecture.md) own the
commands and safety model.
