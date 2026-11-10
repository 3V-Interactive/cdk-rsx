# Application integrity, protocols and workflow proof frontier after batch 8

6 November 2026. Source audit of factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
This note inspected authored proof scopes, runners, current implementation and
test source. No compiler, prover, test, VM or benchmark was run. Historical
qualifications retain their original identities; cleaned generated artifacts
were not reconsumed. No runtime defect was established; the confirmed counter
remains **2**.

## Current position

The upper layers need their own behavioral proofs. Lower allocation and Store
components do not establish exact indexes, trusted decoder behavior, durable
delivery, replay or workflow accounting. Compiler lifetimes, encapsulation,
native tests and actual-IC qualification remain different kinds of evidence.

| Area | What is established here | Missing formal connection |
| --- | --- | --- |
| Ashroot planner | [Actual `admit`/`charge` and owning caller](../../../../verification/docs/workstreams/planner-batch7.md): three reports/32 goals/32 leaves at `6b34b875`, conditional on explicit library/key laws; separate finite native full-planner tests at `eaed735d` | Root scan, real reverse-entry callback, sticky errors, closure/cursor invariant, nullable/deleted filtering and termination |
| Ashroot tables/indexes/FKs | Typed closed schema, private mutation gates, interpretation-policy capture and [tests](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/tests/relations.rs); author obligations in [convention](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/docs/convention.md) | Exact old/new index correspondence, uniqueness/batch swaps, complete reverse-edge enumeration, grouped SetNull preview/commit, same-snapshot primary/FK storage bridge |
| Ashroot migration | [Private target construction and final FK validation](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/migration.rs), migration/engine tests and historical IC fixtures | Exactly-once source consumption/retirement, exact target indexes, mapper purity/owner locality and publication only after complete validation |
| Wire | [SDK facade][wire] reexports the external `ic_wire::native` codec; bounded decode/schema/client tests exist | No local qualified theorem for the external parser, canonical encoding or complete Rust/TypeScript correspondence |
| Tripwire | [Window/source contracts][window], compiler-enforced source lifetimes, nested/list/partial-copy/origin tests | Actual checked offset arithmetic, byte/source origin, initialization/publication, UTF-8 and generated layout/list refinement |
| Fixed values / FixedVec | [Fixed codecs][fixed] and [indexed vector][fixedvec] have compile-time width checks and collection tests | Encoding round trip, exact nonstraddling address calculation, initialized occupancy and owner-scoped publication across growth/pop |
| Executor | [Generation-checked method registry][registry], task/callback/query/recovery lifecycle source and crate-local tests | Registry invariant, exact handle/task consumption, stale-wakeup behavior and destructor/reentrancy/cleanup refinement |
| Reactor | [Shared scheduler](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-reactor/src/scheduler.rs), delivery implementation and [native test source](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-reactor/src/tests.rs); separately recorded workload/IC qualification | Exact permit/debt accounting, admitted receive prefix, retained retry bytes, cursor monotonicity, fairness under explicit host progress assumptions |
| Rechain | [Reader](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-rechain/src/reader/mod.rs), archive/replay/certification implementations and tests | Validated original prefix before callbacks, exact acknowledged cursor/release, saved-request preservation, reducer/history atomicity and commitment/certification correspondence |
| Takt | [Engine](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-takt/src/engine.rs), typed generated definitions, durable state and tests | Same-execution logical/physical accounting, attempt fences, timeout uncertainty, exact retries, joins and admitted cold conversion |

The current `verification/proofs/` and ordinary verification-runner inventory
contains an Ashroot family, but no dedicated Wire, Tripwire, FixedVec, executor,
Reactor, Rechain or Takt proof family. This is a local inventory observation,
not an assertion about external work. Batch 8 adds actual Store/engine
components, recorded in the [foundation map](../../../../verification/docs/foundation.md); they
do not discharge the application contracts above. Its passing 664 tool tests
and six-role comparison concern their documented admission/composition scope.

## Five useful next contracts

These are candidates, not executed proofs. Prefer the existing qualified
Creusot path for conditional deductive composition and ordinary isolated Kani
for finite actual-source cases. Do not use Kani's still-unqualified modular
function-contract dispatch. Each lane first checks translation and source
correspondence at unchanged normal budgets, then proves the named scope with
complete report inventories, a constructed valid caller and exact controls.

