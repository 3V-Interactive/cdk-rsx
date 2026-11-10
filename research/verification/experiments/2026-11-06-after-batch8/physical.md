# Physical providers after batch 8

Source audit on 6 November 2026 at factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This audit reads current implementation,
proofs, runners and authored qualification notes. It runs no compiler, prover,
test or target, installs nothing and changes no implementation. Batch-8 raw
outputs were deliberately removed after independent review; no historical
artifact is reconsumed or relabelled as a fresh result here.

The shortest useful next physical contract is **actual sparse byte-callback
ownership**. Query admission and the committed-claim chain are completed within
their stated scopes; neither supplies that payload handoff. Successful native
growth and production Wasm authority require separate work, rather than a wider
interpretation of the existing pinned borrowed-image contract.

## Status and exact boundaries

| Boundary | Established at its recorded source | Still missing |
| --- | --- | --- |
| Pool metadata | Full core at `af6f9673`: 197 reports/779 goals/3,168 leaves, with 18 exact controls. The `fb091872` owning caller separately closes 23 reports/144 goals/671 leaves and supports two actual committed Runtime claims and exact release. | These are conditional native64 little-endian metadata/resource contracts. The owning chain is quiescent and creates no application payload loan or runtime `PageSource` token. |
| Real native origin | The checked constructor starts with `Perm::from_mut` on one real byte image, separates root `[0,512)`, metadata `[512,65536)` and payload, and rejoins the original owner. | `BorrowedBacking` holds the whole payload mutable slice and cannot grow. It is not admission of the built-in growing Vec or a resource for arbitrary independently live application loans. |
| Sparse native query | Actual `VecBounds::contains`, concrete metadata-token binding and a constructed four-page saved authority are checked. The final query producer at `8f8924cb` closes 15 local reports/86 goals/437 leaves while mandatorily consuming the complete qualified af6/fb upstreams. | A Copy descriptor and a Boolean acceptance result do not grant a payload reference. The one raw `read_unaligned` bridge and the explicit `div_ceil` arithmetic law remain imports. |
| Byte callbacks | Both actual direct-byte callback bodies pass strict-erasure frontend translation. Corrected dense Kani clients separately cover arbitrary 32-byte contents, safe split loans, exact origin/frame checks and ordinary error results. | Direct-byte translation remains frontend feasibility, not a solved callback contract. Sparse `bounds`, `check_range`, closure effects and owner rejoin are not formally composed. The general region route still has the recorded `dyn RetainedBounds` frontend barrier. |
| Native growth | Actual `VecBacking::grow_to` has a strict-erasure proof for arbitrary existing Vec contents on overflow or already-satisfied requests, at `83754b54`. | Allocating success, reserve failure, the zero-filled new suffix, relocated pointer identity and subsequent resource reconstruction remain unproved. |
| Wasm observation/growth | Actual wrappers have bounded native-model histories over one changing scalar world, both profile contexts and interleaved unit receivers. Separate source/target configuration checks and a real PocketIC wasm32 header witness are recorded. | No byte authority, VM resource construction, full `ensure_pool`, payload pinning theorem or source-to-Wasm/IC refinement follows. The optional wasm64 const route was not executed by B8-1. |
| Stable memory | B8-7 checks actual lease clients under one supplied 16-byte native authority. Older stable-I/O bounds/effects retain their own scopes. | Stable-world acquisition, VM byte semantics and growth zeroing are distinct from the main-memory world and remain open. Hylix and Minima must share one stable authority rather than import two independent providers. |

The [final composition record](../../../../verification/docs/workstreams/composition-review-batch8.md)
is the current source of query reuse and approval requirements: consumer
`1b9d5607` matches all 73 captured query inputs, 233 raw theories and the complete
component stages/evidence, without claiming new SMT at that consumer. Its source
audit and tests do not broaden the table's physical scopes. Twenty original core
files/25 goals, plus the separate query Clone file/goal, remain unproved and
denied to checked clients.

Primary qualifications: [real resources](../../../../verification/docs/workstreams/resources.md),
[claim chain](../../../../verification/docs/workstreams/claim-chain-batch8.md),
[sparse query](../../../../verification/docs/workstreams/vec-bounds-batch8.md),
[dense callbacks](../../../../verification/docs/workstreams/native-callback-batch7.md),
[native growth](../../../../verification/docs/workstreams/native-providers-batch6.md),
[Wasm histories](../../../../verification/docs/workstreams/wasm-authority-batch6.md),
[target alignment](../../../../verification/docs/workstreams/runner-alignment-batch8.md) and
[stable lease](../../../../verification/docs/workstreams/stable-authority-batch8.md).

## 1. Actual sparse byte callbacks — ready first lane

