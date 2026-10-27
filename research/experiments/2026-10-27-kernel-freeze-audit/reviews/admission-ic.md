# Admission, startup and IC source review — 2026-10-27

Read-only source audit of SDK `931f8c8087fa15cfeab56eb2f3979f7010e3f06d`
and harness `ff2d9adeeaa2f959d32f5d8ba6079a3f8f7765f3`. Read repository
instructions and SDK upgrades/kernel/runtime-memory/building/testing/status
guides. No source edits, Cargo, builds, tests, server or benchmark operations.
This file is the reviewer's only write. Existing composition reviews informed
navigation; conclusions below were checked against current source.

## Verdict and decision boundaries

No demonstrated present startup/admission correctness defect was found in this
lane. A first-version freeze can postpone **kernel/image conversion**, provided
the frozen unit is the complete qualified closure below, rather than merely the
public allocator and Store types. This does not qualify all unsafe carrier
implementations, all application semantic closures or production deployment.

Three conditions matter before calling a freeze useful:

1. **Independent allocator/Store evolution is not presently supported.** Changes
   to their admitted implementation recipes, compiler class or used carrier
   contracts reject the previous image. The root's `previous = [V1]` facility
   does not bridge that change. If the intended promise is “freeze a few structs
   while continuing to modify runtime helpers/compiler,” that promise is blocked
   by current exact admission. Freezing the broader closure is the lean current
   choice; splitting truly transient implementation files before freeze is an
   optional design change requiring qualification, not a reason to bypass hashes.
2. **Application semantic closure remains an author obligation.** A same-layout
   feature-selected comparator, external codec helper, macro expansion or saved
   Wire schema omitted from declared dependencies can keep the same catalog.
   There is no compiler proof that arbitrary semantics are completely listed.
   Close/pin those explicit inputs for the actual application before relying on
   KEEP. This is an existing documented boundary, not evidence that the reviewed
   production allocator contains an unsafe feature switch.
3. **Catalog identity is not full artifact identity.** Freeze the reviewed
   canonical builder, startup transformer, lifecycle implementation, exact
   configuration/dependency lockfiles and prepared Wasm with the catalog.
   Equality of the catalog alone does not attest every such source input.

No runtime check, migration adapter, historical kernel copy or source-policy
registry is proposed by this audit.

## Actual fingerprint closure

All SDK source references in this section are relative to
`/srv/shared/code/newstack/cdk-rsx/`.

| Input | Current source and effect |
| --- | --- |
| Compiler/ABI class | `ver1/crates/cdk-rsx-memory-abi/build.rs:51` hashes `rustc -vV`, exact rustc executable, one rustc-driver shared object, all `libLLVM*` entries and every file recursively below the selected `rust-src/library` directory. Lines 121–133 add target, architecture, pointer width, endian, target features/atomics, panic and exact `CARGO_ENCODED_RUSTFLAGS`. Lines 135–149 add ABI manifest/lib/catalog/rooted/tagged/build sources, ABI derive manifest/source and platform manifest/profile. These are **raw file bytes**. Comments, tests and unused std source changes in this set change admission too. Build paths can enter through explicit flags/remappings. |
| Physical kernel | `ver1/crates/cdk-rsx-store/src/catalog.rs:4` explicitly roots the directory plus Nyxus Heap, slab/span and page-header layouts, including arithmetic-only metadata. `digest` at line 20 incorporates allocator and Store policies and root policies. |
| Store implementation | `ver1/crates/cdk-rsx-store/src/lib.rs:391` covers Store lib/backend/scope/children/catalog/binding/hylix, Store derive manifest/source, executor `root_control.rs`, `hot_control.rs`, `lifecycle.rs`, platform profile, root procedural macro and SDK `transient.rs`. Changing read/bind/conversion helpers can therefore change the saved catalog despite equal persisted layouts. |
| Allocator/provider implementation | `ver1/crates/cdk-rsx-engine-nyxus/src/lib.rs:21` covers allocator/data/derive plus platform lib/profile/page reservation/transient/runtime heap/wasm/allocation/stable capacity/memory/error/region/page pool. Ordinary Global allocator and other transient helper implementation are in this retained-image admission closure. |
| Hylix | `ver1/crates/cdk-rsx-engine-hylix/src/lib.rs:17` covers arena/working set/plain/codec/context/hot-context/derive and selected platform providers. The memory attribute adds HYLIX_POLICY when that module selects Hylix (`ver1/crates/cdk-rsx-store-derive/src/lib.rs:150`). |
| Every module | Rooted catalog hashes compiled physical and interpretation digests, owner semantic contract, Hylix encoded size and ordered owning edges: `ver1/crates/cdk-rsx-memory-abi/src/rooted.rs:99`. Dynamic ChildMap instances require no separate discovery because the child type is declared. |
| Owner declaration | `ver1/crates/cdk-rsx-store-derive/src/lib.rs:194` hashes `include_str!(source)` plus explicit `sources` and `dependencies`. That default declaration file is raw text. Formatting/comments and collocated helpers can change this contract. Generic memories require a nonempty dependency list at line 82; that checks presence, not semantic completeness. |
| Used carriers | `ver1/crates/cdk-rsx-memory-abi/src/lib.rs:200` adds native Nyxus interpretation policies from the physical graph and a distinct encoded Codec closure for `Record<Data>`. No blanket root Collections/Wire policy is added. Unused Codec implementations on native data stay outside the encoded context. Minima's opaque handles supply their own concrete Fixed contracts. |
| Source recipe itself | `ver1/crates/cdk-rsx-source-policy/src/lib.rs:55` includes its manifest and normalized production implementation. Explicit Rust inputs are normalized, exclude recognized test-only items/docs/comments and track file dependencies (`:76`, `:204`). Non-Rust files are raw bytes. A used implementation family can deliberately include more algorithms than one instantiated type uses. |

