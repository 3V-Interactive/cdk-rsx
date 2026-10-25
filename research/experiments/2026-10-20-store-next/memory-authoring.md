# Memory authoring and rooted catalogs

Base: `6a19090e`; lane: `store-round2/memory`.

The first sections describe qualified source `be197097`; the generic extension
and full RRT/RRts coverage are recorded separately below.

The implemented declaration is:

```rust
#[cdk_rsx_store::memory(owner = crate::scores)]
pub struct Memory;
```

It defaults to local `Data`, `Children = ()`, `module_path!()` identity and the
declaration's source file. A root adds `data = (), children = Children`; a stable
owner adds `stable`. Optional `source`, `sources`, `contract` and `dependencies`
handle explicit interpretation inputs. Constructors and owner-local upgrades
remain ordinary owner code. The macro generates the private KEY, opaque marker,
actual cell ABI, physical digest cache, ModuleMemory impl, and stable adapter when
selected. No raw receiver/nightly feature is required in application crates.

The marker contains a zero-size type witness. ABI const evaluation follows only
certified Children groups, ChildSlot and ChildMap to freeze the complete owning
type closure and attachment edges. Duplicate and recursive module types occur
once. A reachable handwritten module without a declaration certificate, an
uncertified group, or an unsupported native physical layout fails compilation.
This is compilation of declared types, not a registry or saved-memory scan.

`const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<Root>();`
automatically includes the native allocator roots/private headers, Store
directory, every reachable module cell, compiled owning edges and module
contracts. Kernel policies are automatic. Stable modules also contribute their
actual fixed Codec::SIZE and STABLE_POLICY; their complete version source and
explicit dependencies cover positional codec/ownership interpretation.
External collection/custom interpretation policies remain explicit arguments to
`CATALOG.digest`, so Store has no Collections dependency.

Source capture cannot prove arbitrary encoder/Ord/Drop equivalence. In
particular, unchanged cfg text does not freeze its selected branch. Authors
must supply active semantic configuration through compiled dependencies. The
`bad-semantics` probe demonstrates this with an alternate 8-byte leaf codec:
source, native descriptor and fixed byte size match, but an explicit compiled
configuration digest changes. This boundary is preserved rather than claiming
automatic inference of arbitrary code semantics.

Admission still executes after fresh static replay and before opening any saved
allocator/module pointer. The application admits only its current catalog or
explicit frozen predecessor and publishes the target only after successful
construction/conversion/binding. There is no heap-independent stable root,
runtime schema discovery, local journal, ownership scan, or new durable cache.

All four SDK example canisters use generated memory declarations and rooted
catalogs. Measured source-line reductions against the base (after rustfmt):

| Canister | Frozen memory files | Admission file |
| --- | ---: | ---: |
| quickstart | 61 → 17 | 68 → 38 |
| shop | 131 → 43 | 72 → 38 |
| async-probe | 64 → 20 | 68 → 38 |
| stable-probe | 236 → 146 | 96 → 43 |

Stable-probe's new negative codec fixture is included in its new line count.
Quickstart/shop service boilerplate belongs to the separate service lane.

## Native verification

Exclusive target: `/srv/shared/code/icrustmem/ver1/target`.
Set `CARGO_TARGET_DIR` and lane TMPDIR before sourcing `ver1/tools/env.sh`.

```
cargo test --locked --manifest-path ver1/Cargo.toml \
  -p cdk-rsx-store -p cdk-rsx-memory-abi \
  -p quickstart-canister -p shop-canister -p stable-probe-canister
cargo test --locked --manifest-path ver1/Cargo.toml -p async-probe-canister
cargo check --locked --manifest-path ver1/Cargo.toml \
  -p stable-probe-canister --features bad-semantics
python3 ver1/tools/test-memory-authoring.py
python3 ver1/tools/check-rsx.py
```

Passed: 41 native tests, 13 existing compile-fail doctests, the alternate fixed
codec build, and the architecture check. Four new native cases establish the
zero-size opaque declaration, nested/repeated/recursive child closure,
same-layout semantic dependency rejection, and fixed stable-size rejection
beyond equal native descriptors. The independent-client compile runner checks
one valid root and six exact negative diagnostics: private key, private marker
constructor, private data field, missing child certificate, uncertified group,
and unsupported native enum layout.

The sparse checkout initially omitted the tracked `.cargo/config.toml`; it was
materialized with `git sparse-checkout add ver1/.cargo` before source freeze.
## Actual Wasm qualification

Producer source frozen at `be1970976cefe9e322a3829ed23c32da8761556f`.
The same exclusive physical main target was used sequentially for all six
canonical builds, then released to the service lane before the IC run. Every
receipt records `sourceUnchangedDuringBuild = true`; the runner checked 302
source/artifact inputs per variant.

Build each selection with:

