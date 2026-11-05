# Direct resize success — batch 7 conditional checkpoint

The source-selected direct allocation/release arms and resize suffix now compose
under an explicit initialized owned-run premise. This closes a useful successful
path; it does **not** close the complete SDK Heap entry point, arbitrary provider
allocation, hinted/slab resizing, or Nyxus `grow_zeroed`.

## Source and theorem boundary

Qualified factory source: `bfad1d301c6cce95bd4a78fff10663f93091544d`.
Unchanged SDK: `409a7176096c06c2dd9b7e491e8dc630951e83b4`.
The added fixture/proof/tool source leaves SDK code and runtime costs unchanged.
The local Kani-manifest API is the unchanged `e7f9046c` change, cherry-picked as
`78e1da09`; it supplies no extra theorem or default-suite changes.

Actual SDK source is `cdk-rsx-platform/src/transient.rs`: `PageSource` at 52,
Heap specialization at 119, direct allocate/release at 196/234, resize suffix at
285, class guard at 513, and `run_geometry` at 572. See pinned
[SDK implementation](https://github.com/Neutrinomic/cdk-rsx/blob/409a7176096c06c2dd9b7e491e8dc630951e83b4/ver1/crates/cdk-rsx-platform/src/transient.rs).

[Checked view](../../proofs/allocator/creusot/resize_success.rs) starts with
native64 `Layout(size=37,align=65536)` to `Layout(size=65537,align=65536)` and a
real old live one-page capability plus a prepared provider-owned two-page
capability. Both are initialized `Perm<*const [u8]>` regions, page aligned,
matching the actual callback pointers. Source flags/counters alone are **not**
ownership: noncopy permissions move from old-live/new-available to
returned-old/new-live. Their disjointness follows from independently held
permission ownership, not a free Boolean assertion.

The producer/consumer chain is:

1. Exact SDK `run_geometry` body proves `(1,1)` / `(2,1)` for those layouts.
2. [Actual fixture callbacks](../../proofs/allocator/shared/resize_source.rs)
   transfer the prepared replacement permission and preserve old bytes. Release
   returns the old permission once, records the old base/count, then poisons the
   returned page. Checked callback shadows erase to those complete bodies.
3. Exact selected direct allocate arm consumes that callback contract and
   returns the new base. Exact selected direct release arm retires the old run.
4. Exact resize suffix copies the initialized 37-byte prefix before release.
   Its result owns the new run, preserves its remaining bytes, records exactly
   one release, removes the old live role, and preserves all Heap control fields.

[Runner](../../tools/resize_success.py) copies SDK bodies into erasure targets,
checks both raw-intrinsic bodies, denies contractless external functions, rejects
unchecked original target calls, and inventories every freshly translated Coma
file before proof search. The Heap representation is copied; only the field
identifier `partial` is reversibly alpha-renamed to `partial_heads`, because the
pinned frontend emits the former as a reserved Why3 keyword. The priority
representation is source checked. No runtime algorithm is rewritten.

**Composition boundary:** the staged methods contain selected direct arms and
the resize suffix, not all slab/classification/hinted bodies. The runner audits
the source class guard and ordinary Heap specialization, but this source audit
is not a deductive full-method call/branch-refinement theorem. Two generated
original fixture-trait `refines` invariant goals are explicitly classified as
unproved and excluded; checked clients invoke checked inherent shadows, not
those original trait targets. They are distinct from the core's historical
20 derived files/25 excluded goals, which this work does not modify or reprove.

## Qualified checks

```sh
python3 verification/tools/resize_success.py all
python3 verification/tools/resize_success.py native
python3 verification/tools/resize_copy.py all
python3 -m unittest discover -s verification/tools -p test_resize_success.py
```

| Check at frozen source above | Result / ignored qualification ID |
| --- | --- |
| Fresh strict-erasure deductive scope | **10 checked reports, 93 goals, 93 closed prover leaves**, `resize-success-20261105T213727Z-positive-81a6cd7e` |
| Independent wrong-prefix postcondition | Exact designated rejection, `resize-success-20261105T213746Z-wrong-prefix-2f43b4a8` |
| Independent false retirement postcondition | Exact designated rejection, `resize-success-20261105T213848Z-wrong-retirement-53005463` |
| One-byte-short executable copy | Exact strict erasure rejection, `resize-success-20261105T213950Z-erasure-b823668e` |
| Complete SDK native owning execution | Pass, `resize-native-20261105T213951Z-bb04144a` |
| Symbolic tiny raw-copy window | 1 harness, 3 mandatory covers, 250ms verifier time, `resize-copy-20261105T213736Z-positive-c4048232` |
| Tiny raw-copy independent wrong-prefix | Exact assertion counterexample, mandatory cover reached, 90ms, `resize-copy-20261105T213744Z-negative-ec8db867` |

Creusot remains immutable `6jsb7a72…`, version 0.14.0 at revision
`65349025c67e69fcd7479f1f420fa5904f69bc27`, with the existing eight pinned
frontend patches and ordinary Why3 budgets. Kani remains released 0.68.0 /
CBMC 6.11.0, native64, unwind 16 and the normal 90s cap. The native witness uses
production `rustc 1.101.0-nightly (7df81381d 2026-10-14)`. Source/tool/staging
hashes, exact clean checkout identities and original metadata are rechecked
before and after consumption; whole-crate Why3 goal enumeration is fresh.

All 466 tool regressions completed successfully. Five focused source-admission,
mandatory-assertion/cover and exact-diagnostic tests also pass after the final
runner refinement. The first strict body-control execution was correctly
rejected by the frontend but refused by the runner because its expected type
name was stale; the final run above uses the exact concrete generic name.
Earlier five-report interface-only and 29b3d715 ten-report checkpoints are
historical, not relabelled as this final run.

The three controls independently demand a false prefix boundary, falsely absent
returned-old capability, and a one-byte-shorter executable copy. Semantic controls
must fail only the designated `vc_resize_proof` while all other reports close;
the body control must receive its exact strict erasure diagnostic. Fatal/backend
or unrelated errors cannot count as expected rejection.

The [native owning witness](../../proofs/allocator/native/resize_success.rs)
executes the **complete unchanged SDK Heap**, real aligned disjoint allocations,
actual initial allocation and resize, exact copied prefix/dirty tail, observed
allocation/release counts and released base/count. Provider release overwrites
the old page with `0xd9`, independently witnessing copy-before-return ordering.
Reading the old page afterward occurs only as provider-owned returned storage.
Both native backing allocations are freed only at fixture-domain teardown.
This is one finite execution, not a whole-program formal proof.

The separate [Kani window](../../proofs/allocator/kani/resize_copy.rs) executes
one actual raw copy over symbolic initialized source `[u8;8]` and destination
`[u8;12]`, symbolic count `0..=8` and query `0..12`: exact prefix, unchanged tail
and source, covers for zero/full/partial copies, and one exact wrong-prefix
counterexample. It does **not** establish generic intrinsic semantics, page
provenance, callback ownership or the complete resize path.

## Remaining premises and next useful milestone

- Standard Layout constructor/getter interpretation and raw copy/write physical
  effects remain explicit trusted standard-library contracts. The bounded Kani
  window is independent evidence, not a replacement for the generic copy TCB.
- PageSource's disjoint pinned writable-run provenance, exclusion of provider/
  Heap metadata, and non-reentry remain the physical producer obligations.
  This proof checks a prepared native callback, not production provider growth.
- Destination bytes are initialized in this checkpoint. Arbitrary newly
  allocated uninitialized tail requires `MaybeUninit`/initialization-state
  refinement; the present dirty-tail preservation theorem must not be applied
  to every PageSource success. No generic zeroing is claimed.
- Full class-guard/early-return/callee refinement into complete ordinary Heap
  methods is still open, followed by layout-general bounds and direct shrink.
  Slab/hinted movement, failure and Nyxus grow-zero-tail are separate consumers.
- These are conditional partial-correctness contracts. No new global allocator
  progress, provider termination or allocation-success theorem is claimed.

The most useful next step is full entry-point branch correspondence with the
already checked direct arms, then initialization-state generalization. Keep
large physical backing objects out of SAT: the earlier 64KiB owning probes hit
the fixed 90s budget, while capability-based deduction closes this checkpoint.
No timeout cap was raised, no mixed-LINK result was used, and no SDK bug was
found in this scope.
