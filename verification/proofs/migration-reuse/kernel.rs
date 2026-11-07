// A real height-one builder prefix: whole first child build, then parent
// separator/mapper, stopping before the second child. Remaining ownership is
// observed while live and the fixture's actual Box owner naturally destroys it.
use super::*;
use crate::*;

fn source_release_and_effectful_reuse(fields: [u8; 5], added: u8, outside_bytes: [u8; 16]) -> bool {
    let _image_owner = owning_image();
    let keys = [11, 29, 57, 113, 239];
    let input = map::seed(keys, fields);
    let mut outside = empty_node(); outside.count = 1; outside.keys[0][0] = 219;
    outside.values[0] = [71, 72, 73];
    let neighbor = must(with_storage(|s| s.allocate(outside)));
    seal_source();
    let independent = Box::new(outside_bytes);
    let mut source = Drain::new(input);
    let count = source.remaining;
    let height = height(Map::<u8, New<1000>>::CAPACITY + 1, count);
    let root = true;
    let mut converted = [0u8; 5];
    let mut convert = |old: Old| {
        if old.moved == 2 {
            let mut scratch = empty_node(); scratch.count = 1;
            scratch.keys[0] = old.scalar.pack(); scratch.values[0] = [added; 3];
            let reused = must(with_storage(|s| s.allocate(scratch)));
            let actual = must(with_storage(|s| s.read(reused)));
            assert!(reused.0 == 1 && actual.keys[0][0] == old.scalar && actual.values[0][0] == added,
                "REUSE_PREFIX_MAPPER_USES_THE_RETIRED_SOURCE_SLOT");
            must(with_storage(|s| s.deallocate(reused)));
            inspect(|image| image.mapper_allocations += 1);
        }
        converted[old.moved as usize] += 1;
        must(with_storage(|s| s.retire_edge(old.retired)));
        New::<1000> { scalar: old.scalar, moved: old.moved, added }
    };
    let mut next = || { VALUES_CALLBACK };
    let mut node = Node::<u8, New<1000>>::leaf();
    DISTRIBUTION_STMT
    let mut iterator = sizes.into_iter().enumerate();
    let (index, size) = iterator.next().unwrap();
    FIRST_CHILD_ITERATION
    let (index, size) = iterator.next().unwrap();
    SEPARATOR_PREFIX
    // No second child is built and no parent node is installed by this cut.
    drop(next); drop(convert);
    assert!(height == 1 && count == 5 && index == 1 && size == 2 && source.remaining == 2
        && source.frames.len() == 1 && node.children.len() == 1 && node.entries.len() == 1,
        "REUSE_PREFIX_EXACT_BUILDER_AND_SOURCE_CURSOR_POSITION");
    assert!(source.frames[0].block.0 == 3 && source.frames[0].next == 2,
        "REUSE_PREFIX_ROOT_RETAINS_THE_UNREAD_RIGHT_CHILD");
    let separator = &node.entries[0];
    assert!(separator.0 == keys[2] && separator.1.scalar == fields[2]
        && separator.1.moved == 2 && separator.1.added == added,
        "REUSE_PREFIX_PARENT_SEPARATOR_VALUE_AND_OWNER_ID");
    let left: Map<u8, New<1000>> = Map { root: node.children[0], len: 2, marker: PhantomData };
    let rows = map::rows(&left);
    assert!(rows.len() == 2 && rows[0].0 == keys[0] && rows[1].0 == keys[1]
        && rows[0].1.scalar == fields[0] && rows[1].1.scalar == fields[1]
        && rows[0].1.moved == 0 && rows[1].1.moved == 1
        && rows[0].1.added == added && rows[1].1.added == added,
        "REUSE_PREFIX_FIRST_CHILD_SEQUENCE_AND_CONVERTED_FIELDS");
    let reused = inspect(|image| {
        assert!(image.source_releases == [1, 0, 0] && image.source_reads == [1, 0, 1]
            && !image.protected[0] && image.protected[1] && image.protected[2]
            && image.mapper_allocations == 1,
            "REUSE_PREFIX_ONLY_FINISHED_SOURCE_LEAF_RETIRES");
        for i in 0..5 {
            assert!(converted[i] == u8::from(i < 3) && image.retired[i] == 0
                && image.retired[i + 5] == u8::from(i < 3),
                "REUSE_PREFIX_EXACT_CONVERSION_AND_REMOVED_FIELD_PARTITION");
        }
        source_frame(image);
        image.reused_source != 0
    });
    let after = must(with_storage(|s| s.read(neighbor)));
    let p = inspect(|image| image.probe);
    let row = p[1] as usize % 5; let byte = p[2] as usize % 3; let child = p[3] as usize % 4;
    assert!(after.count == outside.count && after.leaf == outside.leaf
        && after.keys[row][byte] == outside.keys[row][byte]
        && after.values[row][byte] == outside.values[row][byte]
        && after.children[child].0 == outside.children[child].0
        && independent[p[4] as usize % 16] == outside_bytes[p[4] as usize % 16],
        "REUSE_PREFIX_PENDING_AND_EXTERIOR_RESOURCES_SURVIVE");
    reused
}

#[kani::proof]
#[kani::unwind(9)]
fn actual_child_separator_mapper_resource_join() {
    let fields: [u8; 5] = kani::any(); let added: u8 = kani::any();
    let reused = source_release_and_effectful_reuse(fields, added, kani::any());
    assert!(reused, "REUSE_PREFIX_FINISHED_SOURCE_REUSED_WITH_UNREAD_SIBLING");
    kani::cover!(fields[4] == 255 && added == 91,
        "the unread right subtree retains an arbitrary scalar while the mapper reuses the finished left leaf");
}

#[kani::proof]
#[kani::unwind(9)]
fn negative_no_reuse_with_unread_sibling() {
    let reused = source_release_and_effectful_reuse([1, 2, 3, 4, 255], 91, [79; 16]);
    assert!(!reused, "NEGATIVE_REUSE_NEVER_REUSES_RETIRED_SOURCE");
}