### U1 — Exact single-row index delta: first upper-layer choice

Source: [`Change::changed`, `project`, `apply`](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/index.rs)
(100–104, 204–221) and the actual
[`OrderedStorage` contract](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/backend/mod.rs) (81–105).
The built-in single-row `commit` calls `apply`; batch removal/addition has
distinct bodies at index.rs 308–324.

**Export.** For an admitted set of `(projected key, primary id)` pairs, changed
projections remove exactly the old pair, add exactly the new pair and preserve
every other pair. Equal projections leave storage unchanged and call neither
maintenance method. A uniform final primary/index invariant additionally
requires coherent old entries; this operation is maintenance, not corruption
repair. Require pure lawful key Eq/Ord/deep-model identity, resource-free keys
and exact storage insert/remove laws. Those backend laws are explicit imports,
not proved B-tree implementations or generic custom-index correctness.

Use source-generated strict-erasure checked `changed`/`apply` shadows with a
ghost entry set. First caller uses a real concrete small row/id domain and
actual selected storage-method calls: insert, delete, old→new replacement,
sparse None and unchanged keys, with a neighboring row retained. A set-only
oracle cannot prove no maintenance: remove/reinsert preserves the same set.
Prove the checked equal-key branch excludes both maintenance calls, or retain
an erased call trace with no maintenance events. Exact source-body mutation
rejection independently binds the checked program; it does not by itself prove
that execution makes zero calls.
Independent false controls retain a stale pair and remove the neighbor; an
unchanged-key control must distinguish zero calls from an equivalent final set.

**Readiness.** Independent conditional leaf, before full backend ownership.
First feasibility gate is the generic storage/key contract translation; a
concrete `u64` source-bound specialization is a named fallback, not a theorem
for arbitrary Key implementations. Next consumers are built-in Unique preflight
and two-row batch swaps, then the two actual database paths
[`mutate_locked`](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/database.rs) (777–867). Preserve
`PREPARE_IN_WRITE`, the self-FK exception and the gate through commit. No overlay
or local rollback follows from the proof.

### U2 — Tripwire nested windows, then initialized publication

Source: [`SourceWindow::{new,slice,absolute}`][window] (27–67),
[`SliceSource`][source] (65–91) and [`Bytes::read_in`][view] (80–106).
The existing [window tests][windowtests] include virtual large source offsets;
[read-in tests][readtests] include partial failures and another returned slice.

**Export.** A valid window satisfies `start <= source_len` and
`length <= source_len - start`. Successful nested slicing and offset selection
stay within that same immutable source, without wrapping; rejected ranges make
no source copy. Start with strict checked arithmetic bodies, a constructed
nonzero-origin parent/child and actual SliceSource. Native-word arithmetic
qualification does not by itself prove Wasm ABI or `msg_arg_data_copy` effects.

The next publication caller must separately establish exact destination
pointer, length and complete initialization before the real `set_len`.
`Source` is a safe extension trait: its successful `copy_range_uninit` can
return another valid initialized slice. Bounds or returned length alone are
insufficient. The actual caller checks both pointer and length. Failure may
modify a prefix and must leave the allocated Vec unpublished with length zero.
General custom-source content stability and correct range bytes remain author
laws; constructor/ref-lifetime safety does not prove those behavioral laws.

**Readiness.** Scalar window leaf is ready independently of whole storage.
`dyn Source` and `MaybeUninit`/allocator support are separate translation gates;
if blocked, retain only the exact scalar body result and a finite native
publication witness, clearly distinguished from formal publication. Controls
should independently confuse child-relative and absolute offsets, omit an
overflow refusal, or publish the wrong-origin/failed-copy allocation. Include
zero-length end windows and `usize::MAX` arithmetic boundary cases.
Downstream consumers are generated Request/Nested/List bounds and receive
publication; proving a window does not prove external Wire parsing.

### U3 — Executor method-identity lifetime seed

Source: [`MethodRegistry::{insert,get,get_mut,remove}`][registry] (77–137).
`MethodId` is private slot/nonzero-generation data. An exhausted generation
retires a slot instead of wrapping. Crate-local tests at 148–204 already target
inline reuse, overflow reuse and exhaustion; those tests are not formal proofs.

