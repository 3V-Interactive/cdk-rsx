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
fn presence_reads_only_headers_without_decoding_values() {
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
    for id in &ids {
        assert!(slots.contains(&storage, *id).unwrap());
    }
    counter.counts().assert_span_reads(16, ids.len());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(DECODES.get(), 0);
    counter.reset();
    assert_eq!(
        slots.get(&storage, ids[16], &mut workspace).unwrap(),
        Some(Value([16; 256]))
    );
    counter.counts().assert_span_reads(272, 1);
    assert_eq!(
        DECODES.get(),
        1,
        "ordinary get is the positive decode control"
    );
}

#[test]
fn presence_preserves_stale_generation_foreign_owner_and_bounds_checks() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<Value>::new(&mut storage).unwrap();
    let old = slots
        .allocate(&mut storage, &Value([7; 256]), &mut workspace)
        .unwrap();
    slots.remove(&mut storage, old, &mut workspace).unwrap();
    counter.reset();
    DECODES.set(0);
    assert!(!slots.contains(&storage, old).unwrap());
    counter.counts().assert_span_reads(16, 1);
    let current = slots
        .allocate(&mut storage, &Value([8; 256]), &mut workspace)
        .unwrap();
    assert_eq!(old.index(), current.index());
    assert_ne!(old.generation(), current.generation());
    counter.reset();
    assert!(!slots.contains(&storage, old).unwrap());
    assert!(slots.contains(&storage, current).unwrap());
    counter.counts().assert_span_reads(16, 2);
    assert_eq!(DECODES.get(), 0);

    let mut other = SlotArena::<Value>::new(&mut storage).unwrap();
    let foreign = other
        .allocate(&mut storage, &Value([9; 256]), &mut workspace)
        .unwrap();
    let outside = SlotId::new(slots.identity(), u64::MAX, 1).unwrap();
    counter.reset();
    assert!(matches!(
        slots.contains(&storage, foreign),
        Err(Error::InvalidInput(_))
    ));
    assert!(!slots.contains(&storage, outside).unwrap());
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());

    let retired = current;
    slots.retire(&mut storage).unwrap();
    let mut replacement = SlotArena::<Value>::new(&mut storage).unwrap();
    let next = replacement
        .allocate(&mut storage, &Value([10; 256]), &mut workspace)
        .unwrap();
    counter.reset();
    assert!(matches!(
        replacement.contains(&storage, retired),
        Err(Error::InvalidInput(_))
    ));
    assert!(counter.counts().reads.is_empty());
    assert!(replacement.contains(&storage, next).unwrap());
    assert_eq!(DECODES.get(), 0);
}

#[test]
fn presence_rejects_another_physical_root_before_reading_payload() {
    let (mut storage, _) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<Value>::new(&mut storage).unwrap();
    let id = slots
        .allocate(&mut storage, &Value([7; 256]), &mut workspace)
        .unwrap();
    let (other, counter) = indexed_support::storage();
    counter.reset();
    assert!(slots.contains(&other, id).is_err());
    assert!(counter.counts().reads.is_empty());
    assert_eq!(DECODES.get(), 0);
}
