# IC safety review: persisted compatibility qualification

2026-10-28. Reviewer `/root/kernel_ic_review`. Read-only design/source research;
no implementation, Cargo/build, product tests, cache changes or server operations.
SDK inspected at clean `b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da`.
This is a proposed mechanism, not a qualification of any new compiler or pair.

## Recommendation

Proceed with a stable persisted compatibility contract and an external,
exact-artifact qualification/promotion gate. Keep the current allocation-free
runtime comparison and startup order. Do not replace the catalog with a
size/offset hash, a manually chosen global UUID, or a runtime list of accepted
old source digests. Source/compiler fingerprints move to reproducible provenance
and build-time authorization; persisted representation and meaning remain checked.

The smallest useful split is:

1. **Runtime contract.** Hash the actual target platform/bootstrap geometry,
   complete recursive physical graph, typed ownership/module edges and explicit
   persisted-meaning contracts. A qualified implementation fingerprint can map
   to the same stable meaning/class ID. New compiler/SDK code may keep that ID
   only after review establishes the same supported-state invariant and the exact
   target artifact is qualified. Physical inequality still rejects reuse of that
   contract. Unsupported representations and missing semantic proofs still fail.
2. **Exact implementation provenance.** Retain the current exact compiler,
   driver/LLVM, rust-src, flags/target/cfg/features, lock/dependency graph,
   production-source recipe hashes, macro/build-tool inputs, generated outputs,
   Wire and whole raw/prepared Wasm hashes. Export these separately from runtime
   identity. A compiler version range or matching rustc version string is not an
   authorization. Keep source recipes computing raw fingerprints even when their
   emitted admission contribution becomes a qualified meaning ID.
3. **External qualification and promotion.** An unqualified candidate is staged,
   never published as qualified. A small build-host tool validates old and new
   immutable bundles, compares actual-target contract reports, checks reviewed
   semantic obligations and verifies required actual old→new lifecycle receipts.
   It emits an immutable authorization keyed by exact old prepared Wasm hash,
   exact new prepared Wasm hash, old/new contract-report hashes and full provenance.
   The canonical builder's release/promotion path rehashes the exact staged bytes
   and refuses missing, failed, stale or mismatched authorization. Promote those
   tested bytes without recompiling or patching their contract afterward.

A checked-in build-only whitelist can index those approved records by exact
fingerprint/artifact pair and contract ID. It is an authorization database, not
runtime migration code or an alternate-digest list. Do not provide a release
`--ignore-qualification`/arbitrary-old-hash override. Qualification builds may
claim a prospective class in a clearly unqualified staging directory so the real
upgrade path can be exercised; the trusted publisher must still refuse them until
qualification passes. This distinction is necessary to avoid a circular build:
the final tested Wasm hash cannot be embedded into that same Wasm as its own
approval certificate. Store qualification receipts outside executable bytes.

The safety boundary includes the canonical promotion/release process. Runtime
contract equality cannot authenticate the claim that an author performed the
review/tests. A raw self-authored executable can lie about its contract, just as
it can bypass today's generated root; hashes are not a sandbox against its own
controller. No new cryptographic verifier is required in ordinary message paths.

## Current implementation: all affected identity paths

- `memory-abi/build.rs:51` fingerprints rustc, driver/LLVM, all selected std source,
  target/cfg/rustflags and selected ABI/platform source into
  `COMPILER_SOURCE_CLASS`. Both `catalog.rs:19` and `rooted.rs:99` hash that class.
  `store/src/catalog.rs:20` composes nested `catalog_digest` calls as well as the
  rooted digest. Replacing one top-level occurrence is insufficient.
- `Physical::digest` (`memory-abi/src/lib.rs:234`) includes actual sizes/alignment,
  structural roles/offsets/edges, arrays, supported enum tags/niches and recipe
  version. Reflection follows private standard-library fields, private typed
  allocation nodes and explicitly supplied arithmetic-only allocator roots.
  `interpretation_digest` at line204 separately collects Nyxus/Codec policies.
- Source contributions also arrive through `ALLOCATOR_POLICY`, `MODULE_POLICY`,
  `HYLIX_POLICY`, Minima/carrier policies, Codec policies, derived declaration
  policies and owner `include_str!`/dependencies. `source-policy/src/lib.rs:16`
  hashes its own recipe plus normalized production tokens; owner source captures
  are raw text. A compiler-class change alone cannot make source-compatible
  changes preserve admission. Change the interpretation producers coherently.
- `store-derive/src/lib.rs:194` constructs each owner's `M::CONTRACT`.
  `store/src/backend.rs:408` checks saved slot semantic and physical contracts
  again. Root equality must agree with these checks and encoded carrier contracts.
  Do not override only the root hash or relax slot equality to rescue a mismatch.
- `macros/src/root.rs:208` admits current/explicit typed application predecessor
  catalogs; line253 publishes the target only after successful root callback and
  app installation. Build qualification must not append arbitrary old SDK digests
  to that predecessor list or rewrite the saved digest before restoration.