**Export.** Starting from a valid registry, removing a live identity
returns that context once, decrements the live count once, preserves all other
contexts and makes its old id unresolvable. A reused slot receives a different
generation; exhaustion leaves it unusable. Invalid/stale removal leaves the
registry unchanged. State the free-chain/inline/frontier invariant explicitly;
arbitrary manufactured registries or forged public ids are not constructor
premises. Reach inline and an overflow slot, ordinary reuse, stale ids and
maximum-generation retirement independently. Ordinary small-history callers
start from the actual default constructor and execute insert/remove/reuse.
Exhaustion instead needs a separately admitted well-formed high-generation seed;
its conditional transition result does not prove constructor reachability after
billions of operations or an arbitrary-history generation invariant.

**Readiness.** A small ordinary-Kani actual-source bounded registry is an
independent first gate; bound live slots/history, retain generation width and
arbitrary generation values, and use real empty MethodContexts. Do not silently
replace MethodContext representation or Vec/free-list logic with a model. A
Creusot checked body can later generalize the invariant. Negative controls
return the removed context twice, preserve a stale identity or alias on wrap;
require exact source-bound assertions and reachable valid cases.

This exports a metadata identity theorem only. Future consumers must still
connect [`MethodHandle` drop and actual task cancellation][machinery]
(181–207, 294–354), retain callback handles, and drop futures outside RefCell
borrows. Arbitrary Future polling, panic cleanup, TLS and destructor reentrancy
are not established by the registry seed, nor is no-loan-across-await inferred
for arbitrary application code.

### U4 — One actual planner edge transition before full closure

Source: [`plan`](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/planner.rs) (88–172), especially the
actual `Graph::incoming` closure at 92–158. Consume the existing checked
`admit`/`charge` producer; do not treat native whole-planner tests as a formal
predecessor.

**Export.** One examined reverse entry increments edge work once, preserves the
rows/visited correspondence, obeys exact row/byte budgets, takes Restrict
immediately and retains the first callback refusal. Track
`affected = |visited union null_rows|`: a nullable row can subsequently join
visited, so intermediate disjointness is false. Prove nullable/deleted
disjointness only after the actual filter at 164–167. Logical byte charges
include edits subsequently filtered; they are not an allocator-memory cap.

**Readiness.** Feasibility-gated next step, behind U1/U2 for predictability.
The closure, mutable captures and complete Graph enumeration need an actual
source correspondence check before a deductive extracted-step proof is
admitted. A handwritten replacement edge algorithm is insufficient. Use a
constructed immutable edge slice with stable `exists` observations and complete
enumeration, then a null→cascade case, repeated edge, cycle and Restrict on an
already-visited row. Independent negatives lose a Cascade row, suppress
Restrict or overwrite the first refusal. If the frontend cannot check this
closure, preserve the blocker and use the named U1 reserve; do not rerun the
unchanged timed-out BTreeSet-heavy whole-planner Kani pilot or raise its budget.
The scanning/cursor/termination theorem and actual database Graph bridge are
later consumers. Same database gate and snapshot must cover planning and commit.

### U5 — Rechain validated acknowledgement before prefix release

Source: archive [`Coordinator::finish`](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-rechain/src/archive/coordinator/mod.rs)
(409–509), especially saved-request decoding/prefix costs, all acknowledgement
checks at 435–460 and the later release at 469. Existing archive test fixtures
exercise this path; no archive theorem is currently exported.

**Export.** Under a coherent pending request/destination/history premise, a
successful acknowledgement names the pending source/chain/start, accepts no
more than its count, computes the exact next index/record/byte totals and
matches the accepted prefix's last hash. Preserve the preparation producer's
request/count agreement and representable range/counter/sum bounds: the real
predicate uses ordinary additions after earlier short-circuit checks. A rejected or missing reply releases
no local prefix and preserves exact pending bytes. Only the accepted leading
prefix can reach actual release. Treat block hashing/decoding correctness,
physical Store access and the release primitive as explicit predecessors, not
theorems supplied by this scalar validation proof.