The normalization exemption is not universal: ABI class files and frozen owner
declaration/source strings remain byte-sensitive. It would be incorrect to say
that every test-only or documentation edit preserves a complete root catalog.

Ordinary unrelated application business code is outside this fingerprint unless
the owner includes its file/dependency or collocates it in a captured memory
file. Source receipts archive a broader build provenance closure; they are not
the retained-memory admission policy. The old root-wide package scan is absent.

## `previous` uses the current kernel and current root policy list

`ver1/crates/cdk-rsx-macros/src/root.rs:181` constructs each predecessor with
the newly compiled `cdk_rsx_store::catalog::<PreviousMemory>()`. Lines 186–188
compare it using the same `__CDK_RSX_POLICIES` as the target. Store catalog
composition always uses the current ALLOCATOR_POLICY, MODULE_POLICY and
COMPILER_SOURCE_CLASS (`store/src/catalog.rs:20`, `memory-abi/src/rooted.rs:102`).

**Trigger:** change a pinned allocator/provider/Store helper, ABI source or
compiler/flags, then add the unchanged old memory marker to `previous`.
**Consequence:** its newly computed source digest differs from the old saved
digest and startup traps before conversion or saved-pointer access. A matching
format magic does not override this. This is conservative rejection, not old
kernel interpretation or automatic migration.

**Lean response:** keep the kernel/compiler/source policy closure fixed while
postponing kernel migration. Supported owner-local Data conversion can still be
designed later within that same kernel class. Do not add a saved-hash allowlist
or suppress the changed policy. A focused eventual regression should compile
same-kernel owner V1→V2 and independently show that a kernel-helper mutation
rejects even with `previous = [V1]`; verify unchanged old state after rejection.
This reviewer did not run or request that campaign now.

## Semantic/configuration boundary

`memory-abi/src/lib.rs:45` explicitly warns that equal `cfg` expression bytes
do not pin the selected branch. `source-policy/src/lib.rs:16` reads and parses
files; it does not expand arbitrary `include!`, `env!`, external proc macros or
active Cargo feature/environment meaning. `build.rs:121` does not hash all
`CARGO_FEATURE_*` or arbitrary build-script inputs. A full source receipt and
locked build establish provenance but do not automatically compose those facts
into the saved semantic digest.

**Trigger:** an equal-layout key's Ord/Hash/Drop or a Codec's meaning changes
through unlisted helper/configuration/dependency inputs, with unchanged owner
source/declaration and policy literals. **Consequence:** a structurally valid
image can be admitted under changed interpretation; a B-tree can acquire the
wrong ordering or saved bytes the wrong decoder. Empty primitive policy values
are no logical-schema proof. The Principal admission proof makes this explicit
(`engine-nyxus/src/data.rs:215`): inline physical/data safety is separate from the
external semantic schema.

**Lean response:** keep custom semantics in frozen owner source dependencies;
include an explicit const contract for the selected semantic feature/config and
pin external implementation/schema inputs or a deliberately frozen encoder.
Review this closure for the actual app. Existing source-policy tests exercise
helper/Ord/Drop edits and ignored unlisted inputs
(`/srv/shared/code/newstack/tests/tools/test-source-policy.py:243`); they do not
prove unlisted configuration or helper discovery. An eventual focused test
should show equal physical layout but changed selected semantic contract rejects.
No arbitrary configuration discovery or additional runtime scans are needed.

## Startup ordering and retained anchors

Current prepared startup has the required order in source:

1. `ver1/crates/cdk-rsx-wasm/src/lib.rs:295` rejects a raw Wasm start function.
   It requires one ordinary nonshared target-profile memory, fixed stack and
   linker bounds, valid IC import widths, and active initializers wholly inside
   the static zone and below `__data_end` (`:230`, `:279`, `:401`).
2. The generated post-upgrade wrapper checks bootstrap, provider geometry and
   high-water/complements without calls or mutations (`:640`), then consumes the
   clean marker (`:750`). It resets SDK controls plus `[STACK_SIZE, __data_end)`
   and replays active initializers as passive segments (`:503`). Fresh module
   globals supply the new stack pointer; old stack bytes/unused static tail are
   not an arbitrary persistent Rust heap.
3. It invokes compiled catalog admission after replay and before original Rust
   lifecycle (`:531`). Admission uses newly compiled metadata, stack hashing and
   fixed bootstrap digest bytes, without opening saved allocator/module pointers.
