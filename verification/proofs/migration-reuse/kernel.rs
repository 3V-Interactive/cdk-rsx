// Exact critical source/separator transition from a constructed valid boundary.
// The first target child and the consumed source-left rows are initial facts;
// this cut does not claim to derive them from the whole runtime prefix.
use super::*;
use crate::*;

const KEYS: [u8; 5] = [11, 29, 57, 113, 239];

fn completed_child(fields: [u8; 5], added: u8) -> (Block, Block, Drain<u8, Old>) {
    let keys = KEYS;
    // The admitted boundary is constructed directly. No claim is made here
    // that these initial completed-child facts were produced by a prior run.
    let (first_child, neighbor, root_frame, left_frame) = inspect(|image| {
        let mut left = empty_node(); left.count = 2;
        left.keys[0] = keys[0].pack(); left.keys[1] = keys[1].pack();
        left.values[0] = [fields[0], 0, 5]; left.values[1] = [fields[1], 1, 6];
        let mut right = empty_node(); right.count = 2;
        right.keys[0] = keys[3].pack(); right.keys[1] = keys[4].pack();
        right.values[0] = [fields[3], 3, 8]; right.values[1] = [fields[4], 4, 9];
        let mut root = empty_node(); root.leaf = false; root.count = 1;
        root.keys[0] = keys[2].pack(); root.values[0] = [fields[2], 2, 7];
        root.children[0] = Block(1); root.children[1] = Block(2);
        let mut outside = empty_node(); outside.count = 1;
        outside.keys[0][0] = 219; outside.values[0] = [71, 72, 73];
        let mut target = empty_node(); target.count = 2;
        target.keys[0] = keys[0].pack(); target.keys[1] = keys[1].pack();
        target.values[0] = [fields[0], 0, added]; target.values[1] = [fields[1], 1, added];
        image.nodes = [Some(left), Some(right), Some(root), Some(outside), Some(target), None];
        image.source = [Some(left), Some(right), Some(root)];
        image.protected = [true; 3]; image.kinds = [true, true, true, false, false, false];
        image.source_reads = [1, 0, 1]; image.consumed = [3, 0, 0];
        image.retired[5] = 1; image.retired[6] = 1; image.fresh = 5;
        root.origin = 3; root.source = true; left.origin = 1; left.source = true;
        (Block(5), Block(4), Frame {block: Block(3), node: root, next: 1},
            Frame {block: Block(1), node: left, next: 2})
    });
    let mut source = Drain::<u8, Old> { frames: std::vec::Vec::new(), remaining: 3, types: PhantomData };
    source.frames.push(root_frame); source.frames.push(left_frame);
    (first_child, neighbor, source)
}

// Shared by the mapper check and the builder attempt. The mapper belongs
// to this fixture, while Drain::next comes directly from the SDK.
fn map_value(old: Old, added: u8, converted: &mut [u8; 5]) -> New<1000> {
    if old.moved == 2 {
        let mut scratch = empty_node(); scratch.count = 1;
        scratch.keys[0] = old.scalar.pack(); scratch.values[0] = [added; 3];
        let reused = must(with_storage(|s| s.allocate(scratch)));
        let actual = must(with_storage(|s| s.read(reused)));
        crate::claims::mapper_reuses_finished_source(reused.0 == 1 && actual.keys[0][0] == old.scalar && actual.values[0][0] == added);
        must(with_storage(|s| s.deallocate(reused)));
        inspect(|image| image.mapper_allocations += 1);
    }
    converted[old.moved as usize] += 1;
    must(with_storage(|s| s.retire_edge(old.retired)));
    New::<1000> { scalar: old.scalar, moved: old.moved, added }
}

// Keep the mapper out of the release harness's call graph. Both harnesses
// take the same step, and the mapper continues with the very same image.
fn take_separator(source: &mut Drain<u8, Old>, expected: u8) -> (Old, bool) {
    let (key, old) = source.next().unwrap();
    crate::claims::drain_separator(key == KEYS[2] && old.scalar == expected
        && old.moved == 2 && old.retired == 7);
    crate::claims::root_keeps_unread_child(source.remaining == 2 && source.frames.len() == 1
        && source.frames[0].block == Block(3) && source.frames[0].next == 2
        && source.frames[0].node.children[1] == Block(2));
    let released = inspect(|image| {
        source_frame(image);
        crate::claims::drain_read_partition(image.source_reads == [1, 0, 1]
            && image.consumed == [3, 0, 1] && image.protected == [false, true, true]);
        image.source_releases == [1, 0, 0] && image.nodes[0].is_none()
            && image.freed == 1 && image.returned_len == 1 && image.returned[0] == 0
    });
    (old, released)
}

