**Authoring and large-body investigation — 2026-10-17**

The five apps establish supported capabilities, with moderate authoring friction and no established persistence correctness defect in this lane. The smallest useful SDK change is to enable Store's existing `principal` feature from the canister SDK's dependency. The remaining repeated difficulties call for one concise, compiled recipe and more visible limits, rather than new service, directory, upload or lifecycle wrappers.

SDK baseline: `976a31e317b35953af70900d293b7ef6d938d47f`. Reviewed all five app notes, aggregate notes/results/capacity report, current public APIs and existing examples. SDK source, manifests, canonical docs and playground evidence were read-only in this lane. All authored files are under this directory. The accepted Candid optimizations were not audited, benchmarked or reimplemented; payload work inspected declared limits, endpoint options and upload APIs only.

**Classification and priority**

| Priority | Finding | Actual cause and classification | Smallest useful improvement |
| --- | --- | --- | --- |
| 1 | Principal persistence produces many errors | Missing optional Store feature; correct trait rejection with poor remediation and an avoidable canister-package default | Enable `principal` on `cdk-rsx`'s existing Store dependency; retain the standalone Store feature; show an authenticated manifest |
| 1 | Dynamic children with injected dependencies require discovery | Working APIs and correct Rust borrowing; examples describe pieces separately | One compiled recipe showing accessor kinds, generated constructor argument order and a named dynamic service |
| 1 | Composed exact-version child conversions require discovery | Required ownership boundary, already implemented and demonstrated | Extend the same recipe with owner-local conversions and exact frozen imports; no universal converter |
| 1 | 256 KiB bodies cannot use one ordinary endpoint argument | Fixed 128 KiB SDK encoded-envelope policy, distinct from IC platform limits | Connect public limits to a complete durable BlobBuilder example; use existing chunk-size constant |
| 2 | Native lifecycle call from sibling tests fails | Generated implementation module is private; current example places composition tests under root | Document placement next to `root::create/open`, without publishing the hidden module |
| 2 | Domain results and inherited placement need a short example | Existing behavior; missing compact application presentation | Add a nested domain-result example and one placement sentence to the recipe |

These priorities rank authoring usefulness, not security or data-loss severity. Cargo output races, reclamation semantics and conversion capacity are separate investigation lanes. DAO snapshot algorithms and ordinary Rust/runner mistakes are not SDK optimization findings.

**1. Principal: a concrete default can remove real boilerplate.**