```
python3 ver1/tools/build-app.py --manifest-path ver1/Cargo.toml \
  --package stable-probe-canister --name memory-NAME \
  --out-dir /srv/shared/code/icrustmem/rrt/tmp/store-round2/memory/artifacts \
  --offline --locked [--features FEATURE]
```

Selections: V1/default, V2/`v2`, trap/`trap-upgrade`,
bad-codec/`bad-codec`, bad-contract/`bad-stable-contract`, and
bad-semantics/`bad-semantics`. The latter has the same 8-byte leaf codec size and
native cell layout; its explicit active-configuration dependency changes.

The committed `rrt/tools/stable-lifecycle.mjs` runner was invoked with those six
artifact stems, this lane's `--source-root`, and `--bad-semantics` in addition to
the existing five required variants. PocketIC binary SHA-256:
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.

Result: **PASS**, ten lifecycle cohorts. Rejected changed-size codec, same-size
changed codec, arena contract, update trap, late conversion trap and forgotten
collection guards each preserved the complete stable image and old behavior.
Exact V1 and V2 KEEP rebuilt bindings without stable writes. Owner-local V1→V2
conversion preserved the exact 80-byte collection carrier and all shared
contents/counts, changed nine stable bytes, and left the high-water mark at
36,992 bytes within one 65,536-byte stable page.

Evidence lives outside the worktree at
`rrt/tmp/store-round2/memory/{native.log,compile-fail.log,build-*.log,artifacts/,lifecycle/result.json}`.
V1 Wasm SHA-256:
`628cf5f61192e9e0e7f6092f6ada99bd56f1d8683994ddf116cc1be48d99a76b`;
V2:
`f1551fac00db77059ec33cf01c0582486401cd4812d22e7791bd15e94dd88c8b`.
The result records all six hashes, producer commit, verified input counts,
server hash, expected trap diagnostics and stable-image digests.

This qualifies the source candidate's ordinary Store root and tested explicit
owner conversion, including nested child certificates. It does not prove all
possible custom codecs, arbitrary semantic equivalence, heap-discarding stable
restore, or Heavy16 performance. Other round-two source changes need their own
integrated qualification.

## Compile-time resource limits

The module graph scratch capacities are 256 distinct module/version types and
1,024 declared attachment fields. Nested attachment groups have depth below 32.
These are build-time limits with compile errors, not runtime module-instance or
collection-entry quotas. Only visited catalog records are emitted into Wasm;
unused scratch capacity is not retained. The underlying physical certificate
also retains its existing 512-type/4,096-edge/depth-32 static limits. Increasing
a source-level qualification limit changes the exact compiled policy class and
requires rebuilding the candidate; this gate used the stated limits unchanged.

## Generic declaration extension

The next pass retains the first candidate and its qualification above, then
extends the same declaration API to actual library generics:

```rust
#[cdk_rsx_store::memory(
    owner = crate::memory,
    data = State<D, E>,
    sources = [include_str!("cell.rs"), include_str!("node_table.rs")],
    dependencies = [D::CONTRACT, E::CONTRACT],
)]
pub struct Workflow<D: PayloadContract, E: PayloadContract>;
```

Type and const parameters, defaults, and where clauses are supported. Generic
markers expose an owner-private associated `Workflow::<D,E>::KEY`; their
constructors/binders can use `&Self::KEY`. Concrete markers still default to the
module KEY; `key = RUNTIME_KEY` gives a concrete key a distinct name and
`key = associated` selects an associated KEY for a concrete library marker.
All physical certificates are monomorphized. Generic physical digests use the
existing direct path rather than introducing a map/cache of instantiations.

Default identities now contain the module path **and marker name**, so two
markers in one frozen version file have distinct identities without repeated
family strings. Explicit overrides are not retained to preserve prototype names.
Actual payload/protocol/workflow-definition namespaces are a separate contract.

A generic declaration must provide nonempty semantic dependencies; omission
fails compilation. This cannot prove arbitrary dependency completeness: authors
must qualify type/const interpretation, including active configuration, with
the appropriate compiled contracts. Type names are never used as that proof.
Lifetime parameters are rejected because memory versions select static owned
representations; ordinary scope/view lifetimes remain outside the declaration.

The compile-only distinct-module scratch capacity is now 1,024. The emitted
catalog still contains only visited records, with no new runtime slot limit or
retained scratch space. The attachment/group and physical limits above remain.

Native generic verification passes seven catalog tests and fourteen independent
client compile gates. These cover actual generic install/read, type and const
defaults/where clauses, opaque/private generic keys, mismatched instantiation
keys, missing semantic inputs, equal-physical-layout semantic changes, stable
size changes, nested/recursive closure, and the existing concrete privacy gates.
Actual generic RRT/RRts root qualification is recorded in the following pass;
the first candidate's Wasm evidence does not automatically qualify this change.

## RRT/RRts authoring coverage