Actual source in pinned SDK [memory.rs](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory.rs#L258)
has `bounds` at 258, `check_range` at 264, query acceptance at 346, and direct
read/mutable callbacks at 513/522. The existing
[frontend shadow](../../../../verification/proofs/provider/creusot/direct_bytes_frontend.rs)
already preserves both callback bodies. It currently calls uncontracted
`check_range` and requires the closure precondition for every slice; neither is
a qualified interface for a consumer requiring one specific admitted window.

First prove the actual `bounds` observation against the actual Vec owner: base
comes from that Vec's `as_ptr`, count from its initialized length, and sparse
mode implies the already-established saved-image/page invariants. Carry a real
read permission to that image's metadata into the existing query proof. A
numerically equal pointer and independently chosen metadata sequence are not
sufficient origin evidence. Obtain the sparse receiver through actual
initialization/reopen under their established contracts, or explicitly derive
its complete invariant from checked same-image initialization/mark/validation.
Neither a Copy descriptor nor setting the private mode flag establishes a valid
saved image. Then prove the complete unchanged `check_range`:

- `Ok(start..end)` gives the exact converted offset, checked `start + len`,
  `end <= bytes.len()` and, in sparse mode, the checked root-or-Store predicate.
- Failed conversion, overflow, extent or ownership checks preserve the image.
  Preserve actual empty-range behavior, including page-boundary versus
  inside-page empties; do not substitute `RetainedMemory`'s different empty rule.
- End the metadata query loan before creating the mutable payload slice. The
  complete adapter must justify this sequence on the same receiver, rather
  than retain an independent alias to provider controls across a broad reborrow.

The callback consumer then supplies only the precondition for its exact slice.
Prove exact origin and initial slice values, one invocation on acceptance, zero
invocations on rejection, exact result passthrough, unchanged length/allocation
identity, and the prefix/suffix frame after the callback. For mutable callbacks,
both `Ok` and ordinary `Err` retain the closure's byte writes. No local rollback
or IC trap theorem is involved. Rejoin current and ultimate owners before
checking final image bytes.

Use the existing Creusot pin and query upstream admission. Start from a real
four- or five-page owner with checked initialization/mark/validation, one Store
window and separate Runtime/free holes; private checked marking is a constructed
seed, not a public allocation-history theorem. The first same-image client
explicitly excludes growth, release and reentry for the entire callback loan.
Start with a concrete read
closure, then one concrete mutable closure that changes an arbitrary selected
byte and can return either result. Keep the existing native/compiler checks as
complements. Do not manufacture raw shared neighbors before a whole-Vec mutable
admission; derive any safe neighbor loans inside the admitted capability.

Construct reachable rejection cases for provider controls, Runtime/free holes,
straddling windows, checked-add overflow and out-of-image endpoints; each must
leave the image unchanged and never invoke its callback. Include accepted root
end, Store-page boundary and image-end empty windows, plus a rejected empty
window inside a Runtime page. An accepted empty callback receives an empty
slice and must never index or dereference it; its origin may be the valid
one-past endpoint. Keep nonempty mutation cases separate so a vacuous empty
slice cannot satisfy their byte-effect or frame controls.

Independent controls should falsely identify the slice origin, change an
excluded neighbor after full rejoin, claim no writes after ordinary `Err`, and
claim a rejected closure ran. Each keeps all true source facts and must fail
only at its designated assertion; a separate altered-body control must fail
strict erasure. If general closure transport is unsupported, qualify the named
concrete callback clients with their exact scope. If the `as_ptr`/permission
connection fails, record that precise frontier and stop before treating the
existing frontend or a trusted whole-callback spec as a theorem.

**Export:** normal-return sparse byte loans on a fixed native owned image. This
serves Store byte access and later region/container clients. Arbitrary region
traits, disjoint-pair callbacks, growth and Wasm authority remain later contracts.

## 2. Moving native growth — independent feasibility reserve

Actual [VecBacking](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory.rs#L289)
owns `&mut Vec<u8>` only for a short provider operation. Actual
[Backing](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs#L59)
explicitly permits relocation without outstanding payload loans and reacquires
the control pointer. In contrast, proof-side
[`grow_pages`](../../../../verification/proofs/page-pool/creusot/provider.rs) preserves the old
base, metadata pointer and ultimate control permission. Its pinned contract
cannot admit moving Vec growth merely because byte contents are preserved.

The first task is to establish whether the existing installed tools can check
the real allocating body under a useful finite native fixture and complete
ordinary safety checks. The existing
[nonallocating proof](../../../../verification/proofs/provider/creusot/native_provider_growth.rs)
deliberately makes `try_reserve_exact` and `resize` unreachable: their required
standard contracts are unavailable in that Creusot path. Repeating its proof or
adding a trusted successful-growth specification would not close this gap.

For a bounded Kani pilot, use actual whole-page geometry and arbitrary observed
old-prefix bytes, execute the complete original reserve/resize body, and check
exact new length, old-byte preservation and every queried new-suffix zero. A
concrete caller must release all pre-growth references/tokens and derive new
ones from the returned Vec; never require old pointer equality. Success/failure
availability and any allocation-failure model must be explicit. A host allocator
need not relocate on demand, so a non-moving execution alone is not relocation
qualification. Preserve the normal cap and unwinding checks; do not replace
64-KiB pages with miniature pages and call the actual algorithm proved.

Controls target an incorrect old-prefix value, falsely claim a selected newly
zero-filled byte is nonzero, and make a
stale-origin assumption after rebuilding authority, but the last is admissible
only if actual movement is reachable under the checked context. If allocation
or 64-KiB initialization is infeasible, retain an honest frontier with its exact
unsupported primitive or resource bound and keep this lane a reserve. A fresh
explicit moving resource contract would distinguish old and new permissions;
it must not weaken the established pinned producer for Wasm consumers.

**Export if qualified:** a quiescent, bounded allocating-growth checkpoint and
the exact permission-reconstruction interface needed by native initialization
and later public extent claims. This does not support growth with live native
payload pointers. It can run independently of lane 1, but callback consumers
must still use their fixed-image no-growth contract until the new bridge exists.

## 3. Wasm world and runtime-page ownership — design frontier

Actual [wasm.rs](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/wasm.rs#L34)
has a unit `WasmBacking`, a fresh `pool()` raw view at 56, `ensure_pool` at 103,
`memory_bytes`/`ensure_memory` at 389/392, and runtime-page allocation/release at
476. Two unit values observe one changing memory; a pure function of the
receiver value cannot supply that external state or its exclusive permissions.
The existing [scalar model](../../../../verification/proofs/platform/kani/wasm_authority_model.rs)
acknowledges this and has no bytes or ownership.

Before another large proof, specify one erased, nonduplicable world capability
whose origin is tied to the actual VM/System API boundary. It must carry current
page observations, live metadata and payload permissions, one permission for
each issued run, and disjointness from statics/bootstrap/other domains. Growth
preserves all old live byte/pointer facts and introduces a zero-filled suffix;
failure preserves the complete prior world. Every separately constructed raw
view borrows that same capability. A proof-only ghost argument can thread it
through source-erased wrappers without a production registry or extra field.
How the initial physical capability is obtained remains a stated VM primitive
assumption until actual target refinement is established; no trusted whole
provider constructor should conceal it.

Keep this capability separate from stable-memory authority: the main wrapper
uses Wasm memory-size/grow, while the stable adapter uses stable64 imports.
Neither authority can be minted from the other's count. Empty VM provisioning,
bootstrap initialization and KEEP recovery also have distinct premises.

The first consumer should bridge one actual `Pool::claim(Runtime, ..)` to
[`PageSource`](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/transient.rs#L38):
exact `CONTROL_BASE + run.address()`, absolute alignment, a unique pinned
payload loan and release consuming the same base/count token. The existing
committed claim exports metadata facts; it does not create that payload token.
Constructed duplicate/released-token controls must test real capability
linearity, not only equal numeric run tuples. Runtime/Store payload loans must
remain disjoint during a second claim or growth.

This is not yet a ready complete Wasm admission theorem under the installed
pins. A supplied native-world witness may qualify a conditional model interface,
but must retain that label. A real wasm64 header/growth execution is a useful
separate target witness, not a replacement for physical resource construction.
Do not repeat the large unqualified sparse-Kani histories or turn scalar world
observations into `Perm` authority.

**Export sought:** the physical run/token contract required by actual runtime
PageSource, then buddy/slab/Nyxus. Start design in parallel; make implementation
depend on explicit resource-origin and primitive decisions. No production
representation or hot-path change is justified by this source research.

## Integration guidance

Prioritize lane 1; use lane 2 as a tightly capped feasibility reserve and lane 3
as an explicit dependency/design task. Existing query/claim work should not be
assigned again as an open gap. Historical notes saying that VecBounds admission
is the next step describe their earlier checkpoint; B8 completed that step.
Historical 31-report query counts and old `all` commands likewise do not describe
the current mandatory 15-report-plus-upstream route.

Every new accepted consumer needs strict source erasure, complete freshly
inventoried main/imported obligations, reachable owning clients, exact independent
logical/body controls and unchanged source/tool/stage bindings. Reuse existing
qualified producers only through the explicit owner-approved source/theory/evidence
boundary. Do not sum overlapping counts or native witnesses into coverage.
Keep the raw/Perm/std, compiler, target and VM assumptions visible. All proposed
annotations/resources are erased proof machinery; no runtime scan, ownership
registry, journal or continuation migration is proposed. No new runtime finding
was identified by this audit; the confirmed runtime-fix counter remains **2**.
