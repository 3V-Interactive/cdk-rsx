# How proofs compose

A lower layer exports a contract: what it requires from callers and what it
guarantees when it returns. A caller proves those requirements at each call and
then uses the guarantees to establish its own contract. This keeps each proof
from reopening the entire implementation beneath it.

## What a transfer proof covers

Take an action that moves `q` units from one account to another. Keeping
the sum constant would also allow an implementation to move the money
in the wrong direction. The [typed dispatch proof](workstreams/typed-dispatch.md)
checks each resulting balance, both unrelated tags, the exact refusal
reason and readback after the old scope ends. It starts with two live
Store cells. Run it with `python3 -B tools/test.py run --task proof:typed-dispatch`.

The following checks answer different questions about the operation.
Use only the ones that match the actual implementation.

| Question | SDK check | Remaining caller obligation |
| --- | --- | --- |
| Can an old binding reach a reused address? | [Nyxus lifecycle](workstreams/nyxus-lifecycle.md) follows a handle through release and reissue on the same span across two frames. | Establish the physical ownership, allocator class and routing assumptions at the use site. |
| Will a nested field update survive decoding? | [Store fields](workstreams/store-fields.md) checks the SDK derive, projection, dirty mark, flush and fresh decode. | Connect the actual record and provider to that byte model and the complete frame lifecycle. |
| What if both accounts share one map? | [Hylix map laws](workstreams/hylix-map-laws.md) check packed selection and a transfer between two existing rows. | Establish the tree shape and separately justify inserts, removals and other layouts. |
| Does approval match the eventual indexed rows? | [Ashroot batch](workstreams/ashroot-batch.md) checks bounded preflight and ordered commits. | Keep inputs and owners stable through admission. Justify the schema, custom constraints and storage representation. |
| What if a second action fails? | [Rechain admission](workstreams/rechain-admission.md) checks transformed records, replay, disabled logging and refusal after an earlier commit. | Connect the chosen record hook, storage and host rollback to the application. |
| What if a call needs to resume? | [Takt persistence](workstreams/takt-persistence.md) checks which task and ready work change, including the saved request. | Establish peer behavior and the application's evidence for resolving uncertainty. |

## Where the proofs connect

- [Recorded transfer](workstreams/logged-transfer.md) runs Rechain admission
  and the nested Store decisions on one action. It checks the saved payload,
  listener, private balances and replay together. A late refusal must leave
  both accounts and the chain unchanged.
- [Installed transfer](workstreams/installed-transfer.md) compiles the
  same Rust decisions for both Wasm widths. It checks the decision bodies
  symbolically and compares installed observations to the native transaction,
  including the difference between applying a change and committing a message.
- [Collection histories](workstreams/owner-history.md) prove mathematical
  invariants over arbitrary finite histories. [Hylix induction](workstreams/hylix-induction.md)
  establishes a narrower implementation argument on a fixed three-key
  leaf. Its transfer keeps the debit key present. A ledger that removes
  spent accounts and maintains a separate index needs further storage proofs.

These checks have different starting states. The installed transfer uses
unlogged Store dispatch. Its rollback traces do not establish persistent
Rechain rollback. To reuse a result, identify the exact producer inputs,
map the application's state to the checked state and prove the call
preconditions. The reports do not discharge application obligations by
themselves.

## Contract instrumentation

The executable [span-contract example](../proofs/allocator/kani/contracts.rs)
experiments with this using Kani:

1. `prove_span_contract` checks a wrapper that calls production `span_bytes`.
   For a valid class, the result is a power of two between 256 and 32,768 bytes.
2. `span_contract_composes_into_placement` calls that wrapper using
   `stub_verified`. Kani abstracts the callee by its checked contract. The caller
   establishes the class precondition and proves that the resulting span divides
   a half-page and fits in that interval.
3. At the original experiment checkpoint, the [runner](../tools/kani.py)
   required both harnesses, their successful property checks and the caller's
   reachable cover. A successful stubbed caller alone was insufficient.

The original experiment command was:

```sh
python3 verification/tools/kani.py run contracts
```

The current [source-obligation gate](report-inventory.md) refuses this
unregistered experimental suite before launching a verifier. The earlier
passing output below remains a historical, unqualified observation. Restoring
the experiment requires a reviewed source inventory as well as resolving its
instrumentation qualification gap.

**Qualification open:** the 4 November foundation review reran this example
and observed backend warnings in Kani's internal `enter_contract_clause` and
`exit_contract_clause` depth handling: calls involving `usize::saturating_add`
and `saturating_sub` had missing arguments replaced with nondeterministic values.
Both harnesses still reported success. That is insufficient to qualify this
modular proof path until the warning's semantic effect is established or the
instrumentation is repaired and rechecked. The demonstration must not be used
as an established producer/consumer bridge. It also does not prove slot
allocation, pointer safety or the entire allocator.

The same warning affects the new experimental stable-capacity contract client.
The stable workstream instead exports direct actual-source checks without
contract stubbing. Ordinary Kani source checks and the Creusot page-pool contracts
do not depend on this experimental dispatch path. They retain their existing
individual qualifications; this observation is not evidence of a production
allocator bug or of unsoundness in every Kani check.

## Intended memory-layer contracts

| Producer | Guarantee available to its consumer | Consumer obligation |
| --- | --- | --- |
| Physical page provider | Owned, disjoint, pinned, aligned runs; growth preserves live bytes | Request valid sizes/alignment; obey ownership and release contracts |
| Slab/buddy allocation engine | Owned, aligned byte extents; correct resize and release | Supply exact live pointer/Layout; preserve exclusive ownership |
| Owning containers | Safe element access and lifetime management | Uphold element type and ownership contracts |
| Store/module memories | Scoped access, private ownership and checked lifecycle transitions | Respect module boundaries, access scopes and upgrade admission |

