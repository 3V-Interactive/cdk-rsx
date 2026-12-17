# From Rust memory to business invariants in RSX, 17 December 2026

**The first claim worth composing is that an approved transfer changes exactly
the two intended balances and a fresh Store scope sees the result.** RSX
checks the decision, the typed memory guards and parts of persistence
separately. The current proofs stop at different representations of the
same state. Five source reviews and targeted reruns found no end-to-end
proof of that claim and established no runtime defect.

Reviewed repository `995e9817a32a4d600ad4ad9d6ca7302335df6471`,
SDK tree `8ef4236b5cef6bac8ec5ead93aea2e964b3f5784`, verification tree
`88a28161c063de6ead0c70efa80b7f0113195a12`. The
[SDK scenario inventory](../../../verification/contracts/sdk.json) reported
source SHA-256 `ca7f36dfb09cee3c6fd7ccb5c3e354ce838badd056d4bdc3b0e076a5672d9b67`
on `x86_64-unknown-linux-gnu`, product nightly `2026-10-15`. Kani used its
own runner toolchain. This review covers the SDK and its maintained proof
fixtures. It excludes playground applications, installed Wasm and performance
measurements.

## What a caller can rely on today

| Layer | Evidence in the checkout | What the next layer still needs |
| --- | --- | --- |
| Allocation and binding | Nyxus [checks the retained page domain](../../../cdk-rsx/crates/cdk-rsx-engine-nyxus/src/allocator.rs). Store [checks namespace, generation, slot state, pointer and binding epoch](../../../cdk-rsx/crates/cdk-rsx-store/src/backend.rs). | A live, initialized allocation of the right type, exclusive ownership, and a route to the intended child. A page range alone cannot establish those facts. The [nonzero allocation experiment](../../../verification/tools/nyxus_allocator_entry.py) labels its same-run case unqualified. |
| Typed access | [Kani exercises actual Store guards](../../../verification/proofs/store-loans/kani/guards.rs), including conflicting borrows, a live neighbor and loan counts. | [The fixture](../../../verification/proofs/store-loans/kani/support.rs) supplies initialized Global allocations. The caller must connect each loan to the same physical owner throughout a dispatch. |
| Decision and apply | [Kani runs the Store tuple and Rechain adapter](../../../verification/tools/rechain_pure.py). The [fixture](../../../verification/proofs/rechain-pure/fixture.rs) supplies independent `RefCell` views. | The selected code omits Hylix. The [harness](../../../verification/proofs/rechain-pure/harnesses.rs) constructs a commit token directly. Production memory resolution and actual history admission remain separate. |
| Publication | [Store dirty](../../../verification/tools/store_dirty.py) selects whole-record write and flush. [Mixed finalization](../../../verification/proofs/store-finalization/kani/mixed.rs) checks two records, cleanup and an exterior slot. | Mixed finalization sets both dirty flags itself. Its [runner](../../../verification/tools/store_finalization.py) supplies storage and a closed set of record types. A real nested edit must reach the right bytes and survive a new frame. |
| Collections and indexes | [Owner collections](../../../verification/tools/owner_collections.py) checks symbolic laws and finite native examples. [Ashroot scalar checks](../../../verification/proofs/ashroot-integrity/scalar.rs) require exact installation on success and unchanged state on refusal. | The collection observations cover finite keys. Ashroot uses [array-backed contracts](../../../verification/proofs/ashroot-integrity/contracts.rs). The proofs still need to connect search, mutation, indexes and readback to the mathematical state and rule out rejecting legal operations. |

The [SDK checks](../../../verification/tools/sdk_contracts.py) exercised nine
families with 34 named native scenarios and separate consumers for paused
calls and collections. The [CLI](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove.rs)
leaves all nine implementation obligations unresolved. It can separately
import the bounded native Takt manual-admission result with
`appliedToImplementation=false`. A successful source match establishes which
inputs ran. It does not establish that the harness exercised a particular
branch or that the installed program implements its specification.

## Two experiments that distinguish the gaps

