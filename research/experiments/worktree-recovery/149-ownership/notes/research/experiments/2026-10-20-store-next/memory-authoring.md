# Memory authoring and rooted catalogs

Base: `6a19090e`; lane: `store-round2/memory`.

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
The actual-Wasm lifecycle gate is the next qualification step; native results
alone do not qualify retained KEEP or conversion rollback.