[Store's manifest](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/Cargo.toml:8) makes `ic_principal` optional, enables only `derive` by default and exposes `principal` separately. [The schema guide](/srv/shared/code/icrustmem/ver1/docs/schema.md:249) already explains that feature and its use of the ecosystem's real Principal type. This is existing documentation that the app authors overlooked, rather than an absent codec.

The raw [tracker compile log](/srv/shared/code/icrustmem/playground/issue_tracker/artifacts-check.log:21) starts with missing `candid::Principal: Codec` and ends with **71 errors**, including downstream generated-view errors. It even suggests nightly `trivial_bounds`, which does not supply the missing codec. [Forum's notes](/srv/shared/code/icrustmem/playground/forum/notes.md:49) independently report feature-related cascading errors. The tracker raw log establishes E0277/E0599; Forum's E0432/E0080 description is reported evidence, not independently reproduced here.

The local minimal [Account reproduction](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/probe/src/lib.rs:15) produces three E0277 errors without the feature and compiles with it. This proves the cause without repeating the app's 71-error graph.

Recommended future implementation is one dependency setting in [cdk-rsx/Cargo.toml](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx/Cargo.toml:36): `features = ["principal"]` on its existing Store dependency. `cdk-rsx` already unconditionally depends on Candid, which already brings `ic_principal` ([probe lockfile](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/probe/Cargo.lock:83)). Cargo feature unification then supports ordinary direct Store imports without every canister author remembering another feature. Standalone Store users keep their lean optional dependency. No wrapper type, runtime dispatch, registration or validation is needed. This enables an existing implementation; it adds no stored fields or schema conversion. Unused-implementation artifact size has not been measured, so no exact size claim is made.

A generic `Codec` diagnostic hint could be a later polish for standalone Store users, but it should not replace this default or guess resolved types from token spelling in `Persistent`. Do not add an empty fallback implementation, suppress errors or follow the compiler's `trivial_bounds` suggestion. The compiler's rejection is correct; the product defect is discoverability/remediation and the repeated canister configuration burden.

**2. Binding accessors and lifetimes: concentrate the existing model.**

[The convention](/srv/shared/code/icrustmem/convention.md:195) already documents constructor field order and borrowed dependency views. [The binding module docs](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/binding.rs:3) distinguish ordinary dependency views from `#[binding(value)]` borrowed values. [Generated accessors](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store-derive/src/bindings.rs:83) implement precisely that distinction:

- `dependency: Rc<Service>` yields `self.dependency()`, a scoped service view.
- `#[binding(value)] auth: Rc<Authorization>` yields `self.auth()`, an `&Rc<Authorization>`; it is not a generated view field. Use it directly for plain stateless/configuration values, clone it for injection, or explicitly scope a service using `memory.service(value.as_ref())` when appropriate.
- One private `memory: Memory<Mem::State>` field generates `Service::bind(Mem::MemoryHandle, dependencies...)` in declaration order.

KB's original [compiler log](/srv/shared/code/icrustmem/playground/knowledge_base/logs/check-v1.log:14) correctly supplies parentheses for E0615 and a named binding for E0716. The generated service view explicitly borrows its service ([derive source](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store-derive/src/bindings.rs:103)); [Bound::service](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/binding.rs:312) preserves that lifetime. This is ordinary Rust lifetime behavior, not a missing dynamic-child capability or a misleading diagnostic.

Proposed author-facing example, compiled in [Directory](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/probe/src/directory/mod.rs:16):

```rust
let handle = self.memory.children()?.get(&id)?.ok_or(Error::NotFound)?;
let child = Child::bind(handle, self.auth().clone());
let view = self.memory.service(&child);
view.count()
```

Keep the named service when its view is used across statements. An immediate method call can use a temporary within that expression. Naming the service does not read storage, create a persistent child or pin its memory. Existing scoped access already does the necessary work. An owning view/helper would introduce ownership and cloning decisions merely to remove one local; a closure wrapper would obscure ordinary Rust borrowing. Neither is justified by this evidence. Generated view/accessor rustdoc could include a short description of its return kind and borrowed lifetime, with no runtime cost.

**3. Child directories: preserve explicit, local conversion composition.**

This capability is already demonstrated in canonical sources. [Shop Branches](/srv/shared/code/icrustmem/ver1/canisters/shop/src/branches/mod.rs:15) retrieves an opaque handle, names a dynamic service and scopes it. [Branches V2](/srv/shared/code/icrustmem/ver1/canisters/shop/src/branches/memory/v2.rs:27) converts its own directory using `cx.rebuild_map_with(previous.inventories, inventory::upgrade)`. [The example guide](/srv/shared/code/icrustmem/ver1/docs/examples.md:100) explains that root composes owners and never traverses Branches' map. What is missing is a short contiguous recipe combining this with shared injected services. Reservations' [nested location/resource conversion](/srv/shared/code/icrustmem/playground/reservations/src/locations/memory/v2.rs:35) provides a successful deeper case.

The recipe must apply the user's local-upgrade rule to **every nested module**: its converter reads only its own frozen source record, values and collections. It does not query parent, sibling or unrelated memory/services. A parent converts its own directory and delegates each opaque handle to the child's public converter. Runtime dependency injection is separate startup composition, rebuilt after conversion. The updated [convention](/srv/shared/code/icrustmem/convention.md:390) makes this explicit.

In the probe, Directory V1 pins `child::memory::v1`, Directory V2 pins `v2`, and ordinary services select `current`. The complete [Directory converter](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/probe/src/directory/memory/v2.rs:24) delegates to [Child's converter](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/probe/src/child/memory/v2.rs:25). Positive compilation succeeds. Assigning the V1 map unchanged to the V2 field fails E0308; parent access to the child's `inner` fails E0616. These are useful existing type/privacy boundaries, not errors to hide. They do not prove arbitrary trusted converter code cannot call an unrelated public API; the locality rule still governs application code review.

There is no evidence for a new directory abstraction, whole-graph conversion derive or public handle-unwrapping helper. The necessary composition is already a single collection-helper call per changed field. Such automation must not import changing `current` aliases into frozen contracts, infer conversions from runtime services or read another owner's state. The two probe child versions intentionally demonstrate a current explicit conversion; no historical compatibility path or startup migration chain was added.

**4. Lifecycle tests: name the supported placement.**

The tracker [E0603 log](/srv/shared/code/icrustmem/playground/issue_tracker/native-v2.log:3) comes from a sibling test calling `root::__cdk_rsx_actor::upgrade`. [The macro](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-macros/src/root.rs:134) deliberately generates a private module with `pub(super)` functions. Public native `root::create/open` are generated separately. [Shop root/tests.rs](/srv/shared/code/icrustmem/ver1/canisters/shop/src/root/tests.rs:1) already puts composition/lifecycle coverage under root, while business and ownership probes stay in their owning modules.

Add those two placement sentences and a link beside native testing instructions. The probe compiles a root-child test module using the generated helper and rejects the sibling access. Do not publish the implementation module or add a new lifecycle wrapper solely to make the wrong test location compile. The probe checks placement only; no lifecycle behavior or actual upgrade was executed in this lane.

**5. Large bodies: distinguish three limits and show durable construction.**

[Public SDK constants](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx/src/memory.rs:14) set **131,072 bytes** for the encoded argument envelope, including Candid framing/type table, and the same limit for encoded replies. These are fixed SDK policy constants, not a configurable application default. [Endpoint options](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-macros/src/export.rs:7) declare no size override; even `decode_with` receives bytes through the same bounded argument reader. A 128 KiB raw body therefore also needs framing headroom; a 256 KiB raw body exceeds the policy.

That policy is distinct from the IC's ordinary **2 MiB ingress payload** ceiling. A 256 KiB body with small arguments fits below the platform ceiling while exceeding this SDK envelope. Current [official message limits](https://docs.internetcomputer.org/references/resource-limits/#message-limits) and the IC-runtime peer's [pinned replica limit source](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/limits/src/lib.rs#L81-L86) confirm the distinction. The peer also verified that KB uses an application subnet, without PocketIC Benchmarking instruction configuration. This is not evidence of a platform rejection or a codec defect. The SDK's wasm64-only target is a project contract; the IC supports both wasm32 and wasm64.

Separately, the public BlobBuilder [maximum chunk constant](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-collections/src/blob.rs:18) is **65,536 bytes**, independent of allocator page size. A builder's configured chunk size must be within 1..=65,536; append accepts at most that configured amount. [The Blob guide](/srv/shared/code/icrustmem/ver1/docs/blobs.md:25) already explains saving a durable builder, appending across calls and sealing without payload copying. Its current gap is an endpoint-level example and a visible connection to SDK envelope limits.

The existing [KB upload methods](/srv/shared/code/icrustmem/playground/knowledge_base/src/document/mod.rs:136) provide the needed recipe. Proposed app author UX is `begin(expected = 262144)`, four `append` calls of 65,536 bytes, then `finish`, with `cancel` for interrupted construction. Save the builder and expected length in the document owner's memory. Keep the current immutable Blob readable until completion; use builder statistics for received bytes rather than persisting a duplicate progress counter. Validate authorization, total length, pending-upload policy and version capacity before mutation. Finish, publication and removal of the temporary attachment occur in one root scope. Cancellation detaches the builder and ordinary bounded reclamation frees it.

Use the existing `MAX_CHUNK_SIZE` constant in the example rather than repeating `65536` or adding a new convenience constructor. Handle application upload identity/retry policy explicitly if an example claims retry safety; `BlobBuilder::append` is an append primitive, not a network idempotency protocol. No generic upload-service wrapper is justified: authorization, publication, admission and retry semantics belong to the app. This recipe must not imply that four calls are atomic together or that a plain Rust handle persists across calls.

KB's existing native [upload test](/srv/shared/code/icrustmem/playground/knowledge_base/src/tests.rs:211) covers authorization, chunk bounds, incomplete finish, old-content visibility, cancellation and return to baseline resources. Its [PocketIC runner](/srv/shared/code/icrustmem/playground/knowledge_base/runner/src/main.rs:96) performs the four real chunk updates, and its [receipt](/srv/shared/code/icrustmem/playground/knowledge_base/artifacts/pocketic-results.json:1) records success. These were inspected, not rerun. The existing V2 converter adopts `pending`, expected length and current Blob; a conversion test during an unfinished upload would be an additional useful qualification, not a currently observed defect.

The added calls and simultaneous old/new content are the cost of this chosen durable publication protocol. No isolated instruction or memory cost is inferred here. This trial does not establish that the SDK envelope should be raised, that a new per-app limits mechanism is necessary, or that accepted Candid internals need changes.

**Other concise additions justified by all five notes.**

Forum's inherited placement question is already answered by [the convention](/srv/shared/code/icrustmem/convention.md:135): construction through stable child memory inherits that child's placement. Put one sentence next to the Blob constructor example; a new Blob placement wrapper is unnecessary. DAO's [domain outcome pattern](/srv/shared/code/icrustmem/playground/dao/src/api.rs:19) warrants a short example of `StoreResult<Result<T, DomainError>>`: return `Ok(Err(domain))` before mutation for a normal business rejection; propagate Store failures as the outer error. Its [typed endpoint](/srv/shared/code/icrustmem/playground/dao/src/lib.rs:35) already returns the inner result through `root::with`. No new result framework or local rollback mechanism is needed. Tracker's useful 4,096-byte Map-value diagnostic correctly guided use of Cell/Blob handles; do not relax that static bound to conceal an application layout choice.

**New validation completed and acceptance checks.**

Run `bash research/experiments/2026-10-17-trial-investigation/authoring/check.sh` from the repository. It uses the pinned `nightly-2026-10-15` compiler, explicit native `x86_64-unknown-linux-gnu`, shared existing cache/target, offline locked dependencies, at most three jobs, no incremental compilation and dev/test debug=0. No Wasm, PocketIC, full app suite or runtime test was run. The reproducible [compile-results.json](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-investigation/authoring/compile-results.json) records **8/8 expected outcomes**:

| Case | Observed |
| --- | --- |
| Generated bindings, named child service, local child conversions, root-local lifecycle test module | Compiles |
| Principal field without Store feature | E0277 |
| Same Principal field with feature | Compiles |
| Injected value used as a view field | E0615 |
| Temporary child service retained across statements | E0716 |
| V1 child map assigned as V2 without conversion | E0308 |
| Parent unwraps child's opaque handle | E0616 |
| Sibling module calls root-private lifecycle helper | E0603 |

Before accepting the Principal default, change the canister fixture's Principal case to require successful compilation without an explicit Store feature; separately check a standalone Store-only fixture with and without its opt-in. Verify the dependency tree has the existing Principal crate, and run the existing focused Principal codec qualification with that feature. A tiny ordinary wasm64 canister build should confirm the default package path; no new runtime checks or schema migration are warranted.

For recipe/doc promotion, compile the actual snippets and keep the negative lifetime/privacy/version cases. Existing unchanged runtime qualification need not be rerun solely for prose changes. If changing the example's behavior, use a small native fixture to check same-scope attachment and aliases, then its prepared wasm64/PocketIC install and populated KEEP; each converter must inspect only its own source. Keep complete revision build pipelines sequential when they share the final Cargo output.

For a new canonical upload example, validate its actual encoded endpoint requests stay below `MAX_ARGUMENT_BYTES`, independently of Blob's chunk bound. Run a small public-endpoint sequence covering completed 256 KiB construction, rejection/cancellation and reopen or KEEP with a partially uploaded builder; after finish assert exact bytes and identity adoption, and after cancellation inspect committed retirement completion. Existing KB evidence already covers most of this; the unfinished-upload upgrade case is the explicit additional check. Claims about network retries need their own application-level tests. No Candid-internals audit, large population rerun or performance benchmark is required for these authoring improvements.

No SDK fix, canonical documentation edit, manifest/lockfile change outside this lane, commit, server or external deployment was performed.
