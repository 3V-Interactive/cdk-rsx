// The complete actual values/Drain/build bodies share this same image, also
// during the effectful mapper. The bounds are fixed; observations are symbolic.
use super::*;

pub struct Observation { pub reused: bool, pub changed_shape: bool }
fn joined<const WIDTH: usize>(keys: [u8; 5], fields: [u8; 5], added: u8, outside_bytes: [u8; 16]) -> Observation {
    start_image();
    let source = map::seed(keys, fields);
    let mut outside = empty_node(); outside.count = 1; outside.keys[0][0] = 219;
    outside.values[0] = [71, 72, 73, 74, 75, 76];
    let neighbor = must(with_storage(|s| s.allocate(outside)));
    seal_source();
    let independent = Box::new(outside_bytes);
    let mut visits = [0u8; 5];
    let target = map::build::values(source, |old| {
        // Same storage as both Drain and build, with no held callback loan.
        let mut scratch = empty_node(); scratch.count = 1;
        scratch.keys[0] = old.scalar.pack(); scratch.values[0] = [added; 6];
        let block = must(with_storage(|s| s.allocate(scratch)));
        inspect(|image| image.mapper_allocations += 1);
        let read = must(with_storage(|s| s.read(block)));
        assert!(read.keys[0][0] == old.scalar && read.values[0][0] == added, "REUSE_EFFECTFUL_MAPPER_ROUNDTRIP");
        must(with_storage(|s| s.deallocate(block)));
        visits[old.moved as usize] += 1;
        must(with_storage(|s| s.retire_edge(old.retired)));
        New::<WIDTH> { scalar: old.scalar, moved: old.moved, added }
    });
    let rows = map::rows(&target);
    assert!(target.len == 5 && rows.len() == 5, "REUSE_EXACT_TARGET_CARDINALITY");
    for i in 0..5 {
        assert!(rows[i].0 == keys[i] && rows[i].1.scalar == fields[i]
            && rows[i].1.moved == i as u8 && rows[i].1.added == added,
            "REUSE_ORDER_SCALAR_AND_MOVED_IDENTITY");
        assert!(visits[i] == 1, "REUSE_CONVERTER_CALLED_ONCE");
    }
    let reused = inspect(|image| {
        assert!(image.mapper_allocations == 5, "REUSE_MAPPER_USED_THE_SHARED_STORAGE");
        for i in 0..3 {
            assert!(!image.protected[i] && image.source_reads[i] == 1
                && image.source_releases[i] == 1, "REUSE_EXACT_SOURCE_RELEASE_AND_CLEANUP");
        }
        for i in 0..5 {
            assert!(image.retired[i] == 0 && image.retired[i + 5] == 1,
                "REUSE_ADOPTED_FIELDS_SURVIVE_REMOVED_FIELDS_RETIRE");
        }
        image.reused_source != 0
    });
    assert!(reused, "REUSE_RETIRED_SOURCE_SLOT_ACTUALLY_REUSED");
    let old_capacity = Map::<u8, Old>::capacity();
    let new_capacity = Map::<u8, New<WIDTH>>::capacity();
    let changed_shape = new_capacity != old_capacity;
    assert!(old_capacity == 3 && new_capacity == if WIDTH == 500 { 7 } else { 3 }, "REUSE_PRODUCTION_CAPACITY_EXPRESSION");
    let after = must(with_storage(|s| s.read(neighbor)));
    let p = inspect(|image| image.probe);
    let row = p[1] as usize % 7; let byte = p[2] as usize % 6; let child = p[3] as usize % 8;
    let neighbor_same = after.count == outside.count && after.leaf == outside.leaf
        && after.keys[row][byte] == outside.keys[row][byte]
        && after.values[row][byte] == outside.values[row][byte]
        && after.children[child].0 == outside.children[child].0;
    let probe = p[4] as usize % 16;
    assert!(neighbor_same && independent[probe] == outside_bytes[probe],
        "REUSE_EXTERIOR_SLOT_AND_INDEPENDENT_OWNER_FRAMED");
    map::retire(target);
    inspect(|image| {
        for i in 0..10 { assert!(image.retired[i] == 1, "REUSE_FINAL_FIELD_RETIREMENT_EXACTLY_ONCE"); }
        assert!(image.allocated == image.freed + 1, "REUSE_ONLY_EXTERIOR_SLOT_REMAINS");
    });
    must(with_storage(|s| s.deallocate(neighbor)));
    drop(independent); end_image();
    Observation { reused, changed_shape }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(9)]
fn shared_image_same_shape_and_mapper_allocations() {
    let keys = [11, 29, 57, 113, 239];
    let fields: [u8; 5] = kani::any(); let added: u8 = kani::any();
    let out = joined::<1000>(keys, fields, added, kani::any());
    assert!(out.reused && !out.changed_shape, "REUSE_SAME_SHAPE_JOIN");
    kani::cover!(fields[4] == 255 && added == 7, "same-shape migration reuses a source block while mapper allocates in the same image");
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(9)]
fn shared_image_changed_shape_and_mapper_allocations() {
    let keys = [11, 29, 57, 113, 239];
    let fields: [u8; 5] = kani::any(); let added: u8 = kani::any();
    let out = joined::<500>(keys, fields, added, kani::any());
    assert!(out.reused && out.changed_shape, "REUSE_CHANGED_SHAPE_JOIN");
    kani::cover!(fields[0] == 255 && added == 91, "changed-shape migration preserves all rows and drains source owners after reuse");
}
