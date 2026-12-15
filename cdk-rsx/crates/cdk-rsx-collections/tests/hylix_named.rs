use cdk_rsx_collections::hylix::{Blob, Map, OwnedRecord, Queue, Shared, ownership, transform};
include!("support_hylix/counting.rs");

#[test]
fn recursive_records_round_trip_and_retire_their_complete_tree() {
    use cdk_rsx_collections::hylix::{Codec, HylixValue, retire};

    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Tree {
        label: Blob,
        children: Map<u64, Tree>,
    }

    #[derive(Codec, HylixValue)]
    enum Branch<T: HylixValue> {
        Leaf(T),
        Fork(Map<u64, Self>),
    }

    let mut storage = Counted::fresh();
    let saved = using(&mut storage, || {
        let mut tree = Tree {
            label: Blob::from_slice(b"parent"),
            children: Map::new(),
        };
        tree.children.insert(
            10,
            Tree {
                label: Blob::from_slice(b"child"),
                children: Map::new(),
            },
        );
        let mut branches = Map::new();
        branches.insert(1, Branch::Leaf(tree));
        Ok(encode(&Branch::Fork(branches)))
    })
    .unwrap();
    storage.snapshot();
    let root: Branch<Tree> = decode(&saved).unwrap();
    using_read(&storage, || {
        let Branch::Fork(branches) = &root else {
            panic!()
        };
        let leaf = branches.get(&1).unwrap();
        let Branch::Leaf(tree) = &*leaf else { panic!() };
        assert_eq!(tree.label.to_transient(), b"parent");
        assert_eq!(Tree::FIELDS.children.offset(), Blob::SIZE);
        let child = Tree::FIELDS.children.get(tree).get(&10).unwrap();
        assert_eq!(child.label.to_transient(), b"child");
        assert!(child.children.is_empty());
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        retire(root);
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

mod owner {
    use super::*;

    pub(super) mod v1 {
        use super::*;
        #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
        pub(crate) struct Row {
            pub(super) count: u64,
            pub(super) child: Shared<Blob>,
            pub(super) obsolete: Blob,
        }
    }
    pub(super) mod v2 {
        use super::*;
        #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
        pub(crate) struct Row {
            pub(super) count: u64,
            pub(super) child: Shared<Blob>,
            pub(super) added: bool,
        }
    }
    pub(super) fn populated(
        storage: &mut Counted,
        rows: u64,
    ) -> (Map<u64, v1::Row>, Queue<Shared<Blob>>) {
        let mut source = Map::new();
        let mut pending = Queue::new();
        using(storage, || {
            ownership::scope(|o| {
                for key in 0..rows {
                    let child = o.blob(&key.to_le_bytes()).shared();
                    o.push_back(&mut pending, o.share(&child));
                    let row = v1::Row::from_owned_fields(
                        o,
                        v1::RowFields {
                            count: o.plain(key),
                            child,
                            obsolete: o.blob(b"obsolete field"),
                        },
                    );
                    o.insert(&mut source, o.plain(key), row);
                }
            });
            Ok(())
        })
        .unwrap();
        (source, pending)
    }
    pub(super) fn convert<'s>(
        o: &'s ownership::Owners,
        row: ownership::Owned<'s, v1::Row>,
    ) -> ownership::Owned<'s, v2::Row> {
        let v1::RowFields {
            count,
            child,
            obsolete,
        } = v1::Row::split_owned(row);
        drop(obsolete);
        v2::Row::from_owned_fields(
            o,
            v2::RowFields {
                count: o.plain(count.into_plain() + 1),
                child,
                added: o.plain(true),
            },
        )
    }
    pub(super) fn assert_target(
        storage: &Counted,
        target: &Map<u64, v2::Row>,
        rows: u64,
        identity: &[u8],
    ) {
        using_read(storage, || {
            assert_eq!(target.len(), rows as usize);
            for (key, row) in target.iter() {
                assert_eq!(row.count, *key + 1);
                assert!(row.added);
                assert_eq!(row.child.strong_count(), 2);
                assert_eq!(row.child.read().to_transient(), key.to_le_bytes());
            }
            assert_eq!(encode(&target.get(&37).unwrap().child), identity);
            Ok(())
        })
        .unwrap();
    }
    pub(super) fn payload_identity(
        storage: &Counted,
        source: &Map<u64, v1::Row>,
    ) -> std::vec::Vec<u8> {
        using_read(storage, || Ok(encode(&source.get(&37).unwrap().child))).unwrap()
    }
    pub(super) fn assert_source(storage: &Counted, source: &Map<u64, v1::Row>, rows: u64) {
        using_read(storage, || {
            assert_eq!(source.len(), rows as usize);
            for (key, row) in source.iter() {
                assert_eq!(row.count, *key);
                assert_eq!(row.child.strong_count(), 2);
                assert_eq!(row.obsolete.to_transient(), b"obsolete field");
            }
            Ok(())
        })
        .unwrap();
    }
    pub(super) fn forget_fields(o: &ownership::Owners, source: &mut Map<u64, v1::Row>) {
        std::mem::forget(v1::Row::split_owned(o.remove(source, &1).unwrap()));
    }
    pub(super) fn roundtrip_no_io<'s>(
        o: &'s ownership::Owners,
        row: ownership::Owned<'s, v1::Row>,
        io: &Cell<Io>,
    ) -> ownership::Owned<'s, v1::Row> {
        let identity = encode(&*row);
        io.set(Io::default());
        let rebuilt = v1::Row::from_owned_fields(o, v1::Row::split_owned(row));
        assert_eq!(encode(&*rebuilt), identity);
        let measured = io.get();
        assert_eq!(
            (
                measured.reads,
                measured.read_bytes,
                measured.writes,
                measured.write_bytes
            ),
            (0, 0, 0, 0)
        );
        rebuilt
    }
}