- `build-app.py:319` already enforces locked/offline builds, target/profile,
  source-before/after, source archives, output hashes, staged publication and a
  completion marker written last. Extend this boundary rather than adding an
  independent deployable build route. Keep content freshness and check generated
  policy/class outputs against the exact declared inputs.

One missing facility matters: current `*.memory.json` records target geometry,
startup/admission order and lifecycle contract names, not the full actual root
physical/meaning graph. `Physical::visit` only exposes diagnostic names/size/align.
Qualification needs a deterministic, versioned actual-target report with complete
nodes/edges/tags/validity recipes, owning edges, interpretation IDs and root digest.
Emit or evaluate it from the exact prepared target artifact/fresh metadata, using
the existing Wasm tooling infrastructure. Do not substitute the native Wire
rlib's host layout for wasm64/wasm32. Native-target descriptor equality does not
qualify target retained pointers. Do not implement a second handwritten Wasm parser.

## What layout does not establish

Initialized-prefix and allocation-origin rules are semantic obligations, not facts
inferred from the shape of `MaybeUninit` arrays or a Vec header. The physical
walker handles accepted shapes and patterns, while implementation/source policies
currently protect the interpretation. For example, `TypeKind::Int` becomes kind8
with size/alignment: same-width signed and unsigned integers do not receive a
separate signedness fact there. Their meaning is protected by declarations/codecs.
Preserve explicit scalar meaning and encoding rather than assuming the existing
layout digest alone differentiates every logical change. Keep the initialized
prefix, array count source, sentinel values, validity ranges, ownership domain and
Drop obligations in reviewed format/meaning recipes.

Current NyxusData excludes retained callbacks, vtables, static references,
transient pointers, futures and loans (`engine-nyxus/src/data.rs:4`). Physical
reflection rejects references, code, unsupported enums and wide pointers; it uses
fresh compiler metadata/vtables only for admission. Preserve those exclusions.
Qualifying a new compiler does not authorize retaining code addresses or replaying
old vtables, and no new relocation mechanism is needed for this proposal.

A new compiler/std build requires review of standard container validity,
initialization, node traversal, allocation/deallocation and Drop behavior as well
as equal graphs. Compiler class compatibility is a reviewed release fact; tests
cannot prove compiler correctness or automatic semantic equivalence.

## Whitelist scope and exact old/new binding

An authorization should contain at least:

- format/version and target/bootstrap profile;
- old/new complete prepared Wasm and Wire/runtime hashes;
- old/new actual-target contract reports and exact root contract digests;
- exact compiler/std/backend, flags, dependency/source/generated/tool receipts;
- applicable runtime meaning IDs and reviewed invariant/compatibility scope;
- test runner/fixtures/oracle/input receipts, frozen server identity, all required
  successful/negative results and review decision;
- supported direction, old writer/class coverage and any required drain policy.

Rehash these when promoting and compare them with the deployable manifest.
A source commit, branch, filename or partial Wasm/code-section hash is not enough.
A negative result, unavailable evidence or interrupted run remains **unqualified**.
The tool must not infer a converter, rewrite state or automatically bless a new
contract. Equality does not justify weakening owner, generation or live-state
validation. Classification of layout/meaning changes can guide a reviewer; it is
not proof of their compatibility.

There is a fundamental scope constraint: all executables sharing one runtime
contract are indistinguishable to that runtime check. Passing B→C does not prove
C can consume state originally produced by A; A→B plus B→C tests do not prove
transitivity. A stable class must represent one common supported-state invariant
for every admitted writer. Review that invariant and exercise supported writer
baselines. If release policy supports only exact pairs, external deployment
verification must also match the currently installed module hash to the approved
old hash; a build-only certificate cannot enforce that on-chain. Never describe a
pair whitelist as a runtime restriction when the runtime only sees their class.

For first adoption, deliberately choose a prototype reset or seed stable class
values to preserve one exactly qualified baseline catalog. In the latter case
actual old→new tests must prove the catalog and per-slot contracts stay equal.
Do not add a legacy reader, old-digest fallback or anchor rewrite to make the
bootstrap pass. Owner-local application schema conversion remains its existing
explicit typed process, separate from kernel/compiler qualification.

## Required positive and negative qualification

Use actual old and new final target artifacts. Install the old artifact, populate
state in earlier committed calls, then KEEP-upgrade to the exact candidate.
Verify live values and ownership, holes/free lists, stale handles/generations,
shared counts, nontrivial native tree/queue nodes, encoded stable payloads and
composed Minima/Hylix authority. After upgrade exercise reads, writes, append,
resize, deallocation, reuse, second populated KEEP, and queries that preserve all
committed bytes. Check independent logical oracles, not just that no trap occurs.

Retain actual rejection-before-pointer-access and late-restoration-trap rollback
cases. Check that old executable and both native/stable state remain usable after
failure. Preserve domain/transport drain rejection and continuation semantics.
A change in compiler/std or persisted machinery needs this actual target path;
native layout tests and same-artifact reinstall are insufficient.