This table is a roadmap. Most of these guarantees have not yet been established
by formal proofs here. In particular, a provider that models only control
metadata cannot establish actual payload zeroing, pinning or preservation.

## Limits must also compose

A bounded claim remains bounded when used by a caller. For example, proving a
three-operation history in a 70-page arena does not justify arbitrary histories
or the full production address range. Either the caller stays within that scope,
or another proof establishes the required general invariant.

For arbitrary legal histories, a typical inductive proof establishes a valid
initial state and proves that every operation preserves the invariant. It must
also connect the invariant to the advertised API guarantees. Preconditions must
be satisfiable and useful; making all calls unreachable is not verification.

Every result retains its language/memory model and trusted assumptions. A native
source proof does not automatically establish compiler correctness, Wasm layout,
absolute address behavior, IC execution or upgrade quiescence. Higher layers may
reuse only the guarantees actually established by the checked lower layer.

Proof source and specifications are versioned together with their implementation
dependencies. Changed code or contracts require rechecking affected consumers.
Verification remains a development/CI activity; the contracts add no runtime
ownership tables or recursive proof checks to application execution.

## Using different verifiers

A caller can use a different verifier, but the tools do not automatically exchange
proved theorems. An imported specification is an assumption until its connection
to the checked producer is established. Record the exact implementation, target,
preconditions, postconditions and trusted memory primitives at that boundary.

The page-authority work uses Verus for mathematical word and run-partition
theorems and Creusot for annotated production methods. Creusot checks those
methods' erased bodies against the originals with `--erasure-check=error`.
The Creusot proofs establish their own bit arithmetic; they do not silently
import the Verus results as axioms. A separate
[source-linked recovery proof](workstreams/recovery.md) now checks the actual
cursor: validation precedes mutation, each reclaimed Runtime run starts at the
cursor, and every exact Store/Control run survives. It derives these guarantees
from the checked validator, lookup and release contracts. It does not import
the abstract Verus recovery theorem, prove payload safety or establish upgrade
quiescence.

The checked `mark_preserves_partition` client now gives a concrete source-level
example: it calls the erasure-checked production marker, then proves the packed
run invariant from that method's exact owner/head/end effects. It requires a
valid initial partition and a free candidate interval. It reuses the checked
producer contract without reopening the marker's body, while retaining the
producer's memory assumptions and partial-correctness boundary.

The [equality bridge](workstreams/equality.md) imports six narrow comparison
contracts into Creusot after fresh actual-source Kani proofs. Each consumer run
checks native target, unchanged producer/consumer inputs, complete reports,
compiler-generated derive bodies across the three pinned compilers, and checked
DeepModel/oracle correspondence. Missing proofs or changed sources fail closed.
The six wrappers remain explicit cross-verifier trust leaves: this mechanism
does not make Kani and Creusot share a proof kernel. Standard-library default
inequality and compiler correctness retain their stated trust boundary.

That equality/oracle bridge uses direct assertion harnesses, without Kani's
experimental function-contract instrumentation. The qualification gap above
does not withdraw its checked producer results.

The [buddy and bin checks](workstreams/engine.md) prove actual local bitmap and
link effects. They do not yet export an arbitrary-history allocation contract.
The [platform checks](workstreams/platform.md) verify actual wrapper arithmetic
under explicitly modeled Wasm growth semantics. Pointer permissions, physical
payload frames and provisioning remain separate obligations. A higher layer
must not replace those missing guarantees with a broader assumed provider.


The checked [lifecycle lemma](../proofs/page-pool/creusot/lifecycle.rs) connects
the independently proved initializer and saved-image contracts. Every image
satisfying the actual initializer's `initialized` postcondition also satisfies
`config_well_formed` and the validator's `saved_valid`, including protected-run
coverage within physical pages. The first focused attempt needed the header
conjunction split into its concrete fields; all final obligations close without
new assumptions. This is checked contract compatibility, not a separate proof
of an IC startup entry point. It retains both methods' physical-memory and
partial-correctness boundaries.


The [sixth-batch allocator contracts](../../research/verification/qualifications/batch6.md) lift per-cell laws to
all 256 cells using ghost induction over fixed before/after snapshots of the
same actual split or coalesce execution. A consumer still supplies the valid
forest, embedding and physical ownership premises. The actual nonfinal release
prefix is composed on the same header; the last-owner provider call remains
open. A separate slab final-dispatch recorder exports pre-call observations
only, with no physical release or post-call frame guarantee.

The historical [LINK representation comparison](workstreams/slab-release-batch6.md)
with the original backend accepted a false property in one mixed representation.
The [corrected backend and fresh paired comparison](workstreams/kani-representation-batch7.md)
now agree on the three true and three independent false properties. That
diagnostic still exports no allocator producer ticket. Neither it nor passing
operation-specific UNLINK/byte fixtures establishes general Rust provenance,
compiler correctness or a memory-model theorem. Experimental function-contract
dispatch remains separately unqualified at its recorded instrumentation boundary.

Authored helper assertions must be registered in the source-obligation inventory
and their valid paths must be reachable; every intentionally false control must
fail at its designated property with the exact report population and exit code.
Current-source audits check helper assertions separately from implicit overflow,
bounds and forbidden-call panic properties, which may correctly be unreachable.
General automatic discovery/enforcement of every future helper assertion is
not established by the current registry. This remains an explicit verification
authoring and review obligation, not a production runtime check.