#[test]
fn named_v1_to_v2_moves_shared_children_and_retires_dropped_fields() {
    const ROWS: u64 = 96;
    let mut storage = Counted::fresh();
    let (mut source, mut pending) = owner::populated(&mut storage, ROWS);
    let identity = owner::payload_identity(&storage, &source);
    let pending_identity = encode(&pending);
    let mut target = Map::new();
    let io = storage.io.clone();
    using(&mut storage, || {
        ownership::scope(|o| {
            let row = o.remove(&mut source, &37).unwrap();
            let row = owner::roundtrip_no_io(o, row, &io);
            o.insert(&mut source, o.plain(37), row);
            transform::values(o, o.take(&mut source), |row| owner::convert(o, row))
                .replace(&mut target);
        });
        Ok(())
    })
    .unwrap();
    assert!(source.is_empty());
    assert_eq!(encode(&pending), pending_identity);
    owner::assert_target(&storage, &target, ROWS, &identity);
    let target_bytes = encode(&target);
    let mut target: Map<u64, owner::v2::Row> = decode(&target_bytes).unwrap();
    owner::assert_target(&storage, &target, ROWS, &identity);
    let before = storage.snapshot();
    for _ in 0..8 {
        owner::assert_target(&storage, &target, ROWS, &identity);
    }
    let after = storage.snapshot();
    assert_eq!(
        before.memory.memory.as_bytes(),
        after.memory.memory.as_bytes()
    );
    // Each obsolete field owned one real allocation; no obsolete payload remains.
    assert!(
        !storage
            .counts
            .live
            .values()
            .any(|len| *len == b"obsolete field".len() as u64)
    );
    using(&mut storage, || {
        ownership::scope(|o| {
            o.take(&mut target);
            o.take(&mut pending);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn caught_partial_named_conversion_and_forgotten_field_owners_reject_the_frame() {
    for forget in [false, true] {
        let mut storage = Counted::fresh();
        let (mut source, mut pending) = owner::populated(&mut storage, 96);
        let before = storage.snapshot();
        let carrier = encode(&source);
        let mut target = Map::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut storage, || {
                ownership::scope(|o| {
                    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if forget {
                            owner::forget_fields(o, &mut source);
                        } else {
                            let mut visited = 0;
                            transform::values(o, o.take(&mut source), |row| {
                                let converted = owner::convert(o, row);
                                visited += 1;
                                if visited == 53 {
                                    panic!("after split, drop and named rebuild");
                                }
                                converted
                            })
                            .replace(&mut target);
                        }
                    }));
                    assert_eq!(caught.is_err(), !forget);
                });
                Ok(()) // A callback catch cannot commit the partial conversion.
            })
            .unwrap();
        }));
        assert!(result.is_err());
        assert!(using(&mut storage, || Ok(())).is_err());
        storage.restore(before);
        source = decode(&carrier).unwrap();
        // SAFETY: the complete image, source descriptor and allocation ledger
        // are restored before clearing the failed native-frame quarantine.
        unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap() };
        owner::assert_source(&storage, &source, 96);
        using(&mut storage, || {
            ownership::scope(|o| {
                o.take(&mut source);
                o.take(&mut pending);
            });
            Ok(())
        })
        .unwrap();
        storage.assert_empty();
    }
}

struct TransientOnly(std::vec::Vec<u8>);
struct Carrier<T>(u64, std::marker::PhantomData<fn() -> T>);
impl<T> cdk_rsx_engine_hylix::Codec for Carrier<T> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = 8;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?, std::marker::PhantomData))
    }
}
// SAFETY: this carrier owns no stable edges; its type parameter is transient.
unsafe impl<T: 'static> cdk_rsx_engine_hylix::HylixValue for Carrier<T> {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
struct Generic<T = TransientOnly, const N: usize = 3>
where
    T: 'static,
    Self: RecordMarker,
{
    carrier: Carrier<T>,
    bytes: [u8; N],
}
trait RecordMarker {}
impl<T: 'static, const N: usize> RecordMarker for Generic<T, N> {}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
struct Empty {}

#[test]
fn named_generics_defaults_self_bounds_and_empty_records_move_without_plain_bound() {
    let transient = TransientOnly(vec![1, 2]);
    assert_eq!(transient.0.len(), 2);
    let mut storage = Counted::fresh();
    using(&mut storage, || {
        let mut raw = Some(Generic::<TransientOnly, 7> {
            carrier: Carrier(41, std::marker::PhantomData),
            bytes: [8; 7],
        });
        // Test-host seed of a complete actual owner. No decoded snapshot enters
        // the generated reconstruction surface.
        let mut map = Map::new();
        map.insert(0u64, raw.take().unwrap());
        ownership::scope(|o| {
            let owner = o.remove(&mut map, &0).unwrap();
            let parts = Generic::split_owned(owner);
            assert_eq!(parts.carrier.0, 41);
            let rebuilt = Generic::from_owned_fields(o, parts);
            let again = Generic::split_owned(rebuilt);
            let rebuilt = Generic::from_owned_fields(
                o,
                GenericFields {
                    carrier: again.carrier,
                    bytes: o.plain([9u8; 7]),
                },
            );
            assert_eq!(rebuilt.bytes, [9; 7]);
            let empty = Empty::from_owned_fields(o, EmptyFields::default());
            drop(Empty::from_owned_fields(o, Empty::split_owned(empty)));
        });
        cdk_rsx_collections::hylix::retire(map);
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}