**Readiness.** Secondary bounded seed. First admit an actual source-bound guard
and prefix-cost loop against an immutable small pending request, with real
metadata and an exact release-call trace. Every selected body fragment needs
checked correspondence to the complete function; a copied pure predicate does
not qualify `finish`. Controls independently mismatch a range/hash, overstate
the accepted count, or release on invalid acknowledgement. Cover zero accepted
with `full`, partial acceptance and whole acceptance. If actual guard/closure
translation is blocked, retain the smaller explicitly conditional check and
native full-function complement; do not claim persistent release correctness.

The Reader is a separate next consumer:
[`View::apply`](https://github.com/Neutrinomic/cdk-rsx-harness/blob/287cd3a360a6cd4c4bacef11ee748651e940da8f/rrt/crates/cdk-rsx-rechain/src/reader/mod.rs)
(526–638) checks poll identity/generation and draining, validates and decodes the
whole contiguous original prefix before the application callback, then advances
exactly the acknowledged prefix/hash and consumes generation even on zero
acceptance. Archive acknowledgement does not establish these different rules,
reducer replay correctness or cryptographic/certification soundness.

## Other useful seeds and dependency order

- **Reactor permits:** actual `can_acquire`/`acquire` (scheduler.rs 621–646) and
  `Permit::release`/Drop (722–745) can establish reserved Control capacity and
  at-most-once weighted release under one real weak-owner/counter invariant.
  A callback-free acquire/release caller is the first bounded gate. Destruction
  must wake outside the RefCell borrow; weak-owner expiry and double release
  need separate covers. This is not scheduler fairness or complete physical
  debt. Later prove ticket generations/queue rotation and receive cursor/owed
  replies. Fairness requires explicit assumptions about driver/host progress.
- **Takt accounting:** real timeout `wake_node` (engine.rs 1789–1829) ends
  logical work while retaining physical identity; `exit_physical` (1848–1864)
  removes an identity once before decrementing its active counter. A later
  duplicate exit is a no-op. A bounded same-execution caller should start one
  attempt, timeout, receive a late/duplicate callback and release exactly once.
  Prove actual attempt/resolution fences in `apply_reply_to` (1934 onward)
  separately; a positive late response has different acceptance rules from a
  stale negative response. Pure callback bounds, row loans, Reactor permits and
  Runtime accounting must compose; timeout is not physical cancellation.
- **FixedVec/codec:** [actual `position`/`logical_at`][fixedvec] (395–404) is a
  small no-straddling address theorem under `0 < WIDTH <= NODE_BYTES`,
  `per_node = NODE_BYTES / WIDTH` and `stride = WIDTH`; concrete
  scalar codec round trips are another independent leaf. Full get/set/push
  depends on actual Collection owner validation, exact Storage I/O and
  initialized occupancy. Distinguish successful logical length publication from
  growth that may precede a later error. Share these proposals with the engine
  lane rather than duplicate a whole Minima ownership effort.
- **Migrations:** after exact index laws and owner/storage handoffs, prove one
  actual private target builder/`Sink::store` and target-validation publication
  ordering. Mappers remain owner-local and pure; resources retire exactly once.
  Keep one synchronous DTS upgrade with IC rollback. No continuation migration,
  global deny mode or undo journal is needed or proposed.

U1, U2 and U3 can proceed independently as narrowly scoped producers. U4
consumes the checked admission component and needs a callback feasibility gate.
U5 needs coherent pending metadata and source correspondence, with Store/codec
and hash contracts kept explicit. These leaves should feed actual application
callers next, rather than accumulating unrelated successful arithmetic models.
No production allocation, purity monitor, ownership registry or extra per-row
scan should be added merely to make a proof convenient.

[wire]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-wire/src/lib.rs#L8
[window]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-tripwire/src/window/mod.rs#L15
[source]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-tripwire/src/source/mod.rs#L4
[view]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-tripwire/src/view/mod.rs#L71
[windowtests]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-tripwire/tests/windows.rs
[readtests]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-tripwire/tests/read_in.rs
[fixed]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-minima/src/fixed.rs#L37
[fixedvec]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections-minima/src/indexed.rs#L53
[registry]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-executor/src/method_registry.rs#L60
[machinery]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-executor/src/machinery.rs#L170
