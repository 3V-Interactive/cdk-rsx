# Fused primary edit: source review before optimization

Status: reviewed design, not an implemented or measured optimization. Select it
only after the maintained benchmark records the matching baseline. Source is the
current Ashroot adapters and database mutation coordinator; this note makes no
PocketIC performance claim.

## Recommended shape

Add one callback operation to `RowStorage`, with a conservative default:

```rust,ignore
fn edit_with<'a, I: PrimaryKey, T>(
    rows: &mut Self::Rows<I>,
    id: I,
    context: &mut Context<'_>,
    prepare: impl FnOnce(Option<&Self>, &mut Context<'_>)
        -> Result<(Self::Input<'a>, T)>,
) -> Result<T> {
    let (input, result) = Self::get(rows, id, context, prepare)?;
    Self::put(rows, id, input, context); // existing fatal-on-commit-failure contract
    Ok(result)
}
```

Native rows override this with one safe `BTreeMap::entry`: lend `entry.get()` to
the callback, then insert the returned input through that same entry. A vacant
entry lends `None`. No saved node addresses, unsafe continuations, extra owning
tokens, row clones or local rollback mechanism are necessary.

Minima overrides it with one directory entry. An occupied entry supplies the
existing slot identity; a vacant entry is retained until actual slot allocation
and publication of `(index, generation)`. Keep all provider, collection-owner,
live-state and generation checks. The post-callback `SlotArena::set` still checks
its fresh live header; retaining an address is not permission to skip validation.

In the database coordinator, split `state.rows` and `state.indexes` and call
`edit_with` inside one backend write loan only when both facts are compile-known:

- The backend explicitly permits preparing under a write loan. Nyxus and Minima
  qualify; Hylix does not opt in.
- No index declares a relationship targeting this table's own position.

An engine/backend constant with a false default avoids requiring new special
implementations from existing custom adapters. Derive the self-relationship fact
from the complete closed `Indexes::METADATA` in const evaluation. Do not rebuild
or scan schema metadata at runtime. A positive name such as
`HAS_SELF_RELATION` makes the guarded branch easier to read.

The callback keeps the existing order: primary insert/replace mode check,
outcome selection, factory, row validation, index/relationship preparation,
`gate.begin`, index commit, then return the new input and outcome. The row
adapter installs that actual input after the callback returns. The coordinator
calls `gate.finish` only after successful installation.

## Error and ownership boundary

This distinction is required, including in the public adapter documentation:

1. An error before the callback succeeds is an ordinary refusal. The old row and
   all indexes remain intact. An unused owning input is retired exactly once.
2. Once the callback succeeds, index changes may already exist. Every subsequent
   row-installation or publication failure must trap. It must never return an
   ordinary `Err` to the caller.

The default above uses the existing infallible/fatal `put`. Native entry
insertion has no recoverable failure result. Minima must use its existing fatal
installation pattern (`expect` plus the live-result invariant), rather than
propagating `set` or `allocate` errors with `?` after index commit. This matters
especially for `*_many`: its ordinary prefix-refusal path calls `gate.finish`.
Returning a post-commit error there could incorrectly clear the native poisoned
state and expose an inconsistent row/index combination.

A custom backend opting into fused edits must also promise that acquiring the
write loan does not publish a logical change and that no ordinary publication
error follows a successful callback. This belongs with its unsafe `Backend`
contract, rather than an undocumented performance boolean.

Keep the old row borrowed only until preparation finishes. The returned input
owns its new edges; it cannot borrow from the callback's old row. Occupied native
entry replacement retires the displaced actual row exactly once after its index
delta has been approved. Do not preserve the old row merely because projected
keys are unchanged: a replacement may carry different real owners.

## Why the exclusions are necessary

`ModuleRef::write` for native data acquires a checked mutable `RefCell` loan and a
frame loan token. It does not eagerly change user data. By contrast,
`cdk_rsx_store::hylix::write` immediately marks the frame record dirty. Running
ordinary Hylix refusals through this new write path could introduce publication
work even when the operation is rejected. Preserve Hylix's current read-first
preflight; the default row helper does not itself justify opting Hylix in.

Self-FK preparation may need to read a different primary key in the current
table. Holding the whole table's mutable loan or a mutable B-tree entry would
block that legitimate lookup. Keep the existing shared-read preflight for any
self-relationship, including nullable self-FKs and custom definitions declaring
a self target. The current self-reference shortcut `(target == this table &&
key == current id)` remains in that fallback. Do not special-case only one row's
current value or reorder primary/factory/validation/FK errors to obtain fusion.

The existing unsafe `Definition` contract makes this static decision possible:
`TARGET` must describe the complete relationship, a nonforeign definition may
request no parent check, and a foreign definition may request only its declared
target. A custom implementation violating that contract is not grounds for a
new runtime schema monitor.

## Factory and Minima loan behavior

Preserve `_release_factory` behavior. Minima already finishes the provider loan
before calling the higher-level callback, but its `Context` can retain the node
buffer loan. For `update_with`, release that buffer before invoking application
factory code, so another database sharing the provider resources can perform a
nested read. Reacquire the workspace for index parent checks or the final slot
write as needed. Do not hold a provider or node-buffer loan across the factory.

The current database root write gate already prevents a factory from reentering
ordinary reads or writes on that same database. Therefore the additional table
write loan does not remove a supported same-database public read path. Reads
through a different database remain relevant and must retain their current
provider/workspace behavior.

## Expected gains and deliberate limits

For a native scalar edit on a table without self-FKs, the intended structural
gain is one primary search rather than preflight lookup followed by insertion,
and one table module loan rather than read then write. Index preparation,
validation, exact maintenance and old-owner retirement remain present.

For Minima, the intended gain additionally removes repeated PK-directory
resolution and reconstruction of the same slot identity. It does not remove
the final slot live-header check or the encoded row write. An interface lending
`Option<&Row>` still decodes an occupied Minima row before the mode-check callback;
do not claim that this alone makes duplicate-primary refusal payload-free.
Hylix and self-FK tables deliberately retain their current paths.

The abstraction needs no new associated state, persistent fields, runtime
registry or SDK default-map behavior change. It adds a generic callback like the
existing `get`, and source-known branches should disappear on monomorphization.
Measure generated code size rather than assuming this from source.

## Qualification required before selecting the change

Use matched primitive, direct-domain and Ashroot cells at 32 and 1,024 existing
rows. Record actual IC instructions, frame/page costs and exact resulting work;
link native structural counts to the same cases. Prioritize zero/one/four-index
inserts, occupied and missing upserts, identical and changed-key replacements,
and `update_with`. Keep the public batch aliases in the matrix because they
share `mutate_locked`.

Preserve and test duplicate/missing primary precedence, factory refusal, row
validation, unique/FK refusal, successful-prefix accounting and an unconsumed
batch suffix. Cover cross-table FKs on the fused path and both same-id and
other-id self-FKs on the fallback. Test actual non-Clone native owners, rejected
inputs and displaced-owner retirement. Include a Minima factory that reads a
different database sharing its resources, and a stale/mismatched slot/provider
refusal. A commit-time fault must trap, leave native state poisoned and roll back
on the IC; it is never a normal successful-prefix refusal.

After the local matrix passes, qualify any actual shared SDK runtime change with
the maintained Nyxus and Hylix Heavy16 controls. An Ashroot-only implementation
using existing SDK primitives does not itself authorize a change to the SDK's
ordinary map behavior.
