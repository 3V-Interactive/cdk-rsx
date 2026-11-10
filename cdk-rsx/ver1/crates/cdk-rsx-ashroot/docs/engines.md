# Engine selection and engine changes

Each table selects its own backend. Index maintenance, uniqueness, foreign keys
and bounded deletion use the same database API across those choices:

```rust,ignore
unsafe impl cdk_rsx_ashroot::TableSpec for People {
    type Key = u64;
    type Row = Person;
    type Backend = cdk_rsx_ashroot::backend::Nyxus;
    type Position = cdk_rsx_ashroot::I0;
    type Indexes = cdk_rsx_ashroot::list![cdk_rsx_ashroot::Descending<Score>, cdk_rsx_ashroot::Unique<Name>];
    const POLICY: [u8; 32] = PERSON_POLICY;
}
```

Another table in the same `DatabaseSpec::Tables` list can select Hylix or
Minima. Relationships cross these private table modules through the database;
the application receives no individual table key or mutable index handle.
Business services can remain separate transient objects over that database.
Independent databases remain separate integrity domains: strong foreign keys
cannot point outside their closed table list.

| Backend | Primary rows | Ordered, unique and reverse indexes | Input ownership |
| --- | --- | --- | --- |
| `Nyxus` | Native retained B-tree | Native retained B-tree sets | Owned `Row: NyxusData` |
| `Hylix` (feature `hylix`) | Stable B-tree | Stable B-tree sets | Scoped `Owned<Row: HylixValue>` |
| `Minima` (feature `minima`) | Stable `SlotArena<Row>` with a native key directory | Native retained B-tree sets | Owned `Row: Fixed` |

Minima is deliberately a hybrid backend. Fixed row payloads live in Minima;
the primary directory and ordered indexes live in Nyxus. No frozen collection
is rebuilt on ordinary writes. The directory stores only each slot's index
and generation, and replacement reuses the existing slot.

`record!` declares immutable resource-free fields once and supplies the row
contracts for enabled engines. Other row types implement the SDK's real
ownership/encoding contracts; Nyxus and Hylix rows do not need `Clone` merely
because another table uses Minima. See [authoring](authoring.md) for the schema
safety obligations and policy dependencies.

## Resources and physical authority

Nyxus needs no byte provider. Hylix uses the Store's installed Hylix provider.
Minima also needs `Resources::minima(root, Rc<RefCell<provider>>)`, supplied when
creating or binding the database. Ashroot durably retains the Minima root and
checks that a supplied provider belongs to it. Providers and scratch buffers
remain transient and are reconstructed after restoration.

Keep provider construction in a small application-local `root/storage.rs`; the
[runnable canister](../../../../../tests/canisters/ashroot-probe/src/root/storage.rs) shows
that factoring. Hylix-only applications can format/open a direct Hylix arena,
attach it with `Store::with_hylix` and use `Resources::default()`. They need no
Minima arena or feature. Nyxus-only applications need neither provider.

For Hylix alone, provider setup is:

```rust,ignore
let arena = cdk_rsx_engine_hylix::Arena::format(bytes, HYLIX_CONTRACT)
    .map_err(|_| cdk_rsx_ashroot::Error::Resource)?;
let store = store.with_hylix(arena)?;
let resources = cdk_rsx_ashroot::backend::Resources::default();
```

On restore, use `Arena::open(bytes, HYLIX_CONTRACT)` instead of `format`.
Here `bytes` is the application's one physical provider, uniquely acquired
after old-code teardown; `store` is initialized or canonically reopened first.
Freeze the header contract in the root's exact memory version, select it in
root admission, and use that same value to format/open the arena. The
[Hylix lifecycle fixture](../../../../../tests/canisters/hylix-probe/src/root/mod.rs)
shows native/IC provider acquisition and teardown. Its additional admission and
qualification machinery is not required by Ashroot.

When Hylix and Minima share physical IC stable memory, Minima's arena owns that
physical capability and supplies Hylix's virtual image through `hylix_memory()`.
The [root lifecycle](../../../../../tests/canisters/ashroot-probe/src/root/mod.rs) selects
the admitted source version, reads its saved opaque Minima root, reconstructs
the matching providers and delegates conversion. Keep that exact-version
selection explicit. Plan the physical layout before filling
the database; changing a table backend does not automatically repartition an
existing independently acquired physical stable image.

## Changing a populated table's engine

A backend changes the admitted representation and ownership. Changing a type
alias and attempting ordinary KEEP must reject. Preserve the source schema and
root declaration, declare the target schema, and run an explicit owner-local
conversion:

- `Reindex` moves unchanged primary storage and rebuilds target indexes. Use it
  to add, remove or change an index while keeping the row type and backend.
- `Recode` lends each source row and requires exactly one target-owned row via
  `Sink::store`. Use it for engine changes or changed row encodings. Hylix
  targets require an actual scoped stable owner, including correct construction
  of any nested owning fields.

A Recode mapper is an owner-local converter. It constructs the target input and
uses its Sink; it must not read siblings, clocks or external state, issue external
effects or perform unrelated writes. This is an authoring obligation, rather
than a statically checked Rust effect system.

`migration::migrate` preserves mapped primary IDs while allowing fields, indexes,
relationships and table count/order to change. Target actions explicitly select
`from::<OldTable,_>(mapper)`, create `New` tables or populate them with `Seed`.
Unselected source tables retire. `NativeValues` and `HylixValues` move unchanged
owning fields without cloning their payloads. Row/unique checks build the target;
the complete target foreign graph is validated before publication. Limits bound
source/target population and conservative foreign-key validation work. Native
owned-value conversion builds indexes as it maps rows; final foreign references
stream directly into validation without a temporary collector. With no library
reference staging, migration does not charge the shared `Limits.bytes` field;
zero bytes is valid, as are zero row/edge limits for an empty migration. This is
not a cap on backend/workspace/mapper allocations or peak memory. Bound and
qualify those and arbitrary mapper execution separately. Conversion
failures trap so the IC rolls back the whole upgrade execution; native callers
must restore or discard the complete failed Store snapshot.

The [domain's V2 converter](../../../../../tests/canisters/ashroot-probe/src/fleet/memory/v2.rs)
contains both forms. Its engine variant moves People from Nyxus to Hylix, Cars
from Hylix to Minima, and Passes from Minima to Nyxus in one checked conversion.
This is explicit data conversion, rather than a promise that the engines have
interchangeable persisted bytes. The V3 fixture also changes table count/order,
row fields, relationships and indexes. Conversion remains one synchronous
canister upgrade; DTS supplies additional rounds within the deployment's total
upgrade budget. There is no application-level multi-message migration mechanism.

SDK collections remain usable directly. Adding Ashroot to an application is
optional; no SDK engine, existing collection API or raw-memory module acquires
Ashroot hooks.
