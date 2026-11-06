# Store directory and binding metadata

B8-10 starts with the exact directory closures used by Store `slot`,
`resolve_bound`, `update`, `insert` and `remove`, plus the checked epoch
expression and three metadata updates in `Context::convert`. The source pin is
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.

This is a conditional metadata component. The runner preserves complete actual
closure bodies, actual directory/slot/identity/error declarations and the real
empty-directory constructor. It supplies exclusive directory access directly;
the outer health check, Rc/RefCell or Wasm directory borrow, destructor dispatch,
physical contracts and module-cell interpretation are outside this component.
Global replaces Nyxus only for the fixture's Vec allocator. Two fixed concrete
semantic-contract constants instantiate the selected insertion/publication
expressions; no general ModuleMemory author contract is proved.

The planned native64 clients cover full-width generations and epochs, canonical
u32-bounded slot numbers, actual empty-directory insertion and same-slot reuse,
conversion refusal precedence, same-address epoch invalidation, exhaustion and
neighbor frames. Slot numbers come from actual insertion in the owning clients;
the query client ranges over the canonical width rather than arbitrary external
u64 identities. Identity remains private and non-deserializable in production.

The owning client retains an ordinary byte Box while updating directory metadata
and checks preservation of its two endpoint bytes. That Box is not an
admitted PhysicalModule; returning its numeric address proves no dereference
permission, tree ownership, actual `bind`, loan lifetime, converter success or
whole Store invariant. Complete module allocation, converter callbacks, child
adoption, guard/drop and physical containment need separate contracts.

Source/receipt/tool inventories and canonical staging must be fixed before any
actual proof run. Wrong old-epoch, old-generation and neighbor assertions must
fail independently at their designated assertions with reachable covers. A
changed actual epoch check must fail canonical source admission even when the
changed staged digest is resealed. The normal corrected Kani profile retains
all safety/unwinding checks and its 90-second per-harness cap.

At initial frozen `88101ccf`, two of four positive clients complete; the query
and repeated reuse clients reach the normal 90-second cap. That cohort is
unqualified. The revised fixture reserves its small metadata capacity before
actual insertion and snapshots two Slot values instead of cloning a Vec; no
selected production body or time limit changes. Its body control also targets
the single source file actually consumed by the compiler, removing an unused
duplicate context from the initial staging design.

At `13519e56`, the query, epoch-transition and exhaustion clients close, but the
repeated symbolic-generation history still reaches the 90-second cap. That
cohort remains unqualified. The next decomposition checks a concrete owning
insert/remove/reuse history separately from one arbitrary full-width generation
retire/reuse step in admitted existing metadata. A high-generation seed assumes
that compatible directory state, not a history of 2^64 allocations. The epoch
increment also has a separate full-width client against a u128 oracle.

## Qualified component

Frozen source `f6cc0a92026ad0b5c3c270a116d55791ba3673ac`, SDK unchanged at
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, qualifies all six positive clients:
**35 independently inventoried authored assertions and eleven reachable covers**.
Every emitted safety/unwinding check also passes. These are bounded native64
components and finite histories, not an inductive whole-Store theorem.

| Phase | Ignored output ID | Outcome |
| --- | --- | --- |
| Positive | `store-bindings-positive-2115af34` | Six clients pass; verifier duration 29.401 seconds |
| Old epoch | `store-bindings-epoch-negative-fe9648a9` | Only designated assertion fails; cover reached |
| Old generation | `store-bindings-generation-negative-fdcd0a4c` | Only designated assertion fails; cover reached |
| Neighbor frame | `store-bindings-neighbor-negative-ff3f72bd` | Only designated assertion fails; cover reached |
| Consumed-source body binding | `store-bindings-body-bf578fd6` | Resealed changed epoch guard refused at canonical source comparison |

The three negative failures must match the exact authored file/line/column and
expression, not merely a copied marker. All original receipts, selected source,
staged compiler inputs and authenticated installed tools are rechecked after
execution. Final reconsumption confirms all four Kani reports and staged/source
inventories. All seven source/admission tests pass, including a marker copied
to another source location and mutation of the actual compiler input. Parsed
manifest bytes must match the captured source digest before tool execution.

A separate agent's read-only review at `ec99f9ce`/SDK16 found no blocker in the
selected bodies, resource/metadata premises, controls or stated exclusions.
Its report-precision suggestions led to the conditional-clock and endpoint
clarifications above. The final manifest-binding gate was added and the entire
positive/control cohort was freshly replayed at `f6cc0a92`. The earlier six-client
pass at `ec99f9ce` retains its original identity; its counts are not added again.

The resolution, high-generation, epoch-arithmetic and exhaustion clients admit
their supplied preexisting generation/epoch clock values. They do not construct
those clocks through arbitrary allocation/conversion histories. The concrete
empty-directory caller independently constructs its insert/remove/reuse history.
These populations are separate. The wider epoch
oracle covers every admitted positive u64 epoch, including exhaustion. Neither
case manufactures a physical module permission from the successful address.

Reproduce with the existing immutable corrected Kani installation:

```sh
python3 verification/tools/store_bindings.py all
PYTHONPATH=verification/tools python3 -m unittest test_store_bindings
```

Review and documentation commits retain the original qualification identity.
Generated output remains ignored until review and cleanup. No SDK/runtime,
production layout, instruction path or synchronous upgrade policy changes.
