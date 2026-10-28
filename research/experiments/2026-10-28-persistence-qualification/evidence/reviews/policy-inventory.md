# Persisted policy inventory and qualification boundary

28 October 2026. Read-only source review of SDK
`b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da` on `main`. No product edits,
Cargo/rustc/build/cache/server commands or delegation were performed. This file
is the review output, not an implementation or a compatibility approval.

## Recommendation

The proposed exact `(SDK scope, raw input fingerprint) -> baseline policy hash`
normalization is a suitable small design. Apply it only at identified SDK-owned
**leaf producers**, before existing semantic/physical catalog composition. Keep
the raw fingerprint and qualification receipt as build evidence. Unknown inputs
retain their raw identity and cannot claim a qualified old contract; normal
publication must reject an unknown attempted normalization.

A library-owned scope ID identifies one precise producer/recipe boundary; it
does not promise that every implementation under that name is compatible. The
retained value is a concrete baseline contract hash, and only an exact approved
source/configuration tuple may emit it. Owner/custom policy hashes remain raw
inputs in a separate API path. Initially expose no general application override
for the SDK lookup.

Do not normalize an entire rooted catalog, Physical digest, owner semantic hash,
generic dependency list, or an arbitrary `[u8; 32]`. Those would erase independent
safety dimensions. No runtime old-digest acceptance list, schema registry,
compatibility decoder or migration is needed for this design.

Two implementation details are essential:

1. `declaration_policy` embeds its producer's source recipe together with owner
   tokens. Its producer needs a separately qualified, canonical contribution;
   its **owner declaration must remain outside normalization**.
2. The canonical build must verify the exact trusted implementation/codegen/tool
   closure and the outputs actually compiled. Catalog equality alone is not
   proof that an arbitrary SDK checkout or build tool is qualified.

## 1. What the saved catalog hashes today

Primary paths: `cdk-rsx-store/src/catalog.rs`,
`cdk-rsx-memory-abi/src/{catalog,rooted,lib}.rs`, and
`cdk-rsx-macros/src/root.rs`, all beneath `ver1/crates/`.

`Store::Catalog::digest` combines:

- A compiler/source class, including its occurrence in the nested kernel-policy
  and explicit-policy digests, as well as in the outer rooted digest.
- Physical certificates and interpretation digests of PhysicalDirectory and
  Nyxus Heap/Slab/PageHeader, including arithmetic-only allocator roots.
- Every module in the statically declared owning child closure: its actual
  PhysicalModule certificate, typed interpretation closure, owner semantic
  contract, optional Hylix encoded size, and ordered named attachment edges.
- `ALLOCATOR_POLICY` and `MODULE_POLICY` through an independently framed kernel
  policy digest.
- The caller's explicit ordered root `policies = [...]` inputs.

Physical hashing includes `RECIPE_VERSION`, node kind/size/alignment, array
length, tag representation/values/names, and ordered edge role, variant, offset,
target and field name. Type display names, pointer addresses and TypeIds are not
identities. Keep this actual target graph unmodified by normalization.

`Physical::interpretation_digest` walks required `NyxusData::__NYXUS_POLICY`
values in the native graph. A native `CodecCarrier<T>` separately seeds the
encoded Codec graph, whose entries contribute `__CODEC_POLICY` **and SIZE**.
Generic arguments and record/enum fields are traversed with visited sets.
An incidental Codec implementation on native-only data is not included. Minima
carriers explicitly compose their logical Fixed contracts into their native
proofs. There is no automatic global Collections or Wire policy.

The root macro admits its current catalog or explicit `previous` catalogs,
compiled using the same selected root policies. A successful predecessor
conversion is a different claim from same-contract SDK compatibility. The new
qualification mode must distinguish those two outcomes.

## 2. Exact compiler/ABI source class

`cdk-rsx-memory-abi/build.rs` produces `COMPILER_SOURCE_CLASS` in
`OUT_DIR/compiler_class.rs`, under `cdk-rsx-compiler-source-class-v1`.
Its exact inputs are:

