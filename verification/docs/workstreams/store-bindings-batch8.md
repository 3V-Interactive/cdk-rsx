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

The owning client retains an ordinary byte Box while updating directory metadata.
It proves that this component does not touch those bytes. That Box is not an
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

No formal result is claimed by this implementation note. Exact frozen
source identities, complete proof/control populations, failures and limits will
be recorded after qualification. No SDK/runtime change is proposed.