Generic API increment: `c73a3846`. The following coverage pass is based on the
reviewed Map candidate checkpoint `f2a04fe2`, merged without changing its data
operations. It converts 25 live frozen declarations in RRT and 11 in RRts:
Takt Workflow/Runtime, Reactor Runtime/transport, Rechain history/replay,
Fourcans, chat, rechain-basic, and the arena/callback qualification roots.
The arena fixture's local `version!` declaration generator is removed.

Each parent pins exact existing child v1/v2 markers; constructors, views,
owner-local conversions, record fields and behavior remain the same. Workflow
memory aliases instantiate the qualified generic Workflow marker, retaining
their explicit Data/Error PayloadContract dependencies. The seven workflow JSON
sources in each implementation are unchanged. Default module/marker identity
replaces repeated prototype memory-family strings; protocol and workflow
definition identities are unchanged.

The live roots now compile their complete catalogs from Children. Both
Fourcans roots have a native test asserting all 17 concrete modules, including
the seven typed workflow instantiations. RRts custom carrier interpretation is
an explicit module dependency (`CARRIER_POLICY`) wherever those carriers are
selected, including generic Workflow beside its Data/Error contracts. The
automatic closure therefore preserves the previous carrier policy qualification
without requiring a host to enumerate a library's internal owner types.
Collection and executable graph policies remain explicit root inputs.

No handwritten ModuleMemory/MemoryKey/catalog declarations remain in live
`memory/vN.rs` or admission files in either tree. Deliberate raw kernel test
doubles still use the low-level unsafe traits; they are not application
declaration adapters. The ordinary generic service views remain handwritten;
this pass does not claim generic service/actor macro generation.

Native verification on the physically distinct `perf-round12/const-sha` target:
RRT 129 behavior tests plus five compile-fail docs; RRts 129 behavior tests plus
five compile-fail docs; chat/rechain-basic eight tests; generic catalog seven
tests and fourteen independent-client gates. Both complete Fourcans catalogs
compile and contain 17 modules. Locked offline Cargo metadata succeeds for the
SDK and both application workspaces; architecture checks pass. Sparse tracked
workspace members were materialized rather than replaced by external symlinks.

The coverage increment is source-frozen separately for the actual RRT/RRts
Fourcans drain/KEEP gate below. It does not reuse the first pass's artifact
qualification or claim a Heavy16 performance measurement.

### Complete application qualification

Frozen producer: `3e548b62d4caeceb8b9ece871fc5a1b7fdd009c3`, following generic
API `c73a3846`. Both applications were built through their canonical packagers
on the physically distinct `/srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha`
target. The SDK and both complete workspace metadata documents resolve locked
and offline. Both build receipts report unchanged source throughout the build.

```
python3 rrt/tools/build.py --app fourcans --jobs 4 \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha \
  --pocket-ic PINNED_POCKET_IC --output OUTPUT/generic-rrt-build
python3 rrts/tools/build.py --app fourcans --jobs 4 \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha \
  --pocket-ic PINNED_POCKET_IC --output OUTPUT/generic-rrts-build
node rrt/tools/fourcans-lifecycle.mjs --source-root LANE_WORKTREE \
  --artifact OUTPUT/generic-IMPLEMENTATION-build \
  --output LANE_WORKTREE/rrt/tmp/store-round2/memory/generic-IMPLEMENTATION-lifecycle
```

Here OUTPUT is `rrt/tmp/store-round2/memory` outside the worktree; each lifecycle
output resolves there through the ignored lane tmp link. Both runs use the
unchanged committed lifecycle runner and the pinned PocketIC hash stated above.

| Implementation | Wasm SHA-256 | Verified source inputs | Result |
| --- | --- | ---: | --- |
| RRT | `97dfed834c1135d4ef64c4129b2096f2e28ce40f7a130aaff4131010b60f934d` | 628 | PASS |
| RRts | `f4b9c967146e266bbfaffeff61174c75e425abdf0e74fd6d7eb22b0cb042abb1` | 569 | PASS |

All five lifecycle cohorts pass for **both** implementations: heavy graph work
and exact typed block bytes; drained KEEP preserving history, replay data,
counters, peers and metrics; fresh work after KEEP; rejection with an original
Scheduled wait still pending without state loss; and completion of that original
wait followed by successful drained KEEP. The two 60-request work batches and
the pending-wait tail retain the existing workload settings and assertions.

Receipts and results are
`rrt/tmp/store-round2/memory/generic-{rrt,rrts}-{build,lifecycle}/` plus the build,
native-test and compile-gate logs in their parent output directory. No old
artifact upgrade, heap-discarding stable restore, generic service generation or
Heavy16 performance result is claimed. The later API rustdoc correction changes
an exact source-policy input; these artifacts remain explicitly attributed to
the frozen producer above, not a claim of byte-identical qualification for all
subsequent integrated source changes.