| Input | Current treatment |
| --- | --- |
| `rustc -vV` | Entire reported text |
| Selected RUSTC executable | Raw file bytes |
| `librustc_driver-*.so` | Exactly one, raw bytes |
| `libLLVM*` backend files | Sorted names and raw bytes, including linker-script content |
| Pinned `rust-src/library` | Every recursively found file, sorted relative names and raw bytes; symlink entries reject |
| Target/configuration | Exact named values of TARGET, CARGO_CFG_TARGET_ARCH, CARGO_CFG_TARGET_POINTER_WIDTH, CARGO_CFG_TARGET_ENDIAN, CARGO_CFG_TARGET_FEATURE, CARGO_CFG_TARGET_HAS_ATOMIC, CARGO_CFG_PANIC, CARGO_ENCODED_RUSTFLAGS |
| ABI implementation | Raw `Cargo.toml`, `src/lib.rs`, `src/catalog.rs`, `src/rooted.rs`, `src/tagged.rs`, `build.rs` |
| Tagged derive | Raw `../cdk-rsx-memory-abi-derive/{Cargo.toml,src/lib.rs}` |
| Platform geometry | Raw `../cdk-rsx-platform/{Cargo.toml,src/profile.rs}` |

This is not only a compiler binary hash: editing a comment or test in those ABI
recipe files, or any pinned standard-library source, changes the class. The
class also deliberately distinguishes encoded flags/path remappings. A compiler
or recipe normalization must be scoped to the exact target/profile/configuration
and exact raw class; never map a native host class to a Wasm class or cross the
memory32/memory64 profile boundary.

The class is not a complete build receipt. The canonical builder also fixes
release optimization/LTO/codegen settings and records package/features/lock and
artifact/tool identities; not all such fields occur in the class's explicit
environment list. Include them in qualification provenance rather than assuming
the class already covers every build option.

## 3. Shared source-policy producer

`cdk-rsx-source-policy/src/lib.rs` uses
`cdk-rsx-production-source-policy-v1\0`. Every `source_policy!` and
`declaration_policy!` includes these producer inputs:

- `recipe/Cargo.toml`: raw source-policy Cargo.toml bytes.
- `recipe/lib.rs`: normalized production tokens of source-policy/src/lib.rs.

`source_policy!` additionally includes either the caller file under label
`source`, or its explicit relative path labels and contents. Rust inputs are
parsed with syn and normalized as production tokens; non-Rust files remain raw.
Inputs are sorted by label, then names and bytes are length-framed.

`declaration_policy!` instead adds the selected derive input's normalized tokens
under label `declaration`. NyxusData and Hylix Codec derives emit it for the actual
selected record/enum declaration. Custom method bodies, comparator/Drop behavior,
external serializer helpers and active semantic configuration are not inferred.

The normalization removes documentation and items carrying `#[test]` or exact
`#[cfg(test)]`. It is not arbitrary cfg evaluation, macro/include expansion or
dependency discovery. For example, source text containing the same cfg
expression does not establish that the same branch was selected. Existing
author obligations for external sources/configuration remain necessary.

Changing the producer is unusually broad: it changes even unchanged owners'
derived interpretation hashes. Its Cargo dependencies and selected feature
configuration also belong in qualification provenance; the manifest text alone
is not a complete resolved-dependency fingerprint.

## 4. SDK-owned source recipe leaves

These are eligible **provenance leaves**, not permission to replace their
composed semantic contracts. Relative files below are relative to their listed
crate's `src/`, unless stated otherwise. Each source-policy leaf also contains
the shared producer inputs above.

| Leaf / owning crate | Exact explicitly selected source set |
| --- | --- |
| Store `MODULE_POLICY` | `../Cargo.toml`; `lib.rs`, `backend.rs`, `scope.rs`, `children.rs`, `catalog.rs`, `binding.rs`, `hylix.rs`; Store-derive Cargo.toml/lib.rs; executor `root_control.rs`, `hot_control.rs`, `lifecycle.rs`; platform `profile.rs`; macros `root.rs`; SDK `transient.rs` |
| Nyxus `ALLOCATOR_POLICY` | `../Cargo.toml`; `lib.rs`, `allocator.rs`, `data.rs`; Nyxus-derive Cargo.toml/lib.rs; platform Cargo.toml and `lib.rs`, `profile.rs`, `page_reservation.rs`, `transient.rs`, `wasm.rs`, `runtime_heap.rs`, `allocation.rs`, `stable_capacity.rs`, `memory.rs`, `memory/error.rs`, `memory/region.rs`, `memory/page_pool.rs` |
| Hylix `HYLIX_POLICY` | `../Cargo.toml`; `lib.rs`, `arena.rs`, `working_set.rs`, `plain.rs`, `codec.rs`, `context.rs`, `context/hot.rs`; Hylix-derive Cargo.toml/lib.rs; platform Cargo.toml and `wasm.rs`, `stable_capacity.rs`, `memory.rs`, `memory/error.rs`, `profile.rs` |
| Hylix Block `__CODEC_POLICY` | `arena.rs` |
| Hylix built-in Codec policy | `codec.rs`; used by scalar, tuple, array and other built-in codec implementations |
| Minima `MINIMA_POLICY` | `lib.rs`, `fixed.rs`, `storage.rs`, `workspace.rs` |
| Collections Nyxus native family | `nyxus/collections.rs` |
| Collections Nyxus shared carriers | `nyxus/shared.rs` |
| Collections Nyxus String | `nyxus/string.rs` |
| Collections Hylix Map/Set | `hylix/{mod,map,map_build}.rs` |
| Collections Hylix Queue/Vec | `hylix/{mod,sequence}.rs` |
| Collections Hylix Cell/Shared/Blob | `hylix/{mod,shared}.rs` |
| Collections Hylix SharedCell | `hylix/{mod,shared,shared_cell}.rs` |
| Collections Hylix String | `hylix/{mod,string,shared}.rs` |
| Graph shared `GRAPH_POLICY` | `cdk-rsx-graph/src/lib.rs` through the caller-file recipe |
| Nyxus graph source leaf | `cdk-rsx-graph-nyxus/src/{lib,adjacency}.rs`; its composed GRAPH_POLICY also includes the shared Graph policy and its explicit semantic domain |