### A nested edit can be visible to the caller before it is durable

In a disposable archive of the reviewed SDK, the
[field guard regression](../../../cdk-rsx/crates/cdk-rsx-store/tests/hylix.rs)
passed with the pinned product compiler. Changing only
`entry.dirty.set(true)` to `false` in
[`write_field`](../../../cdk-rsx/crates/cdk-rsx-store/src/hylix.rs) left
all 1,000 in-frame edits and borrow checks successful. After frame completion
the first failed assertion was `UNRELATED_ENCODES` at line 724, zero instead
of one. The test stopped before its fresh-frame readback.

Separately, comparing staged Rust with and without that same change in
memory yielded byte-identical programs for `store_dirty.context`,
`store_finalization.context("mixed")`, `store_loans.staged("guards")` and
`rechain_pure.staged_sources("proof")`. None selected `write_field`.
The dirty and finalization runners inventory the changed file, so an old
receipt would be invalidated. This was a comparison of the selected programs.
No solver result on the modified tree is claimed.

### The existing point suite misses direct edits of internal keys

The [native fixture](../../../verification/proofs/owner-collections/native.rs)
targets positions 0, 21 and 42, then checks the entire 43-key population
and iteration. The solver comparison observes the touched key. I applied
the existing `overwrite-neighbor` mutation to the model in the generated
point queries for both engines. Deleting `k + 1` as well as `k` still
matched all 432 point projections per engine. The independent mathematical
`Frame` check found the counterexample. The native observer also checks
other keys within its finite population. The missing step is a proof
that the Rust update preserves an arbitrary unrelated key.

An independent temporary Rust test reused the exact dense seeding loop in
the [Hylix map module](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map.rs)
with a fresh `Arena<VecMemory>` per seed. Reading the actual encoded roots
gave one internal key each in all 512 dense cases. The map key was at
position 26 in 128 cases and 27 in 384. The set split evenly between those
positions. Neither position is an operation target. Sparse seeds fit a leaf.

On each dense tree, editing that map key to 999, replacing it with 1000
and removing it returned the expected prior values. Removing the set key
also succeeded. This probe checked those operations only.
[Separate fuzzing](../../../tests/fuzz/src/targets/hylix_map.rs) explores
broader histories. The finding is specific to the point suite.

## Recommended assignments

Start the first two together. The other three can proceed independently,
with explicit premises until the caller discharges them. Keep these checks
in verification code. None requires walking application history, copying
an entire tree at runtime or restricting how an application implements a
reducer.

1. **Store and reducer composition.** Reuse the two typed cells and wire
   [real views](../../../cdk-rsx/crates/cdk-rsx-store/src/binding.rs)
   through [prepare, lease release and install](../../../cdk-rsx/crates/cdk-rsx-store/src/binding/transition.rs)
   and [nested dispatch](../../../cdk-rsx/crates/cdk-rsx-store/src/reducer.rs).
   Start with two distinct, current, initialized owners, stable routing,
   independent payloads and side-effect-free callbacks and plan destructors.
   For a positive amount `q`, require success exactly when `a >= q` and
   `b <= u64::MAX - q` under fault-free access. Read back `(a - q, b + q)`
   in a new scope. Preserve a symbolic unrelated field and restore the
   incoming loan count, with zero live loans at frame completion. Cover
   exact depletion, maximum credit, late credit refusal after debit
   preparation, a conflicting borrow and stale binding rejection. Mutations
   must catch a reversed transfer even though it preserves the total, a
   dropped credit, an early debit on refusal and a leaked loan. Prove the
   unlogged path first. A scalar transfer across owners and two edits
   inside a single map have different borrowing requirements.