4. Root callbacks require admission, and publish the target digest only after a
   successful callback installs App (`macros/src/root.rs:250`). Provider recovery
   validates saved compact ownership and releases only Runtime runs before new
   allocation (`platform/src/wasm.rs:103`).

Hylix still depends on retained Nyxus kernel anchors. `store/src/hylix.rs:1`
documents retained Record, directory and child metadata; `store/src/backend.rs:478`
stores the directory address in the protected bootstrap page and checks
alignment/domain bounds on reopen. Encoded stable rows do not provide a separate
heap-independent image or waive compiler/kernel admission.

The clean marker records old-program successful teardown, not a proof of
application drain. `cdk-rsx/src/lib.rs:109` checks callback/executor readiness,
then app check/shutdown and SDK shutdown. `cdk-rsx/src/transient.rs:63` rechecks
known roots/providers before publishing. `transient.rs:24` explicitly cannot
discover undeclared statics or forgotten strong clones. Persistent NyxusData
must not point into Runtime; manually false unsafe admission or raw-codec pointer
escapes violate that contract. Forgetting a transient owner of retained Rc/Box
can leak retained counts; recovery does not guess old destructors. These are
acceptable explicit limits for the stated ownership model, not a reason for a
new tracing/census mechanism.

The compiled catalog does not itself include the whole final startup/teardown
implementation. MODULE_POLICY lists root procedural macro and transient helpers,
but does not directly capture `cdk-rsx/src/lib.rs` (`static_canister!` and
`assert_upgrade_ready`), call callback accounting, timer/executor machinery,
`cdk-rsx-wasm` transformer or Python builder. The root macro's invocation of
`static_canister!` is not expansion hashing. Freeze these as reviewed operational
inputs and retain exact prepared artifact receipts. Current canonical builder
already archives local packages/configuration, compares before/after sources,
records the exact Wasm tool hash and outputs checksums
(`ver1/tools/build-app.py:236`, `:439`, `:484`, `:501`). Its default source archive
does not include registry source bytes (`:255`); lockfile checksums and any
semantically used external contract pins remain material.

## IC source reviewer lane

Reviewed local IC is dirty source at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`; it is not the measured server's
provenance. Exact current-source observations:

- `/srv/shared/ic/rs/execution_environment/src/execution/upgrade.rs:294` chooses
  KEEP handling and deliberately takes memories after old `pre_upgrade`, rather
  than the clean rollback snapshot. `:956` keeps main memory only for explicit
  `wasm_memory_persistence = Keep`. `:977` requires explicit persistence options
  for an old enhanced-persistence image and rejects KEEP for a new image lacking
  that capability marker.
- `/srv/shared/ic/rs/execution_environment/src/hypervisor.rs:469` replaces fresh
  new memory with preserved old Wasm/stable memory while keeping new executable
  state/globals. The SDK's explicit fresh-static replay is therefore necessary.
- `/srv/shared/ic/rs/execution_environment/src/execution/upgrade.rs:366` runs new
  start, if present, before post-upgrade. The SDK transformer rejects a raw start
  to prevent a pre-guard retained-image interpretation path.
- `/srv/shared/ic/rs/execution_environment/src/execution/install_code.rs:1061`
  restores the clean canister on failed install/upgrade. Logs and consumed
  execution/accounting effects remain; this is rollback of provisional Wasm and
  memory changes, not a free failed attempt. This supports relying on IC rollback
  after consumed marker, static reset, conversion or target publication failure.

Independently read/hash checked the frozen measured PocketIC binary:
`/dev/shm/newstack-schnorr-radix-r4-20261027/frozen/pocket-ic`, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
This does not prove that binary was built from today's dirty IC source. 64-KiB
Wasm growth geometry is separate from 4-KiB logical page accounting and traced
metered regions; no page-cost or performance inference is made here.

## Qualification limits and useful focused evidence

The existing composition README/reviews record same-candidate populated KEEP,
wrong-contract rejection and save-then-fail rollback. Their exact source/artifact
cohorts remain their authority; they do not establish upgrade from the earlier
SDK control, every future application, a different compiler or a new binary.
The moved memory-ABI probe explicitly has no retained root and cannot qualify
KEEP (`/srv/shared/code/newstack/tests/canisters/memory-abi-probe/README.md:1`).

Before freezing an actual release artifact, retain the exact compiler/class,
used module/carrier/config/dependency closure, builder/tool receipt and prepared
Wasm; use existing focused matching-target tests for populated KEEP and rejection
rollback. Useful boundaries include skip-pre-upgrade/dirty marker rejection,
wrong same-size interpretation rejection, owner conversion failure after partial
work, registered old-code destructor checks and Hylix anchor restoration. Static
Wasm tests already inspect guard→marker→reset→admission ordering and initializer
bounds (`ver1/crates/cdk-rsx-wasm/tests/profile.rs:54`, `:198`). No test or
measurement result was generated in this audit, and no production-readiness or
performance conclusion is drawn from the prior benchmark.