The Minima collection crate supplies per-family SOURCE_POLICY leaves. Complete
production call-site inventory (dedicated test modules excluded):

```text
aeris.rs                 binary_fuse.rs           bitmap_set.rs
bloom_filter.rs          breadcrumb.rs            count_min.rs
counting_bloom.rs        cuckoo_filter.rs         ddsketch.rs
exaloglog.rs             frozen_hash.rs           frozen_sorted.rs
graph_sketch.rs          hash.rs                  hll.rs
indexed.rs              memento.rs               omni_sketch.rs
phobic.rs               prefix_sums.rs           qsketch.rs
ribbon.rs               set_sketch.rs            zor.rs
rateless_iblt.rs + indexed.rs
slot_arena.rs + indexed.rs
graph/algorithms.rs + graph/mod.rs
graph/csr.rs + graph/mod.rs
graph/delta.rs + graph/mod.rs
graph/pages.rs + graph/mod.rs
graph/pma.rs + graph/mod.rs
graph/mod.rs through its caller-file recipe (GraphEdge Fixed contract)
```

Those leaves are composed with MINIMA_POLICY, encoded key/value contracts,
explicit widths/version/configuration strings, Graph policy where used, and
the XXH64 helper contract (`hash.rs`). Leave this composition intact. A changed
width/version/comparator/key contract must still change admission even if the
implementation source leaf has a qualification record.

Hylix's manually encoded private stable allocator/collection layouts are not all
native Physical nodes. Keep declared format/geometry/encoding meaning in the
qualified library contract, including HYLIX_FORMAT, ALLOCATOR_FORMAT and the
selected platform profile. Compare explicit format/width/version facts in the
qualification gate; do not infer stable-layout equivalence from native descriptor
size alone. A source mapping is a reviewed assertion of the same library
interpretation, not permission to change these facts.

Minima Root and Collection native proofs directly use MINIMA_POLICY; CollectionId
and SlotId use their complete Fixed contracts. Fixed primitives/arrays/tuples,
FixedBytes/FixedText and `fixed_record!` frame explicit widths, declaration/field
names and child contracts. These are logical contracts, not arbitrary source
hashes to normalize. Native Nyxus built-ins use zero own policies where their
behavior is already covered by allocator/compiler recipes; retain typed child
traversal and the global allocator policy.

Store `Record<T>` has the composed native `hylix-record-v1` contract containing
MODULE_POLICY and HYLIX_POLICY, and marks T as a logical Codec carrier. Do not
replace this composed result by an opaque normalized constant: normalize its
identified SDK leaves and keep T's full interpretation closure.

## 5. Wire, derives and application inputs

Wire is a separate producer: `cdk-rsx-wire/build.rs` emits WIRE_POLICY under
`cdk-rsx-wire-source-policy-v1\0`. It raw-hashes Wire Cargo.toml/build.rs, every
Rust file beneath Wire/src and IC-Wire/src, IC-Wire Cargo.toml, SDK Cargo.toml and
SDK src/wire.rs, plus sorted `CARGO_CFG_*` and `CARGO_FEATURE_*` values. Comments
and tests in those raw files can change it. It enters a persisted catalog only
when an owner/library explicitly composes it for saved Wire bytes. DTO schema,
custom Serde meaning and exact route/peer contracts remain separate owner inputs.
A qualified Wire implementation change cannot authorize a changed positional
message schema or reinterpret saved retry bytes.

