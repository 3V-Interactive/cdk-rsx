# Aspirational Rust API — 2 November 2026

This document records the intended developer surface before implementation.
Examples are proposals, not compile-checked claims. Update living documentation
to the actual accepted API when qualification completes; preserve this proposal.

```rust,ignore
use ashroot::{Database, TableSpec, Projection, Ordered, Unique, Foreign, Cascade};

pub struct People;
pub struct Cars;
pub struct Fleet;

impl TableSpec for People {
    type Database = Fleet;
    type Row = Person;
    type Backend = ashroot::nyxus::BTree;
    type Indexes = (Ordered<ByScore>, Unique<ByName>);
    // Frozen version policy and a typed table position are explicit.
}

impl Projection<People> for ByScore {
    type Key = u64;
    fn project(row: &Person) -> ashroot::Result<Option<u64>> {
        Ok(Some(row.score))
    }
    // Complete own/helper policy supplied explicitly.
}

impl TableSpec for Cars {
    type Database = Fleet;
    type Row = Car;
    type Backend = ashroot::nyxus::BTree;
    type Indexes = (Foreign<Owner, People, Cascade>,);
}

impl ashroot::DatabaseSpec for Fleet {
    type Key = u64;
    type Tables = (People, Cars);
    // Compile the closed schema and freeze database interpretation.
}
```

Applications attach `ashroot::Memory<Fleet>` through an ordinary ChildSlot. That
private library owner creates one private table memory per declared table.
Root startup binds Database<Fleet> once. Business services may share its typed
table read capabilities without receiving raw records, index storage or keys.

```rust,ignore
// Within one ordinary root frame; db is already bound.
db.insert::<People>(scope, person_id, person)?;
db.replace::<People>(scope, person_id, replacement)?;
db.read::<People>(access, |people| {
    people.index::<ByScore>().top_into(100, &mut ids)
})?;

// Deletes Cars whose Owner points to this person; bounded, preflighted.
db.remove::<People>(scope, person_id, ashroot::Limits::default())?;

// Existing SDK storage stays independently usable beside Ashroot.
ordinary_service.view(scope).perform_existing_operation()?;
```

Hylix uses the same logical declarations with its own backend and scoped owned
row input. It never acquires a Row:Clone requirement or silently adopts decoded
owning aliases. A one-table database uses the same mechanism without relation
machinery. Explicit migration helpers preserve rows/IDs and rebuild the target
indexes under frozen predecessor/target schemas.
