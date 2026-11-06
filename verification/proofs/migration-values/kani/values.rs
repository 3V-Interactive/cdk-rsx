use super::*;
#[kani::proof]
#[kani::unwind(6)]
fn actual_internal_tree_values_preserve_relation() {
    reset();
    let keys:[u8;5]=kani::any();
    kani::assume(keys[0]<keys[1] && keys[1]<keys[2] && keys[2]<keys[3] && keys[3]<keys[4]);
    let fields:[u8;5]=kani::any();
    let added:u8=kani::any();
    let source=map::seed(keys,core::array::from_fn(|i|Old {unchanged:fields[i],child:Edge(i as u8),obsolete:Edge(i as u8+5)}));
    let o=ownership::Owners::fixture();
    let mut visits=[0u8;5];
    let target=transform::values(&o,o.fixture_owned(source),|row| {
        // Exact selected transfer/produce methods surround this explicit
        // fieldwise converter. Generated OwnedRecord code is native-tested.
        unsafe {row.__transfer(|old,o| {
            visits[old.child.0 as usize]+=1;
            let child=o.fixture_owned(old.child);
            let obsolete=o.fixture_owned(old.obsolete);
            drop(obsolete);
            o.fixture_produce(||New {unchanged:old.unchanged,child:child.fixture_transfer(),added})
        })}
    });
    let output=map::rows(&target);
    let drops=retired();
    assert!(target.len==5 && output.len()==5,"MIGRATION_VALUE_COUNT");
    let mut relation=true;
    for i in 0..5 {
        relation=relation && output[i].0==keys[i] && output[i].1.unchanged==fields[i] && output[i].1.child.0==i as u8 && output[i].1.added==added;
        assert!(visits[i]==1 && drops[i]==0 && drops[i+5]==1,"MIGRATION_OWNER_MOVE_NO_RETIRE");
    }
    assert!(nodes()==(6,3,3),"MIGRATION_SOURCE_NODES_RELEASED");
    kani::cover!(fields[4]==255 && added==7 && nodes()==(6,3,3),"nontrivial internal source and target preserve a full scalar value and five distinct moved owners");
    drop(target);
    assert!(retired_prefix(10) && nodes()==(6,6,0),"MIGRATION_EXACT_FINAL_RETIREMENT");
    kani::cover!(retired_prefix(10),"all moved and removed fields retire exactly once after final target retirement");
    assert!(relation,"MIGRATION_VALUE_RELATION");
}

#[kani::proof]
#[kani::unwind(6)]
fn empty_values_calls_no_converter() {
    reset();let o=ownership::Owners::fixture();let mut calls=0u8;
    let target=transform::values(&o,o.fixture_owned(Map::<u8,Old>::new()),|_| {calls+=1;unreachable!()});
    let _: &ownership::Owned<'_,Map<u8,New>>=&target;
    assert!(calls==0 && target.len==0 && target.root.is_null() && nodes()==(0,0,0),"MIGRATION_EMPTY_RELATION");
    drop(target);
    assert!(retired_prefix(0),"MIGRATION_EMPTY_NO_RETIREMENT");
    kani::cover!(calls==0,"empty source reaches successful target without invoking a converter");
}