| Macro / source | How it enters now |
| --- | --- |
| Store memory attribute | Its implementation is in MODULE_POLICY; generated owner CONTRACT raw-hashes the declaration file, explicit sources and ordered dependencies |
| Root attribute | Its implementation is in MODULE_POLICY; explicit root policies and supported predecessor catalogs are separately composed |
| NyxusData derive | Implementation is in ALLOCATOR_POLICY; actual owner/type declaration goes through declaration_policy |
| Hylix Codec/HylixValue derive | Implementation is in HYLIX_POLICY; Codec declaration goes through declaration_policy; typed field codecs/SIZE remain included |
| Tagged derive / physical traversal | Raw implementation is in COMPILER_SOURCE_CLASS; actual tag/layout facts are in Physical.digest |
| Minima fixed_record macro | Implementation is in MINIMA_POLICY; generated Fixed contract retains field order/names and child contracts |
| Collections OwnedRecord derive, ownership helpers, service/export macro helpers | Not all implementation files are direct inputs of the catalog recipes listed above. The builder source closure records them; generated obligations/owner sources may add other coverage. Catalog equality is not a hash of the whole SDK executable. |

Likewise, hashing implementations and resolved third-party proc-macro/parser
dependencies are trusted computation inputs, not automatically a separate
persisted policy per dependency. Bind their exact implementation/package inputs
in qualification provenance. A changed lockfile or path/patch dependency must
not evade a record simply because the recipe's manifest text stayed identical.

Owner CONTRACT currently uses `semantic_contract(identity,
[include_str!(source), explicit_sources...], dependencies...)`; Hylix memory also
adds HYLIX_POLICY. Default identity is module path plus memory marker name.
Source text is raw, so comments/formatting in a frozen owner input also count.
Generic memory requires explicit nonempty dependencies. Root policies, manual
NyxusData/Codec/Fixed implementations, custom Ord/Eq/Hash/Drop/serializers,
configuration and saved-wire schemas remain author-owned obligations.

**Never feed those opaque owner/custom hashes through the SDK registry**, even
if their values resemble an SDK hash. Do not use a global untyped digest rewrite
table. An SDK-owned source scope must be bound to its declared recipe and actual
SDK call site; application calls to the public source-policy macros retain raw
behavior. Initially, SDK declaration-token edits can conservatively remain
contract changes; qualifying a library-owned declaration later requires its own
explicit scope, not a blanket rule for all derives.

## 6. Producer bootstrap and the non-circular design

The current declaration digest hashes the domain followed by sorted, framed
declaration and fixed producer recipe **bytes**. Replacing recipe bytes by a
recipe hash now changes the existing hash for every declaration. Knowing the
old recipe hash does not recover its byte contribution to that framed hash.

If retaining today's exact deployed baseline digest is required, the smallest
sound bridge is build-host-only frozen canonical producer-input data:

1. Compute the current producer's raw fingerprint independently of registry
   results.
2. An exact qualified producer record selects the frozen baseline Cargo/token
   inputs. Verify the selected canonical input data's hash.
3. Hash those canonical producer inputs using the existing framing **together
   with the unchanged actual declaration tokens**. Never normalize the completed
   owner declaration hash.
4. An unknown producer uses its own raw recipe, so it cannot impersonate the
   old declaration contract. The build report marks it unqualified.

These frozen inputs are hashing data on the build host, not old runtime code,
readers or migration logic. Alternatively, before a first production contract,
make one explicit contract-frame transition now: separate a qualified producer
contract digest from the variable declaration-token digest. That is simpler for
future maintenance but must not be presented as preserving existing baseline
hashes. It needs fresh initial images under the new contract.

Other SDK source leaves and COMPILER_SOURCE_CLASS are already fixed-output
producers, so exact scoped raw-hash -> baseline-hash mapping is sufficient for
them. Maintain existing semantic framing and keep their raw hashes in evidence.

Avoid self-reference by keeping registry **data**, canonical recipe data and
qualification receipts outside raw candidate recipe fingerprints. Fingerprint
the lookup/normalization/verifier implementation itself, fixed recipe definitions,
compiler and selected configuration. Track/hash the registry separately in build
receipts. Adding an approval row then cannot change the raw hash it approves.
Do not globally exclude arbitrary files or permit wildcard/prefix records.