Same-layout adversarial cases must fail qualification or contract matching:

| Mutation | Why same sizes do not help |
| --- | --- |
| Free-list link encoding, allocation class/rounding, header offset, pool ownership or free/realloc origin changes | New free/resize can address another allocation or allocator domain |
| Generation counter reset, namespace reinterpretation, epoch/sentinel changes, exhausted descriptor reuse | Stale identities can alias live state |
| Vec/queue/tree initialized-prefix, capacity/length or discriminator meaning changes | New traversal/Drop can read or destroy uninitialized storage |
| Key Ord/Eq/Hash/hash-seed change, positional codec endianness/tag/field-order or saved Wire interpretation changes | Existing search structure/encoded bytes have a different meaning |
| i64→u64 or validity-range reinterpretation hidden behind an opaque recipe | Equal bytes/offsets do not preserve values or validity obligations |
| Rc/shared ownership count, child attachment or Drop contract changes | New retirement may leak, double-free or destroy another owner's state |
| Retained-to-Runtime pointer escape or new callback/vtable/static reference | Startup reclaim/replay invalidates the pointed-to state |
| Dirty cache publication, query-discard, frame-finish trap or teardown-barrier changes | Bytes/anchors can disagree despite equal descriptor layout |
| Target/page/claim geometry, bootstrap offsets or static replay changes | Admission may inspect/clear the wrong image before typed checks |
| Missing source helper/config/feature inputs, stale generated class/policy or a modified artifact after testing | Qualification is bound to different code than the deployed executable |

These are negative fixtures for the qualification gate, not proposed runtime
scanners. Keep changing-input generation/ownership/bounds checks at runtime;
move only source-known release qualification out of admission identity.

## IC KEEP/admission ordering to preserve

The canonical wrapper (`cdk-rsx-wasm/src/lib.rs:530`) checks the fixed bootstrap
and old clean marker, resets/replays new statics, invokes compiled catalog
admission, and only then invokes the original init/post_upgrade lifecycle.
The catalog reads fresh metadata and the fixed saved anchor, not retained object
pointers. Provider recovery may reclaim only old Runtime runs; it must not do so
before this contract boundary. Old-code teardown still runs before KEEP and must
publish a clean image; skip_pre_upgrade must not evade that marker.

Local IC source confirms KEEP substitutes old memories after old pre_upgrade into
a fresh executable: `rs/execution_environment/src/execution/upgrade.rs:294` and
`:956`, and `hypervisor.rs:469`. A failed upgrade returns the clean old canister
in `execution/install_code.rs:1067`, while logs/accounting can remain. Therefore a
new post-upgrade admission or restore trap rolls back provisional Wasm/native and
stable changes and retains the old executable; it does not justify returning a
recoverable error after partial persistent mutation. Publish the target catalog
only after successful restoration/binding. Add no local rollback journal.

Source research is from dirty local IC HEAD
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`; it is distinct from the previously
measured frozen PocketIC binary SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
No new runtime behavior or performance is measured by this design review.

## Inspected source receipt

| SDK path | SHA256 |
| --- | --- |
| `ver1/crates/cdk-rsx-memory-abi/build.rs` | `5833b5edef5437fa3b8c57b5ae80bd7fcf48c6265edb72a207aefef58b293436` |
| `ver1/crates/cdk-rsx-memory-abi/src/catalog.rs` | `0cf2aff57b1d685e5ccc6237f7a85e59231be920e3ee2f664da436c247cb52eb` |
| `ver1/crates/cdk-rsx-memory-abi/src/rooted.rs` | `911404bde23beeaa59e78aac691d0ce576eaa9738e95ea5c0d897bc6e56f34e0` |
| `ver1/crates/cdk-rsx-memory-abi/src/lib.rs` | `e657dbe1d11d89f3d2e7dddfb4b7ce2b32768d511744d68ce7f4ffc4163d1c91` |
| `ver1/crates/cdk-rsx-store/src/catalog.rs` | `61f5ec2d3640b3a80e4df6c44f65b4ecb9bd12573659cc87bec7d6ace7affb76` |
| `ver1/crates/cdk-rsx-store-derive/src/lib.rs` | `3f774d7742a2b76781d64487f65948e5be42043f2ea2db97a496f12c6f8d23a0` |
| `ver1/crates/cdk-rsx-source-policy/src/lib.rs` | `ab13bd93d0eec91e210cb5b61e877c62ef26c43dc6f791b5c9a33581294fbc53` |
| `ver1/crates/cdk-rsx-macros/src/root.rs` | `794a1c2251fb8205cf0af04dd91e7621faf029dc2175d584cac2be4084d65f8b` |
| `ver1/crates/cdk-rsx-wasm/src/lib.rs` | `589c5ef3a040ef30cb103f2e60fa9ef9b615517e9941b7e64e5e6153b57ad388` |
| `ver1/tools/build-app.py` | `7ead948072e962e5fd509af0c12cc64a8c003b609fe0a3766b1085c4e592810c` |
