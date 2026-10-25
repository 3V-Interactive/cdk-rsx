use cdk_rsx_collections::hylix::{Blob, Map, Queue, Shared, ownership};
include!("support_hylix/counting.rs");

#[test]
fn abandoned_constructors_and_displaced_or_removed_owners_are_reclaimed() {
    let mut storage = Counted::fresh();
    storage.reset_measurement();
    let mut attached = Map::<u64, Queue<Shared<Blob>>>::new();
    using(&mut storage, || {
        ownership::scope(|o| {
            let _unused = o.blob(&[7; 1024]).shared().cell();
            let mut queue = o.queue();
            queue.push_back(o.blob(b"first").shared());
            let mut map = o.map();
            map.insert(o.plain(1), queue);
            map.replace(&mut attached);
        });
        ownership::scope(|o| {
            let old = o.remove(&mut attached, &1).unwrap();
            assert_eq!(old.front().unwrap().read().to_transient(), b"first");
            // Both the removed ring and its shared payload are reclaimed here.
        });
        ownership::scope(|o| {
            let mut queue = o.queue();
            queue.push_back(o.blob(b"second").shared());
            o.insert(&mut attached, o.plain(2), queue);
            // Replacing a value retires the displaced owning ring automatically.
            o.insert(&mut attached, o.plain(2), o.queue());
            o.take(&mut attached);
            let mut values = o.vector();
            values.push(o.string("temporary"));
            drop(values.pop());
            let mut set = o.set();
            set.insert(o.plain(19u64));
            drop(set.pop_first());
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn counted_shares_move_once_and_borrowed_query_snapshots_remain_inert() {
    let mut storage = Counted::fresh();
    let mut attached = Map::<u64, Shared<Blob>>::new();
    using(&mut storage, || {
        ownership::scope(|o| {
            let shared = o.blob(b"one allocation").shared();
            let second = o.share(&shared);
            assert_eq!(shared.strong_count(), 2);
            let mut map = o.map();
            map.insert(o.plain(1), shared);
            map.insert(o.plain(2), second);
            map.replace(&mut attached);
        });
        let identity = encode(&*attached.get(&1).unwrap());
        ownership::scope(|o| {
            let moved = o.remove(&mut attached, &1).unwrap();
            assert_eq!(moved.strong_count(), 2);
            o.insert(&mut attached, o.plain(3), moved);
        });
        assert_eq!(encode(&*attached.get(&3).unwrap()), identity);
        ownership::scope(|o| {
            o.remove(&mut attached, &2);
        });
        assert_eq!(attached.get(&3).unwrap().strong_count(), 1);
        Ok(())
    })
    .unwrap();
    let before = storage.snapshot();
    for _ in 0..8 {
        using_read(&storage, || {
            let snapshot: Map<u64, Shared<Blob>> = decode(&encode(&attached))?;
            assert_eq!(
                snapshot.get(&3).unwrap().read().to_transient(),
                b"one allocation"
            );
            Ok(())
        })
        .unwrap();
    }
    let after = storage.snapshot();
    assert_eq!(
        before.memory.memory.as_bytes(),
        after.memory.memory.as_bytes()
    );
    assert_eq!(before.counts.live, after.counts.live);
    using(&mut storage, || {
        ownership::scope(|o| {
            o.take(&mut attached);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn owner_construction_is_rejected_in_queries_before_any_provider_write() {
    let storage = Counted::fresh();
    let before = storage.io.get().writes;
    // Rejection happens before any scope loan or owning allocation is acquired.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using_read(&storage, || {
            ownership::scope(|o| {
                o.blob(b"denied");
            });
            Ok(())
        })
        .unwrap();
    }));
    assert!(result.is_err());
    assert_eq!(storage.io.get().writes, before);
    storage.assert_empty();
}

#[test]
fn forgotten_owner_traps_and_full_host_rollback_restores_reuse() {
    let mut storage = Counted::fresh();
    let before = storage.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using(&mut storage, || {
            ownership::scope(|o| core::mem::forget(o.blob(&[8; 256])));
            Ok(())
        })
        .unwrap();
    }));
    assert!(result.is_err());
    assert!(using(&mut storage, || Ok(())).is_err());
    storage.restore(before);
    // SAFETY: the full stable provider and all dependent native ownership
    // bookkeeping above are restored; no escaped wrapper can remain usable.
    unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap() };
    using(&mut storage, || {
        ownership::scope(|o| {
            o.blob(&[9; 256]);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn caught_constructor_and_disposal_panics_still_reject_the_outer_frame() {
    for disposal in [false, true] {
        let mut storage = Counted::fresh();
        let before = storage.snapshot();
        let failure = storage.panic_write_len.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut storage, || {
                ownership::scope(|o| {
                    let inner = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if disposal {
                            let value = o.blob(&[5; 313]);
                            failure.set(Some(8)); // partial allocator disposal
                            drop(value);
                        } else {
                            failure.set(Some(313)); // allocated payload write
                            o.blob(&[5; 313]);
                        }
                    }));
                    assert!(inner.is_err());
                }); // lexical scope itself returns normally after the catch
                Ok(())
            })
            .unwrap();
        }));
        assert!(result.is_err());
        assert!(using(&mut storage, || Ok(())).is_err());
        storage.restore(before);
        // SAFETY: no committed carrier was changed, and the entire provider
        // and allocation ledger have been restored to the pre-call snapshot.
        unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap() };
        using(&mut storage, || {
            ownership::scope(|o| {
                o.blob(&[6; 313]);
            });
            Ok(())
        })
        .unwrap();
        storage.assert_empty();
    }
}

