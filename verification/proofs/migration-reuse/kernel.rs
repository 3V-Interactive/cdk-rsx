// Exact critical source/separator transition from a constructed valid boundary.
// The first target child and the consumed source-left rows are initial facts;
// this cut does not claim to derive them from the whole runtime prefix.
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
    // Construct the completed-child boundary. This is an explicit lower
    // state instance, not an invocation of the earlier child builder.
    let mut first_child = Node::<u8, New<1000>>::leaf();
    first_child.entries.push((keys[0], New { scalar: fields[0], moved: 0, added }));
    first_child.entries.push((keys[1], New { scalar: fields[1], moved: 1, added }));
    let first_child = must(with_storage(|s| Map::allocate_node(s, &first_child)));
    let count = input.len;
    let mut source = Drain::new(input);
    source.frames.last_mut().unwrap().next = 1;
    source.push(Block(1));
    source.frames.last_mut().unwrap().next = 2;
    source.remaining = 3;
    inspect(|image| { image.consumed[0] = 3; image.retired[5] = 1; image.retired[6] = 1; });
    let height = height(Map::<u8, New<1000>>::CAPACITY + 1, count);
    let root = true;
    let mut converted = [1u8, 1, 0, 0, 0];
    let mut convert = |old: Old| {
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
    };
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
    let left: Map<u8, New<1000>> = Map { root: node.children[0], len: 2, marker: PhantomData };
    let rows = map::rows(&left);
    crate::claims::child_sequence_is_exact(rows.len() == 2 && rows[0].0 == keys[0] && rows[1].0 == keys[1]
        && rows[0].1.scalar == fields[0] && rows[1].1.scalar == fields[1]
        && rows[0].1.moved == 0 && rows[1].1.moved == 1
        && rows[0].1.added == added && rows[1].1.added == added);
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
    crate::claims::exterior_frame_preserved(after.count == outside.count && after.leaf == outside.leaf
        && after.keys[row][byte] == outside.keys[row][byte]
        && after.values[row][byte] == outside.values[row][byte]
        && after.children[child].0 == outside.children[child].0
        && independent[(p[4] % 16) as usize] == outside_bytes[(p[4] % 16) as usize]);
    reused
}
