//! Representation screen. Same balanced search tree for Cell/arena/heap;
//! NativeMap is an explicit different-index alternative, not the same algorithm.
//! All construction, verification and final disposal are timed separately and summed.
use cdk_rsx_collections::retained::{Map, NativeMap};
use cdk_rsx_store::{
    MemoryContract, Native, Persistent, Store, VecMemory,
    module::Module,
    retained::{Cell, dynamic::ByteSlot},
};
use std::{mem::offset_of, rc::Rc, time::Instant};
use tracing_arena_experiment::{
    arena::{Arena, ArenaValue, ObjectId},
    gc::{Collector, Phase},
    trace::TypeDescriptor,
};

const MAX_BODY: usize = 2_000_000;
const WORDS: usize = 128;

#[derive(Clone, Copy, Native)]
struct StoredHead {
    key: u64,
    counter: u64,
    left: u64,
    right: u64,
    body: ByteSlot<MAX_BODY, false>,
    words: [u64; WORDS],
}
#[derive(Clone, Copy, Persistent)]
enum StoredIndex {
    Cells(Map<u64, Cell<StoredHead>>),
    Native(NativeMap<u64, StoredHead>),
}
#[derive(Persistent)]
struct StoredRoot {
    index: StoredIndex,
}
impl MemoryContract for StoredRoot {
    const VERSION: u32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DirectHead {
    key: u64,
    counter: u64,
    left: ObjectId,
    right: ObjectId,
    body: ObjectId,
    words: [u64; WORDS],
}
// SAFETY: fully initialized eight-byte fields, no padding/Drop/allocator pointers.
// The static trace table lists exactly the three ObjectId fields. Tree code
// publishes only links obtained from its admitted module's checked handles.
unsafe impl ArenaValue for DirectHead {
    const TYPE_ID: u32 = 0;
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<Self>().write(self) }
    }
}
static TYPES: &[TypeDescriptor] = &[
    TypeDescriptor::record(
        "head",
        size_of::<DirectHead>() as u64,
        8,
        &[
            offset_of!(DirectHead, left) as u32,
            offset_of!(DirectHead, right) as u32,
            offset_of!(DirectHead, body) as u32,
        ],
    ),
    TypeDescriptor::leaf("immutable body", None, 8),
];

struct HeapHead {
    key: u64,
    counter: u64,
    left: u64,
    right: u64,
    body: Option<Rc<[u8]>>,
    words: [u64; WORDS],
}