2. **Hylix field identity and publication.** Compare a named Rust field,
   the [derived pair of offsets](../../../cdk-rsx/crates/cdk-rsx-engine-hylix-derive/src/lib.rs),
   [native projection](../../../cdk-rsx/crates/cdk-rsx-engine-hylix/src/codec.rs)
   and the [encoded read](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/sequence.rs)
   on the same logical input. Include padding and two adjacent, same-type
   nested scalars. Check competing loans, sibling preservation, release,
   one publication, a clean retry and fresh decoding. Require separate
   failures for swapped native offsets, swapped encoded offsets and the
   missing dirty mark above. Bind the actual derive output. Handwritten
   matching offsets would assume the central claim.
3. **Nyxus allocation through Store retirement.** Follow one nonzero class
   through allocation, initialization, [registration](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs),
   binding, use, retirement and address reuse, with a second live allocation.
   Prove the old handle fails before dereference and the neighbor survives.
   Change generation checks and free the wrong slot as controls. Identify
   which pointer, allocator and compiler rules remain trusted. Treat native
   execution, each Wasm layout and populated KEEP separately.
4. **Hylix map lookup and edit.** Start from a well-formed ordered tree
   and successful storage operations. Extend the [packed-node work](../../../verification/tools/packed_nodes.py)
   through search, selection and [edit guard drop](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/mod.rs).
   For existing key `k` require the exact result, unchanged membership and
   length, and unchanged lookup at an arbitrary `j != k` after reopening.
   Check internal keys and adjacent misses around the 32nd and 48th
   descending insertions. Corrupt the chosen child, offset and a bystander
   independently. Then compose two edits that retain both rows. Insert and
   delete histories need further work. [Nyxus collections](../../../cdk-rsx/crates/cdk-rsx-collections/src/nyxus/collections.rs)
   delegate to standard-library B-trees and need their own library boundary.
5. **Ashroot preflight through commit.** [Batch validation](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/database.rs)
   reserves nothing. For zero to two ordered inserts, hold owner, inputs,
   parent membership and index definitions fixed, with adequate resources.
   Require acceptance exactly when an independent sequential rule permits
   it. Check exact primary rows, unique and foreign indexes, unchanged
   siblings and no writes on refusal. Include the [native entry path](../../../cdk-rsx/crates/cdk-rsx-ashroot/src/backend/native.rs).
   Use the [existing oracle](../../../tests/fuzz/src/targets/ashroot_support.rs)
   and [mutation tests](../../../cdk-rsx/crates/cdk-rsx-ashroot/tests/mutations.rs).
   Reject over-refusal, skipped cross-row uniqueness and reversed parent
   order. A stale plan must invalidate the premise or be revalidated.

### Following the same effect into Rechain and Takt

- **Rechain.** Carry the first claim through [actual record admission](../../../cdk-rsx/crates/cdk-rsx-rechain/src/lib.rs),
  history, commit and replay. The [TLA+ rule](../../../verification/proofs/app-kit/Rechain.tla)
  appends the action. Specify transformed records and disabled logging
  separately, including sequence advancement. History contains the
  configured record. Derive resulting balances independently. Check two
  dispatches in one message. A business refusal leaves that dispatch's
  input unchanged. [Store still finalizes on an ordinary error](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs),
  so an earlier successful dispatch can persist. A post-write fatal failure
  requires the host rollback guarantee. A native panic cannot demonstrate
  IC rollback. [Selector dependencies](../../../verification/proofs/app-kit/OwnerTurns.tla)
  also require evidence that the actual callbacks respect their declared reads.
- **Takt.** The [retry proof](../../../verification/tools/takt_retry.py)
  selects actual decision code. Its [context](../../../verification/proofs/takt-retry/context.rs)
  substitutes a single saved node and one queue slot. Follow a manual
  retry through [node commit](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine/commit.rs),
  the [node table](../../../cdk-rsx/crates/cdk-rsx-takt/src/memory/node_table.rs)
  and [ready queue](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) with
  two rows and pre-existing unrelated work. Check exact saved request bytes,
  one correctly addressed new work item and preserved neighbors. Test a
  missing task swap, wrong identity, duplicate scheduling and a refused
  operation that changes a row. This still leaves peer execution external.

