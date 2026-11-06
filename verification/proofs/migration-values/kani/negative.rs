use super::*;
#[kani::proof]
#[kani::unwind(6)]
fn moving_owner_is_not_retirement() {
    reset();let o=ownership::Owners::fixture();
    let source=o.fixture_owned(Old {unchanged:8,child:Edge(0),obsolete:Edge(5)});
    let target=unsafe {source.__transfer(|old,o| {
        drop(o.fixture_owned(old.obsolete));
        o.fixture_produce(||New{unchanged:old.unchanged,child:old.child,added:1})
    })};
    assert!(retired()[5]==1 && target.child.0==0,"MIGRATION_REMOVED_FIELD_RETIRES");
    let moved_was_retired=retired()[0]==1;
    drop(target);
    assert!(retired()[0]==1 && retired()[5]==1,"MIGRATION_OWNER_FINAL_RETIREMENT");
    assert!(moved_was_retired,"NEGATIVE_MIGRATION_MOVED_EDGE_RETIRED");
}
