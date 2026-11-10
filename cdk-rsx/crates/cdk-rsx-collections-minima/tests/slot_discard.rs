mod indexed_support;
use cdk_rsx_collections_minima::{Error, Fixed, SlotArena, SlotId};
use indexed_support::storage;
use std::cell::Cell;

thread_local! { static DECODES: Cell<usize> = const { Cell::new(0) }; }

#[derive(Clone, Debug, PartialEq, Eq)]
struct Value([u8; 256]);
impl Fixed for Value {
    const WIDTH: usize = 256;
    const CONTRACT: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.0);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_collections_minima::Result<Self> {
        DECODES.set(DECODES.get() + 1);
        Ok(Self(bytes.try_into().map_err(|_| Error::Bounds)?))
    }
}

#[test]
fn discard_reads_and_writes_only_header_without_decoding() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<Value>::new(&mut storage).unwrap();
    let ids: Vec<_> = (0..34)
        .map(|n| {
            slots
                .allocate(&mut storage, &Value([n; 256]), &mut workspace)
                .unwrap()
        })
        .collect();
    counter.reset();
    DECODES.set(0);
    assert!(slots.remove_discard(&mut storage, ids[16]).unwrap());
    counter.counts().assert_span_reads(16, 1);
    counter.counts().assert_record_writes(16, 1);
    assert_eq!(DECODES.get(), 0);
    assert_eq!(slots.len(), 33);
    counter.reset();
    assert!(!slots.remove_discard(&mut storage, ids[16]).unwrap());
    counter.counts().assert_span_reads(16, 1);
    assert!(counter.counts().writes.is_empty());
    let current = slots
        .allocate(&mut storage, &Value([99; 256]), &mut workspace)
        .unwrap();
    assert_eq!(
        (current.index(), current.generation()),
        (ids[16].index(), 2)
    );
    assert!(!slots.contains(&storage, ids[16]).unwrap());
    assert!(slots.contains(&storage, current).unwrap());
    assert_eq!(DECODES.get(), 0);
    counter.reset();
    assert_eq!(
        slots.remove(&mut storage, current, &mut workspace).unwrap(),
        Some(Value([99; 256]))
    );
    counter.counts().assert_span_reads(272, 1);
    counter.counts().assert_record_writes(16, 1);
    assert_eq!(
        DECODES.get(),
        1,
        "ordinary remove remains a positive decode control"
    );
}

#[test]
fn discard_preserves_foreign_bounds_generation_and_provider_checks() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<Value>::new(&mut storage).unwrap();
    let id = slots
        .allocate(&mut storage, &Value([7; 256]), &mut workspace)
        .unwrap();
    let mut other = SlotArena::<Value>::new(&mut storage).unwrap();
    let foreign = other
        .allocate(&mut storage, &Value([8; 256]), &mut workspace)
        .unwrap();
    let outside = SlotId::new(slots.identity(), u64::MAX, 1).unwrap();
    let wrong_generation = SlotId::new(slots.identity(), id.index(), 2).unwrap();
    counter.reset();
    DECODES.set(0);
    assert!(matches!(
        slots.remove_discard(&mut storage, foreign),
        Err(Error::InvalidInput(_))
    ));
    assert!(!slots.remove_discard(&mut storage, outside).unwrap());
    assert!(counter.counts().reads.is_empty());
    assert!(
        !slots
            .remove_discard(&mut storage, wrong_generation)
            .unwrap()
    );
    counter.counts().assert_span_reads(16, 1);
    assert!(counter.counts().writes.is_empty());
    assert_eq!(slots.len(), 1);
    let (mut other_root, other_counter) = indexed_support::storage();
    other_counter.reset();
    assert!(slots.remove_discard(&mut other_root, id).is_err());
    assert!(other_counter.counts().reads.is_empty());
    assert!(other_counter.counts().writes.is_empty());
    assert_eq!(slots.len(), 1);
    assert!(slots.remove_discard(&mut storage, id).unwrap());
    let fresh = slots
        .allocate(&mut storage, &Value([9; 256]), &mut workspace)
        .unwrap();
    assert!(!slots.remove_discard(&mut storage, id).unwrap());
    assert!(slots.contains(&storage, fresh).unwrap());
    assert_eq!(DECODES.get(), 0);
}

#[test]
fn discard_preserves_scalar_free_list_order_across_node_boundaries() {
    let (mut storage, _) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut old = SlotArena::<u64>::new(&mut storage).unwrap();
    let mut discard = SlotArena::<u64>::new(&mut storage).unwrap();
    let values: Vec<_> = (0..400).collect();
    let old_ids = old
        .allocate_from_slice(&mut storage, &values, &mut workspace)
        .unwrap();
    let discard_ids = discard
        .allocate_from_slice(&mut storage, &values, &mut workspace)
        .unwrap();
    for index in [17, 200, 169, 168, 399, 0] {
        assert_eq!(
            old.remove(&mut storage, old_ids[index], &mut workspace)
                .unwrap(),
            Some(index as u64)
        );
        assert!(
            discard
                .remove_discard(&mut storage, discard_ids[index])
                .unwrap()
        );
    }
    for value in 90..100 {
        let a = old.allocate(&mut storage, &value, &mut workspace).unwrap();
        let b = discard
            .allocate(&mut storage, &value, &mut workspace)
            .unwrap();
        assert_eq!((a.index(), a.generation()), (b.index(), b.generation()));
        assert_eq!(
            discard.get(&storage, b, &mut workspace).unwrap(),
            Some(value)
        );
    }
    assert_eq!(
        (old.len(), old.high_water()),
        (discard.len(), discard.high_water())
    );
}