#[test]
fn caught_unwind_cannot_commit_abandoned_temporary_or_partial_migration() {
    let mut storage = Counted::fresh();
    let mut source = Map::<u64, Shared<Blob>>::new();
    using(&mut storage, || {
        ownership::scope(|o| {
            o.insert(&mut source, o.plain(7), o.blob(b"saved").shared());
        });
        Ok(())
    })
    .unwrap();
    let before = storage.snapshot();
    let source_header = encode(&source);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using(&mut storage, || {
            let inner = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                ownership::scope(|o| {
                    let mut pending = o.take(&mut source);
                    drop(pending.pop_first());
                    let _unpublished = o.blob(b"not committed");
                    panic!("conversion failed");
                });
            }));
            assert!(inner.is_err());
            Ok(()) // Even catching the callback cannot make this frame succeed.
        })
        .unwrap();
    }));
    assert!(result.is_err());
    storage.restore(before);
    source = decode(&source_header).unwrap();
    // SAFETY: provider, source carrier and test ledger are restored together.
    unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap() };
    using_read(&storage, || {
        assert_eq!(source.get(&7).unwrap().read().to_transient(), b"saved");
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        ownership::scope(|o| {
            o.take(&mut source);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
struct Before {
    rows: Map<u64, Row>,
    pending: Queue<Shared<Blob>>,
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
struct After {
    revision: u64,
    rows: Map<u64, (u64, (Shared<Blob>, bool))>,
    pending: Queue<Shared<Blob>>,
}
// This is an owner-local conversion: the caller transfers actual source Data,
// exactly as Store's compiled upgrade converter does, never a query snapshot.
fn convert(mut old: Before) -> After {
    ownership::scope(|o| {
        let mut next = After {
            revision: 2,
            rows: Map::new(),
            pending: Queue::new(),
        };
        let mut source = o.take(&mut old.rows);
        let mut rows = o.map();
        while let Some(entry) = source.pop_first() {
            let (key, row) = entry.split();
            let (counter, payload) = row.split();
            rows.insert(
                key,
                o.plain(counter.into_plain() + 1)
                    .pair(payload.pair(o.plain(true))),
            );
        }
        rows.replace(&mut next.rows);
        o.take(&mut old.pending).replace(&mut next.pending);
        next
    })
}

#[test]
fn owner_local_record_conversion_moves_unchanged_children_and_reopens_fixed_bytes() {
    let mut storage = Counted::fresh();
    let rows = populated(&mut storage, 96);
    let (old, queue_identity, payload_identity) = using(&mut storage, || {
        let mut old = Before {
            rows,
            pending: Queue::new(),
        };
        ownership::scope(|o| {
            o.push_back(&mut old.pending, o.blob(b"exact pending request").shared());
        });
        let queue_identity = encode(&old.pending);
        let payload_identity = encode(&old.rows.get(&37).unwrap().1);
        Ok((
            cdk_rsx_collections::hylix::Cell::new(old),
            queue_identity,
            payload_identity,
        ))
    })
    .unwrap();
    let new = using(&mut storage, || {
        Ok(cdk_rsx_collections::hylix::Cell::new(convert(
            old.into_inner(),
        )))
    })
    .unwrap();
    let carrier = encode(&new);
    let before = storage.snapshot();
    for _ in 0..8 {
        using_read(&storage, || {
            let snapshot: cdk_rsx_collections::hylix::Cell<After> = decode(&carrier)?;
            let after = snapshot.read();
            assert_eq!(after.revision, 2);
            assert_eq!(encode(&after.pending), queue_identity);
            assert_eq!(
                after.pending.front().unwrap().read().to_transient(),
                b"exact pending request"
            );
            let row = after.rows.get(&37).unwrap();
            assert_eq!(row.0, 38);
            assert!(row.1.1);
            assert_eq!(encode(&row.1.0), payload_identity);
            assert_eq!(row.1.0.strong_count(), 1);
            Ok(())
        })
        .unwrap();
    }
    let after = storage.snapshot();
    assert_eq!(
        before.memory.memory.as_bytes(),
        after.memory.memory.as_bytes()
    );
    using(&mut storage, || {
        // Cell into_inner transfers its actual owner; taking every final field
        // reclaims all nested allocations without adopting a decoded alias.
        let mut after = new.into_inner();
        ownership::scope(|o| {
            o.take(&mut after.rows);
            o.take(&mut after.pending);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn split_insertion_moves_owning_noncopy_keys_and_values_and_replacement_keeps_the_saved_key() {
    use cdk_rsx_collections::hylix::{self, String};
    let mut storage = Counted::fresh();
    let mut tree = Map::<String, Blob>::new();
    using(&mut storage, || {
        for key in (0..768u64).map(|i| (i * 719) % 768) {
            let name = format!("{key:04}");
            assert!(
                tree.insert(String::from(name), Blob::from_slice(&key.to_le_bytes()))
                    .is_none()
            );
        }
        for key in 0..768u64 {
            assert_eq!(
                tree.get(format!("{key:04}").as_str())
                    .unwrap()
                    .to_transient(),
                key.to_le_bytes()
            );
        }
        Ok(())
    })
    .unwrap();
    for key in (0..768u64).step_by(17) {
        let allocated = storage.counts.allocated;
        let retired = storage.counts.retired;
        using(&mut storage, || {
            let name = format!("{key:04}");
            let old = tree
                .insert(
                    String::from(name),
                    Blob::from_slice(&(key + 9000).to_le_bytes()),
                )
                .unwrap();
            assert_eq!(old.to_transient(), key.to_le_bytes());
            hylix::retire(old);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            storage.counts.allocated - allocated,
            2,
            "only the incoming key and value allocate"
        );
        assert_eq!(
            storage.counts.retired - retired,
            2,
            "retire the incoming duplicate key and displaced value"
        );
    }
    let image = storage.snapshot();
    let carrier = encode(&tree);
    for _ in 0..3 {
        using_read(&storage, || {
            let snapshot: Map<String, Blob> = decode(&carrier)?;
            for key in [0, 17, 255, 511, 767] {
                let expected = if key % 17 == 0 { key + 9000 } else { key };
                assert_eq!(
                    snapshot
                        .get(format!("{key:04}").as_str())
                        .unwrap()
                        .to_transient(),
                    (expected as u64).to_le_bytes()
                );
            }
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(
        image.memory.memory.as_bytes(),
        storage.snapshot().memory.memory.as_bytes()
    );
    using(&mut storage, || {
        hylix::retire(tree);
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}
