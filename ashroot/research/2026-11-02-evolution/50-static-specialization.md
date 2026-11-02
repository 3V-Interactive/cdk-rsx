# Omit unused nullable-reference maintenance

Selected after the first evolution artifact batch, 2 November 2026. Preserve that
baseline and qualify a fresh source generation after this change.

The expanded native fixture exposes CRUD, prefix batches, lazy reads, deletion
and rollback endpoints. Its first prepared image is 680,208 bytes against the
matched handwritten control's 574,994: +105,214 bytes. WABT attributes +61,367
bytes to executable code and +34,265 to names. These are this baseline's measured
sizes, not the frozen first-generation percentages.

V1/V2 have no SetNull relationship. Their generic deletion implementation can
nevertheless retain grouped nullable-edit preparation and application helpers.
Use a crate-private const function over sealed compiler metadata to detect this
case. After the unchanged bounded graph plan succeeds, a const-selected branch
commits the planned deletions and returns zero nullifications. The general
nullable path remains available for V3 and other schemas using SetNull.

This adds no runtime schema scan, registry, persisted flag, author-selected
capability or new unsafe assumption. Complete reverse lookup, actual parent
existence, Restrict, cyclic cascade deduplication, operation budgets and gate/
poison/retirement behavior stay in the existing plan and erase paths. Each index
supplies its delete rule through the same sealed metadata used by incoming-edge
enumeration. A domain without a declared SetNull edge cannot produce a nullable
edit intent under its existing adapter contract.

The compiler still type-checks the general implementation. Constant evaluation,
optimization and section collection can remove its unreachable call graph from
the no-SetNull instantiation. The planner itself remains general; do not infer
all nullable machinery disappears, or predict a byte saving by summing symbol
sizes. This source change changes the library interpretation policy and requires
fresh artifacts, native tests and actual matched IC checks. Keep executable,
metadata and gzip size attribution separate. Keep the change only after measuring
its result against this preserved baseline.