Keep the final registry hash in the external build receipt, not inside the
normalized runtime policy being qualified. Approval metadata must not change
effective runtime constants. After committing the approved row, verify the final
prepared bytes equal the staged qualified artifact, or repeat the required gates
for the changed artifact; do not relabel a staging receipt as a fresh build.

## 7. Smallest fail-closed build workflow

One SDK-owned checked-in registry plus one host qualification command can serve
the initial design. Records should identify: scope/recipe version, exact raw
candidate input fingerprint, selected configuration/profile/toolchain class,
baseline contract value, immutable baseline source identity, reviewed
unchanged-interpretation declaration, qualification fixture set/results, and
canonical source/artifact/tool hashes. A record is explicit evidence, not an
automatically inferred compatibility theorem.

1. Freeze old and candidate source/dependency/configuration closures. Compute raw
   fingerprints using the shared host implementation of the existing hashing
   rules; do not reimplement Rust parsing in a Python approximation. Record
   resolved package/lock/checksum and local/path dependency inputs too.
2. Create a qualification-only staged mapping. Candidate test artifacts may use
   it, but their receipts must not claim a published qualified build. Do not
   auto-create approved records from whichever source happens to be checked out.
3. Build both versions through the canonical builder for each explicitly
   supported target/profile. Verify the generated raw/effective policy constants
   actually used, against independently recomputed inputs and the staged record.
   Existing content freshness and before/after source snapshots are necessary
   provenance but not this verification by themselves.
4. Compare unchanged owner semantic inputs, explicit SDK format/geometry/version
   contracts, encoded widths, owning edges and actual target Physical graphs.
   Native Wire descriptors are target-independent
   interface metadata, not a substitute for Wasm persisted-layout facts. Use
   matching-target qualification metadata or a frozen no-predecessor fixture
   whose actual old->new current-catalog admission proves equality. Do not count
   a previous-schema conversion as same-contract SDK compatibility.
5. Run focused native gates and real old->new populated install/KEEP/reopen,
   continuing reads/writes/retirement/reuse and late-trap rollback. Preserve exact
   bytes/identities/ownership and original source receipts. Include per-family
   cases for changed SDK scopes, not a universal claim from one small canister.
6. Commit an approval record only after the reviewed declaration and required
   gates pass. Normal canonical publication verifies its exact current source,
   toolchain, profile, registry and compiled-value binding. Unknown, stale,
   incomplete or mismatched records cannot publish a retained compatibility
   claim; absent normalization retains a distinct raw contract and fails KEEP
   against the old image.

The verifier/toolchain identity is a trust input. Candidate code cannot approve
itself merely by emitting the desired baseline digest. Build qualification must
also cover trusted startup preparation, code generators and helpers outside the
direct persisted recipe closure. Registry/package versions alone are not exact
source qualification. This can remain build-time work: the runtime keeps its
single exact current/explicit-owner-predecessor catalog comparison.

## 8. Required negative checks and limits

- Change an owner declaration, explicit source byte, dependency, comparator
  contract, encoded size or field/tag/attachment/allocator layout: admission must
  change or reject, even with a valid SDK implementation record.
- Unknown SDK source hash, producer recipe, toolchain executable/driver/LLVM/std
  input, feature/configuration or target profile: no baseline substitution.
- Reuse the same raw hash under a different scope or SDK/app call site, change a
  registry/canonical-input payload after qualification, or use stale generated
  constants: publication must fail closed.
- Exercise a supported implementation-only delta with unchanged physical and
  owner contracts: old->new KEEP succeeds only with its exact qualified record.
  Remove that record and verify rejection. Unknown records must not fall through
  to an old runtime decoder or arbitrary saved-catalog allowlist.
- Check rejected upgrade and late-trap rollback preserve old executable, retained
  and stable bytes, ownership and fresh subsequent work. Old-code quiescence,
  physical callback and transient teardown barriers remain mandatory.

Compiler/std changes require their own reviewed class pair and target evidence;
matching currently measured sizes alone is insufficient. No bounded test suite
decides arbitrary Rust semantic equivalence. The declaration must state which
library interpretation contracts remain unchanged, and incompatible representation
or meaning still requires a new contract/explicit conversion rather than an
approval record.

In particular, this mechanism cannot qualify the earlier PhysicalDirectory
72->64 layout change or RSXBUF01->RSXBUF02 arena replacement by relabeling source
hashes. Their physical/persisted contracts changed. Later compatible cache or
implementation changes under the same frozen layout are the intended use case.