At each handoff, recheck the producer against its exact sources and tools,
prove the caller meets its preconditions and compare both representations
of the same prestate and poststate. Keep unresolved premises visible.
The [equality bridge](../../../verification/tools/equality_bridge.py) is a
precedent. The [contract-stubbing experiment](../../../verification/docs/composition.md)
has an open instrumentation qualification issue.

## Reruns and open tooling failures

These are targeted results on the reviewed commit. Source audits inspect
admission inputs. They do not execute every solver.

| Selection | Observed result |
| --- | --- |
| Root `proof-audit` suite plus `proof:rechain-pure` and `proof:store-finalization` | 94 of 95 audits passed. Both solver tasks passed including the redirected-owner and omitted-write controls. Combined command failed on the bids audit. |
| [Store loans](../../../verification/tools/store_loans.py) | `guards` and `epoch` passed three harnesses. `neighbor-negative` and `epoch-negative` produced their designated counterexamples. |
| [Store dirty](../../../verification/tools/store_dirty.py) | `flush` and `failure` passed. The runner refused `guard`, `decode-negative` and `dirty-negative` after Kani ran. |
| `tla:owner-laws` | Passed with 74 distinct safety states, two witnesses and ten controls. |
| `downstream:sdk-contracts` and `downstream:owner-collections` | Both passed after filling the isolated offline Cargo seed. Z3 checked 30 laws, 16 reachability cases and 25 deliberate counterexamples. Each engine exercised 55,296 point operations, 432 distinct point projections and 4,608 transfer cases. |
| `downstream:dex-bids` | Failed in the maintained CLI regression after the expected backing violation. |

Three fixes would restore the affected checks before expanding their scope.

1. **Store obligation inventory.** In all three refused runs, Kani emitted
   [two assertions in `flush_after_guard`](../../../verification/proofs/store-dirty/kani/support.rs)
   as unreachable because the caller passed `false`. The [inventory](../../../verification/tools/store_dirty.toml)
   omits them for those callers. The guard solver run succeeded and the
   two negative runs failed their designated assertions, but none passed
   [admission](../../../verification/tools/kani_obligations.py). Separate
   the flush-only call or register those exact unreachable branches per
   harness. Keep both assertions mandatory and reachable in `flush`.
2. **Bids source audit.** `python3 -B verification/tools/checks.py audit dex-bids`
   reports no supported authored inputs. The [fixture](../../../verification/proofs/dex-bids)
   contains only TLA+, configuration and SMT. Add an [explicit source guard](../../../verification/tools/checks.py)
   over those inputs and check that changing each file invalidates admission.
3. **Bids counterexample handling.** The [regression](../../../verification/tools/dex_bids.py)
   requires the summary to be absent. The [checker](../../../verification/tools/app_kit.py)
   writes a structured refutation before returning an error. Both preceding
   safety checks reached 199 distinct states. The underfunded run reported
   `refuted`, `importable=false`, invariant `Backed`, and the same four
   states as the private witness. Require this fresh result, the failing
   exit, precise diagnostic and matching trace. Reject unrelated failures.

Use fresh harness output directories and an isolated Cargo seed with the
locked dependencies for reproduction. Run the Kani commands outside the
product compiler environment.

```sh
python3 -B tools/test.py run --suite proof-audit --task proof:rechain-pure --task proof:store-finalization
python3 -B tools/test.py run --task tla:owner-laws --task downstream:sdk-contracts --task downstream:owner-collections --task downstream:dex-bids
for suite in guards epoch neighbor-negative epoch-negative; do
    python3 -B verification/tools/store_loans.py "$suite"
done
for suite in guard flush failure decode-negative dirty-negative; do
    python3 -B verification/tools/store_dirty.py "$suite"
done
```

For the nested-field control, use a disposable SDK copy at the recorded
revision, the pinned product environment and a private Cargo target. Run
the following from its SDK root before and after the single edit above.

```sh
cargo test --locked --offline -p cdk-rsx-store --test hylix field_guards_reuse_the_current_frame_record_with_the_whole_module_borrow -- --exact
```