fn source_release_at_separator(fields: [u8; 5], added: u8) -> bool {
    let _image_owner = owning_image();
    let (_, _, mut source) = completed_child(fields, added);
    take_separator(&mut source, fields[2]).1
}

fn source_release_then_map(fields: [u8; 5], added: u8) -> bool {
    let _image_owner = owning_image();
    let (first_child, _, mut source) = completed_child(fields, added);
    let (old, released) = take_separator(&mut source, fields[2]);
    let mut converted = [1u8, 1, 0, 0, 0];
    let new = map_value(old, added, &mut converted);
    crate::claims::separator_is_exact(new.scalar == fields[2] && new.moved == 2 && new.added == added);
    let keys = KEYS;
    let left = must(with_storage(|s| s.read(first_child)));
    crate::claims::child_sequence_is_exact(left.leaf && left.count == 2 && left.keys[0][0] == keys[0] && left.keys[1][0] == keys[1]
        && left.values[0] == [fields[0], 0, added] && left.values[1] == [fields[1], 1, added]);
    inspect(|image| {
        crate::claims::source_partition_is_exact(released && image.source_releases == [1, 0, 0]
            && image.source_reads == [1, 0, 1] && image.protected == [false, true, true]
            && image.mapper_allocations == 1 && image.returned_len == 1 && image.returned[0] == 0
            && image.nodes[0].is_none());
        for i in 0..5 {
            crate::claims::conversion_partition_is_exact(converted[i] == u8::from(i < 3) && image.retired[i] == 0
                && image.retired[i + 5] == u8::from(i < 3));
        }
        image.reused_source == 1
    })
}

fn source_release_and_effectful_reuse(fields: [u8; 5], added: u8, outside_bytes: [u8; 16]) -> bool {
    let _image_owner = owning_image();
    let keys = KEYS;
    let (first_child, neighbor, mut source) = completed_child(fields, added);
    let independent = Box::new(outside_bytes);
    let count = 5;
    model_node_fit(2 <= Map::<u8, New<1000>>::CAPACITY);
    let height = height(Map::<u8, New<1000>>::CAPACITY + 1, count);
    let root = true;
    let mut converted = [1u8, 1, 0, 0, 0];
    let mut convert = |old: Old| map_value(old, added, &mut converted);
    let mut next = || { VALUES_CALLBACK };
    let mut node = Node::<u8, New<1000>>::leaf();
    node.children.push(first_child);
    DISTRIBUTION_STMT
    let mut iterator = sizes.into_iter().enumerate();
    let (_first_index, _first_size) = iterator.next().unwrap();
    let (index, size) = iterator.next().unwrap();
    SEPARATOR_PREFIX
    // No second child is built and no parent node is installed by this cut.
    drop(next); drop(convert);
    crate::claims::cursor_is_exact_runtime_prefix(height == 1 && count == 5 && index == 1 && size == 2 && source.remaining == 2
        && source.frames.len() == 1 && node.children.len() == 1 && node.entries.len() == 1);
    crate::claims::root_keeps_unread_child(source.frames[0].block.0 == 3 && source.frames[0].next == 2);
    let separator = &node.entries[0];
    crate::claims::separator_is_exact(separator.0 == keys[2] && separator.1.scalar == fields[2]
        && separator.1.moved == 2 && separator.1.added == added);
    let left = must(with_storage(|s| s.read(node.children[0])));
    crate::claims::child_sequence_is_exact(left.leaf && left.count == 2 && left.keys[0][0] == keys[0] && left.keys[1][0] == keys[1]
        && left.values[0] == [fields[0], 0, added] && left.values[1] == [fields[1], 1, added]);
    let reused = inspect(|image| {
        crate::claims::source_partition_is_exact(image.source_releases == [1, 0, 0] && image.source_reads == [1, 0, 1]
            && !image.protected[0] && image.protected[1] && image.protected[2]
            && image.mapper_allocations == 1);
        for i in 0..5 {
            crate::claims::conversion_partition_is_exact(converted[i] == u8::from(i < 3) && image.retired[i] == 0
                && image.retired[i + 5] == u8::from(i < 3));
        }
        source_frame(image);
        image.reused_source != 0
    });
    let after = must(with_storage(|s| s.read(neighbor)));
    let p = inspect(|image| image.probe);
    let row = (p[1] % 5) as usize; let byte = (p[2] % 3) as usize; let child = (p[3] % 4) as usize;
    crate::claims::exterior_frame_preserved(after.count == 1 && after.leaf
        && after.keys[row][byte] == if row == 0 && byte == 0 { 219 } else { 0 }
        && after.values[row][byte] == if row == 0 { [71, 72, 73][byte] } else { 0 }
        && after.children[child].is_null()
        && independent[(p[4] % 16) as usize] == outside_bytes[(p[4] % 16) as usize]);
    reused
}