// Keys are 0..count. A zero link is absent; other links are key+1.
fn children(count: usize, key: usize) -> (u64, u64) {
    let (mut low, mut high) = (0, count);
    loop {
        let middle = (low + high) / 2;
        if key == middle {
            return (
                if low < middle {
                    ((low + middle) / 2 + 1) as u64
                } else {
                    0
                },
                if middle + 1 < high {
                    ((middle + 1 + high) / 2 + 1) as u64
                } else {
                    0
                },
            );
        }
        if key < middle {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
}
fn target(count: usize, pass: usize, ordinal: usize) -> usize {
    (ordinal * 73 + pass * 13) % count
}
fn replacing(pass: usize, interval: usize) -> bool {
    interval != 0 && (pass + 1) % interval == 0
}
fn value_byte(key: usize, pass: usize) -> u8 {
    (key ^ pass) as u8
}
fn expected_byte(key: usize, steps: usize, interval: usize) -> u8 {
    if interval == 0 || steps < interval {
        17
    } else {
        value_byte(key, steps / interval * interval - 1)
    }
}
fn verify_body(bytes: &[u8], len: usize, value: u8) -> u64 {
    assert_eq!(bytes.len(), len);
    assert!(bytes.iter().all(|&n| n == value));
    bytes.iter().map(|&n| u64::from(n)).sum()
}

fn store_run(native: bool, count: usize, steps: usize, body_len: usize, interval: usize) {
    let _total = Instant::now();
    let setup = Instant::now();
    let mut store = Store::format(VecMemory::new()).unwrap();
    let root = Module::create(&mut store, |w| {
        Ok(StoredRoot {
            index: if native {
                StoredIndex::Native(NativeMap::new(w)?)
            } else {
                StoredIndex::Cells(Map::new(w)?)
            },
        })
    })
    .unwrap();
    let baseline_live = store.stats().unwrap().live_resources;
    let mut handles = Vec::new();
    root.update(&mut store, |w, s| {
        let body = ByteSlot::from_bytes(&vec![17; body_len], w)?;
        for key in 0..count {
            let (left, right) = children(count, key);
            let head = StoredHead {
                key: key as u64,
                counter: 0,
                left,
                right,
                body,
                words: [key as u64; WORDS],
            };
            match s.index {
                StoredIndex::Cells(index) => {
                    let cell = Cell::new(w, head)?;
                    index.put(w, key as u64 + 1, cell)?;
                    handles.push(cell);
                }
                StoredIndex::Native(index) => index.put(w, key as u64 + 1, head)?,
            }
        }
        Ok(())
    })
    .unwrap();
    let setup_ns = setup.elapsed().as_nanos();
    let work = Instant::now();
    let mut comparisons = 0u64;
    let mut reclaim_units = 0usize;
    for pass in 0..steps {
        for ordinal in 0..count {
            let key = target(count, pass, ordinal);
            let replace = replacing(pass, interval);
            let bytes = replace.then(|| vec![value_byte(key, pass); body_len]);
            root.update(&mut store, |w, s| {
                let (mut head, id) = match s.index {
                    StoredIndex::Native(index) => {
                        (index.get(w, &(key as u64 + 1))?.unwrap(), key as u64 + 1)
                    }
                    StoredIndex::Cells(_) => {
                        let mut id = count as u64 / 2 + 1;
                        loop {
                            let node = handles[id as usize - 1].get(w)?;
                            comparisons += 1;
                            if node.key == key as u64 {
                                break (node, id);
                            }
                            id = if (key as u64) < node.key {
                                node.left
                            } else {
                                node.right
                            };
                            assert_ne!(id, 0);
                        }
                    }
                };
                assert_eq!(head.key, key as u64);
                head.counter += 1;
                if let Some(bytes) = &bytes {
                    head.body = ByteSlot::from_bytes(bytes, w)?;
                }
                match s.index {
                    StoredIndex::Native(index) => {
                        assert!(index.replace(w, id, head)?);
                    }
                    StoredIndex::Cells(_) => handles[id as usize - 1].set(w, head)?,
                }
                Ok(())
            })
            .unwrap();
            if replace {
                reclaim_units += store.reclaim(root.owner(), 8).unwrap().work_units;
            }
        }
    }
    let work_ns = work.elapsed().as_nanos();
    let verify = Instant::now();
    let checksum = root
        .read(&store, |r, s| {
            let mut checksum = 0;
            for key in 0..count {
                let head = match s.index {
                    StoredIndex::Native(index) => index.get(r, &(key as u64 + 1))?.unwrap(),
                    StoredIndex::Cells(_) => handles[key].get(r)?,
                };
                assert_eq!(head.counter, steps as u64);
                assert_eq!(head.words, [key as u64; WORDS]);
                let bytes = head.body.to_bytes(r)?;
                checksum += verify_body(&bytes, body_len, expected_byte(key, steps, interval));
                checksum += head.counter + head.words.iter().sum::<u64>();
            }
            Ok(checksum)
        })
        .unwrap();
    let verify_ns = verify.elapsed().as_nanos();
    let retained = store.stats().unwrap();
    let cleanup = Instant::now();
    root.update(&mut store, |w, s| {
        s.index = if native {
            StoredIndex::Native(NativeMap::new(w)?)
        } else {
            StoredIndex::Cells(Map::new(w)?)
        };
        Ok(())
    })
    .unwrap();
    loop {
        let progress = store.reclaim(root.owner(), 8).unwrap();
        assert!(progress.work_units <= 8);
        reclaim_units += progress.work_units;
        if !progress.pending {
            break;
        }
    }
    let final_stats = store.stats().unwrap();
    assert_eq!(final_stats.live_resources, baseline_live);
    assert_eq!(final_stats.retired_resources, 0);
    let cleanup_ns = cleanup.elapsed().as_nanos();
    println!(
        "{{\"model\":\"{}\",\"count\":{},\"steps\":{},\"body_bytes\":{},\"replace_every\":{},\"queries\":{},\"tree_comparisons\":{},\"checksum\":{},\"head_bytes\":{},\"setup_ns\":{},\"work_ns\":{},\"verify_ns\":{},\"cleanup_ns\":{},\"total_ns\":{},\"reclaim_units\":{},\"retained_resources\":{},\"allocated_bytes_after_work\":{},\"physical_bytes_after_work\":{},\"final_live_resources\":{},\"baseline_live_resources\":{},\"final_allocated_bytes\":{},\"final_physical_bytes\":{}}}",
        if native {
            "store-native-map"
        } else {
            "store-cell-tree"
        },
        count,
        steps,
        body_len,
        interval,
        count * steps,
        comparisons,
        checksum,
        size_of::<<StoredHead as Native>::Slot>(),
        setup_ns,
        work_ns,
        verify_ns,
        cleanup_ns,
        setup_ns + work_ns + verify_ns + cleanup_ns,
        reclaim_units,
        retained.live_resources,
        retained.allocated_bytes,
        retained.physical_bytes,
        final_stats.live_resources,
        baseline_live,
        final_stats.allocated_bytes,
        final_stats.physical_bytes
    );
}

fn arena_run(count: usize, steps: usize, body_len: usize, interval: usize) {
    let _total = Instant::now();
    let setup = Instant::now();
    let mut arena = Arena::new(TYPES).unwrap();
    let module = arena.new_module().unwrap();
    let root = arena
        .command(module, |f| {
            let body = if body_len == 0 {
                ObjectId::NULL
            } else {
                let value = f.allocate_blob(1, &vec![17; body_len])?;
                f.link(value)?
            };
            let mut handles = Vec::new();
            for key in 0..count {
                // SAFETY: only a checked same-module body and null child links.
                handles.push(unsafe {
                    f.allocate(DirectHead {
                        key: key as u64,
                        counter: 0,
                        left: ObjectId::NULL,
                        right: ObjectId::NULL,
                        body,
                        words: [key as u64; WORDS],
                    })?
                });
            }
            for key in 0..count {
                let (left, right) = children(count, key);
                let left = if left == 0 {
                    ObjectId::NULL
                } else {
                    f.link(handles[left as usize - 1])?
                };
                let right = if right == 0 {
                    ObjectId::NULL
                } else {
                    f.link(handles[right as usize - 1])?
                };
                // SAFETY: both new children were checked under this module, no other links change.
                unsafe {
                    f.edit(handles[key], |v| {
                        v.left = left;
                        v.right = right;
                    })?;
                }
            }
            f.add_root(handles[count / 2])
        })
        .unwrap();
    let setup_ns = setup.elapsed().as_nanos();
    let work = Instant::now();
    let mut gc = Collector::new();
    gc.start(&mut arena).unwrap();
    let mut comparisons = 0u64;
    let mut last_cycle_allocations = arena.allocation_count();
    for pass in 0..steps {
        for ordinal in 0..count {
            let key = target(count, pass, ordinal);
            let replace = replacing(pass, interval);
            let bytes = replace.then(|| vec![value_byte(key, pass); body_len]);
            arena
                .command(module, |f| {
                    let mut node = f.root(root)?.unwrap();
                    loop {
                        let (value, left, right) = f.with(node, |v| (v.key, v.left, v.right))?;
                        comparisons += 1;
                        if value == key as u64 {
                            break;
                        }
                        node = f.resolve(if (key as u64) < value { left } else { right })?;
                    }
                    let body = if let Some(bytes) = &bytes {
                        if bytes.is_empty() {
                            Some(ObjectId::NULL)
                        } else {
                            let body = f.allocate_blob(1, bytes)?;
                            Some(f.link(body)?)
                        }
                    } else {
                        None
                    };
                    // SAFETY: scalar change plus an optional checked same-module leaf link.
                    unsafe {
                        f.edit(node, |v| {
                            v.counter += 1;
                            if let Some(body) = body {
                                v.body = body;
                            }
                        })?;
                    }
                    Ok(())
                })
                .unwrap();
            if gc.phase() == Phase::Idle
                && arena.allocation_count() - last_cycle_allocations >= count.max(64) as u64
            {
                gc.start(&mut arena).unwrap();
                last_cycle_allocations = arena.allocation_count();
            }
            if gc.phase() != Phase::Idle {
                assert!(gc.step(&mut arena, 8).unwrap().work_units <= 8);
            }
        }
    }
    let work_ns = work.elapsed().as_nanos();
    let verify = Instant::now();
    let checksum = arena
        .command(module, |f| {
            let mut checksum = 0;
            for key in 0..count {
                let mut node = f.root(root)?.unwrap();
                loop {
                    let (value, left, right) = f.with(node, |v| (v.key, v.left, v.right))?;
                    if value == key as u64 {
                        break;
                    }
                    node = f.resolve(if (key as u64) < value { left } else { right })?;
                }
                let (counter, body, words_sum) = f.with(node, |v| {
                    assert_eq!(v.counter, steps as u64);
                    assert_eq!(v.words, [key as u64; WORDS]);
                    (v.counter, v.body, v.words.iter().sum::<u64>())
                })?;
                let body_sum = if body_len == 0 {
                    assert!(body.is_null());
                    0
                } else {
                    let body = f.resolve_blob(body)?;
                    f.with_blob(body, |v| {
                        verify_body(v, body_len, expected_byte(key, steps, interval))
                    })?
                };
                checksum += counter + words_sum + body_sum;
            }
            Ok(checksum)
        })
        .unwrap();
    let verify_ns = verify.elapsed().as_nanos();
    let retained = arena.stats();
    let cleanup = Instant::now();
    arena.command(module, |f| f.set_root(root, None)).unwrap();
    // A current major may already have marked floating garbage. Charge it and
    // another major until the same empty object graph is actually reached.
    while arena.live_object_count() != 0 {
        gc.complete(&mut arena, 8).unwrap();
    }
    let cleanup_ns = cleanup.elapsed().as_nanos();
    let final_stats = arena.stats();
    println!(
        "{{\"model\":\"arena-tree\",\"count\":{},\"steps\":{},\"body_bytes\":{},\"replace_every\":{},\"queries\":{},\"tree_comparisons\":{},\"checksum\":{},\"head_bytes\":{},\"setup_ns\":{},\"work_ns\":{},\"verify_ns\":{},\"cleanup_ns\":{},\"total_ns\":{},\"gc_work_units\":{},\"gc_references\":{},\"gc_cycles\":{},\"gc_rescans\":{},\"retained_objects\":{},\"live_payload_bytes_after_work\":{},\"header_reserved_bytes\":{},\"metadata_reserved_bytes\":{},\"backing_bytes\":{},\"total_reserved_bytes\":{},\"final_live_objects\":{}}}",
        count,
        steps,
        body_len,
        interval,
        count * steps,
        comparisons,
        checksum,
        size_of::<DirectHead>(),
        setup_ns,
        work_ns,
        verify_ns,
        cleanup_ns,
        setup_ns + work_ns + verify_ns + cleanup_ns,
        gc.counters.work_units,
        gc.counters.references_read,
        gc.counters.cycles,
        gc.counters.rescans,
        retained.live_objects,
        retained.live_payload_bytes,
        final_stats.header_reserved_bytes,
        final_stats.metadata_reserved_bytes,
        final_stats.backing_bytes,
        final_stats.total_reserved_bytes,
        final_stats.live_objects
    );
}

fn heap_run(count: usize, steps: usize, body_len: usize, interval: usize) {
    let _total = Instant::now();
    let setup = Instant::now();
    let body: Option<Rc<[u8]>> = (body_len != 0).then(|| Rc::from(vec![17; body_len]));
    let mut nodes: Vec<Box<HeapHead>> = (0..count)
        .map(|key| {
            let (left, right) = children(count, key);
            Box::new(HeapHead {
                key: key as u64,
                counter: 0,
                left,
                right,
                body: body.clone(),
                words: [key as u64; WORDS],
            })
        })
        .collect();
    drop(body);
    let setup_ns = setup.elapsed().as_nanos();
    let work = Instant::now();
    let mut comparisons = 0u64;
    for pass in 0..steps {
        for ordinal in 0..count {
            let key = target(count, pass, ordinal);
            let mut id = count as u64 / 2 + 1;
            loop {
                let node = &nodes[id as usize - 1];
                comparisons += 1;
                if node.key == key as u64 {
                    break;
                }
                id = if (key as u64) < node.key {
                    node.left
                } else {
                    node.right
                };
                assert_ne!(id, 0);
            }
            let node = &mut nodes[id as usize - 1];
            node.counter += 1;
            if replacing(pass, interval) {
                let bytes = vec![value_byte(key, pass); body_len];
                node.body = (!bytes.is_empty()).then(|| Rc::from(bytes.as_slice()));
            }
        }
    }
    let work_ns = work.elapsed().as_nanos();
    let verify = Instant::now();
    let mut checksum = 0;
    for (key, node) in nodes.iter().enumerate() {
        assert_eq!(node.counter, steps as u64);
        assert_eq!(node.words, [key as u64; WORDS]);
        checksum += node.counter + node.words.iter().sum::<u64>();
        checksum += verify_body(
            node.body.as_deref().unwrap_or(&[]),
            body_len,
            expected_byte(key, steps, interval),
        );
    }
    let verify_ns = verify.elapsed().as_nanos();
    let cleanup = Instant::now();
    nodes.clear();
    let cleanup_ns = cleanup.elapsed().as_nanos();
    println!(
        "{{\"model\":\"heap-tree\",\"count\":{},\"steps\":{},\"body_bytes\":{},\"replace_every\":{},\"queries\":{},\"tree_comparisons\":{},\"checksum\":{},\"head_bytes\":{},\"setup_ns\":{},\"work_ns\":{},\"verify_ns\":{},\"cleanup_ns\":{},\"total_ns\":{},\"final_live_objects\":0}}",
        count,
        steps,
        body_len,
        interval,
        count * steps,
        comparisons,
        checksum,
        size_of::<HeapHead>(),
        setup_ns,
        work_ns,
        verify_ns,
        cleanup_ns,
        setup_ns + work_ns + verify_ns + cleanup_ns
    );
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let model = args.first().map(String::as_str).unwrap_or("arena");
    let count: usize = args.get(1).map(|x| x.parse().unwrap()).unwrap_or(128);
    let steps = args.get(2).map(|x| x.parse().unwrap()).unwrap_or(64);
    let body_len = args.get(3).map(|x| x.parse().unwrap()).unwrap_or(198);
    let interval = args.get(4).map(|x| x.parse().unwrap()).unwrap_or(0);
    assert!(count.is_power_of_two() && count <= 1024 && steps > 0 && body_len <= MAX_BODY);
    match model {
        "arena" => arena_run(count, steps, body_len, interval),
        "heap" => heap_run(count, steps, body_len, interval),
        "cells" => store_run(false, count, steps, body_len, interval),
        "native-map" => store_run(true, count, steps, body_len, interval),
        _ => panic!("model must be arena/heap/cells/native-map"),
    }
}
