# Second concise-authoring review

3 November 2026. This review follows the clean DAO and the discussion of
`Database::atomic`. It records the intended authoring changes before their
qualification; the current guides and Rust implementation remain the API
reference. The earlier study and qualification archives remain unchanged.

## Keep one read model

Repeated application point reads currently nest `Database::read`, table
selection and `TableRead::with_row`. Forwarding `Database::with_row` and
`contains_key` can remove that nesting while retaining the same closed-table
proof, borrowed callback, database gate and backend operation. A callback
handles both copied scalar records and explicit owning DTO extraction. There
is no need for a separate get-copy/get-owned/get-DTO family or a persistent
mutable-row capability.

Before:

```rust,ignore
let tally = db.read::<Decisions, _>(access, |table| {
    table.with_row(id, |row| row.copied())
})?;
```

Intended use:

```rust,ignore
let tally = db.with_row::<Decisions, _>(access, id, |row| row.copied())?;
```

Use one ordinary `read` callback when several reads or index operations should
share a table frame. The smaller method must not change missing-row semantics,
clone a decoded owning row, allocate a result collection or introduce runtime
schema dispatch. Source-level forwarding is not itself a performance result;
qualify the actual selected code and application work.

## Explain ownership and error shapes once

The existing authoring guide can hold two compact tables: exact return shapes
and actual row constructors. Iterator errors are distinct from cursor-opening
errors. `OwnedRecord` creates/splits real field owners; resource-free `record!`
adds its separate `into_stable` convenience. A decoded Hylix descriptor is not
an owner, and a universal constructor must not adopt it silently.

The Hylix ownership scope is a lexical brand, not a transaction. Likewise,
`Database::atomic` is error-to-trap composition, not an overlay: writes happen
directly and the IC rolls back the current execution if it traps. Surrounding
code that already guarantees trapping does not need another wrapper. Native
hosts still restore or discard the complete failed Store/provider image.

A small tracked treasury example should show expected business preflight
followed by indexed rows and raw owner updates in one Actor scope. Existing
large lifecycle probes are useful qualification fixtures, but rewriting their
purpose to teach this small operation would increase noise and test scope.

## Keep provider setup explicit

A Hylix-only application needs one arena format/open, `Store::with_hylix` and
`Resources::default()`. It must not copy the mixed Minima provider just because
a broader qualification fixture uses one. A short snippet and existing Hylix
lifecycle source are enough to teach these constructors; no provider registry,
new configuration state machine or automatic physical repartition is justified.
The physical header contract remains frozen in exact root memory versions and
actually selected by admission.

## Avoid extra authoring layers

Keep ordinary traits, typed callbacks and existing declaration helpers. Do not
add a second schema language, generic transaction object, mutable row guard or
runtime registry to save a few visible lines. Wire derives and source-known
physical/interpretation checks should stay build-time concerns. Any further
helper must demonstrate a real reduction on the DAO or tracked example while
preserving engine ownership and the exact business tests.

For repeated public Wire declarations, `#[cdk_rsx::dto]` can expand only the
existing Serialize, Deserialize and WireType derives with their SDK Serde path.
Keep its syntax option-free and its emitted code equivalent to the explicit
derives. It does not select a storage engine, serialize native persistent rows
or create runtime type registration. This removes a repeated declaration while
keeping the single existing Wire contract.
