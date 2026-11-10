use cdk_rsx_collections::hylix::{Blob, Map, Shared, ownership, transform};
include!("support_hylix/counting.rs");

#[test]
fn filtered_rows_and_duplicate_output_keys_retire_their_actual_children() {
    let mut storage = Counted::fresh();
    let mut source = populated(&mut storage, 96);
    let mut target = Map::new();
    using(&mut storage, || {
        ownership::scope(|o| {
            transform::map(o, o.take(&mut source), |key, row| {
                let key = key.into_plain();
                (key % 3 != 0).then(|| (o.plain(key / 4), row))
            })
            .replace(&mut target);
            assert_eq!(target.len(), 24);
            for (key, row) in target.iter() {
                let expected = (*key * 4..*key * 4 + 4)
                    .filter(|k| k % 3 != 0)
                    .last()
                    .unwrap();
                assert_eq!(row.0, expected);
                assert_eq!(row.1.strong_count(), 1);
            }
            o.take(&mut target);
        });
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn streamed_conversion_preserves_children_and_bounds_live_stable_space() {
    const ROWS: u64 = 10_000;
    let mut streamed_storage = Counted::fresh();
    let mut streamed_source = populated(&mut streamed_storage, ROWS);
    let initial_live = streamed_storage.counts.bytes;
    let initial_high = streamed_storage.arena().high_water().unwrap();
    let identity = using_read(&streamed_storage, || {
        Ok(encode(&streamed_source.get(&6123).unwrap().1))
    })
    .unwrap();
    streamed_storage.reset_measurement();
    let mut target = Map::new();
    using(&mut streamed_storage, || {
        ownership::scope(|o| {
            let source = o.take(&mut streamed_source);
            transform::map(o, source, |key, row| {
                let (counter, payload) = row.split();
                Some((key, o.plain(counter.into_plain() + 1).pair(payload)))
            })
            .replace(&mut target);
        });
        Ok(())
    })
    .unwrap();
    let stream_io = streamed_storage.io.get();
    let stream_high = streamed_storage.arena().high_water().unwrap();
    assert!(streamed_source.is_empty());
    assert_eq!(target.len(), ROWS as usize);
    using_read(&streamed_storage, || {
        for (key, row) in target.iter() {
            assert_eq!(row.0, *key + 1);
            assert_eq!(row.1.strong_count(), 1);
        }
        assert_eq!(encode(&target.get(&6123).unwrap().1), identity);
        Ok(())
    })
    .unwrap();

    let mut control_storage = Counted::fresh();
    let mut control_source = populated(&mut control_storage, ROWS);
    let mut control_target = Map::new();
    control_storage.reset_measurement();
    using(&mut control_storage, || {
        ownership::scope(|o| {
            let mut next = o.map();
            for (key, row) in control_source.iter() {
                next.insert(o.plain(*key), o.plain(row.0 + 1).pair(o.share(&row.1)));
            }
            next.replace(&mut control_target);
            o.take(&mut control_source);
        });
        Ok(())
    })
    .unwrap();
    let control_io = control_storage.io.get();
    let control_high = control_storage.arena().high_water().unwrap();
    let mut bulk_storage = Counted::fresh();
    let mut bulk_source = populated(&mut bulk_storage, ROWS);
    let mut bulk_target = Map::new();
    bulk_storage.reset_measurement();
    using(&mut bulk_storage, || {
        ownership::scope(|o| {
            transform::values(o, o.take(&mut bulk_source), |row| {
                let (counter, payload) = row.split();
                o.plain(counter.into_plain() + 1).pair(payload)
            })
            .replace(&mut bulk_target);
        });
        Ok(())
    })
    .unwrap();
    let bulk_io = bulk_storage.io.get();
    let bulk_high = bulk_storage.arena().high_water().unwrap();
    using_read(&bulk_storage, || {
        assert!(bulk_source.is_empty());
        assert_eq!(bulk_target.len(), ROWS as usize);
        for (key, row) in bulk_target.iter() {
            assert_eq!(row.0, *key + 1);
            assert_eq!(row.1.strong_count(), 1);
            assert_eq!(row.1.read().to_transient(), key.to_le_bytes());
        }
        Ok(())
    })
    .unwrap();
    assert!(
        bulk_io.read_bytes < stream_io.read_bytes && bulk_io.write_bytes < stream_io.write_bytes
    );
    assert!(
        bulk_io.read_bytes < control_io.read_bytes && bulk_io.write_bytes < control_io.write_bytes
    );
    assert!(bulk_storage.counts.peak_bytes < control_storage.counts.peak_bytes);
    assert!(streamed_storage.counts.peak_bytes < control_storage.counts.peak_bytes);
    println!(
        "OWNERSHIP_ROWS={ROWS} initial_live={initial_live} initial_high={initial_high} stream_peak={} stream_high={stream_high} stream_io={stream_io:?} control_peak={} control_high={control_high} control_io={control_io:?}",
        streamed_storage.counts.peak_bytes, control_storage.counts.peak_bytes
    );
    println!(
        "BULK_ROWS={ROWS} bulk_peak={} bulk_final_live={} bulk_high={bulk_high} bulk_io={bulk_io:?}",
        bulk_storage.counts.peak_bytes, bulk_storage.counts.bytes
    );
    using(&mut streamed_storage, || {
        ownership::scope(|o| {
            o.take(&mut target);
        });
        Ok(())
    })
    .unwrap();
    using(&mut control_storage, || {
        ownership::scope(|o| {
            o.take(&mut control_target);
        });
        Ok(())
    })
    .unwrap();
    streamed_storage.assert_empty();
    control_storage.assert_empty();
    using(&mut bulk_storage, || {
        ownership::scope(|o| {
            o.take(&mut bulk_target);
        });
        Ok(())
    })
    .unwrap();
    bulk_storage.assert_empty();
}

#[test]
fn counted_builder_handles_cardinality_boundaries_changed_fanout_and_later_deletion() {
    for rows in (0..160).chain([255, 256, 257, 511, 512, 513, 1023, 1024, 1025]) {
        let mut storage = Counted::fresh();
        let mut source = populated(&mut storage, rows);
        let mut target = Map::new();
        using(&mut storage, || {
            ownership::scope(|o| {
                // The 1KiB field reduces target fanout from32 to4, requiring
                // different heights/minimum degrees while moving the payload.
                transform::values(o, o.take(&mut source), |row| {
                    o.plain([41u8; 1024]).pair(row)
                })
                .replace(&mut target);
            });
            Ok(())
        })
        .unwrap();
        let carrier = encode(&target);
        let mut target = decode::<Map<u64, ([u8; 1024], Row)>>(&carrier).unwrap();
        using(&mut storage, || {
            for key in 0..rows {
                let row = target.get(&key).unwrap();
                assert_eq!(row.0, [41; 1024]);
                assert_eq!(row.1.0, key);
                assert_eq!(row.1.1.strong_count(), 1);
            }
            ownership::scope(|o| {
                for key in (0..rows).step_by(3) {
                    assert!(o.remove(&mut target, &key).is_some());
                }
                let remaining = target.keys().map(|key| *key).collect::<std::vec::Vec<_>>();
                assert_eq!(
                    remaining,
                    (0..rows)
                        .filter(|key| key % 3 != 0)
                        .collect::<std::vec::Vec<_>>()
                );
                // Pop all remaining entries exercises rotations, merges and
                // root shrink on the newly built (differently shaped) tree.
                while let Some(entry) = o.pop_first(&mut target) {
                    drop(entry);
                }
                assert!(target.is_empty());
                o.take(&mut target);
            });
            Ok(())
        })
        .unwrap();
        storage.assert_empty();
    }
}

#[test]
fn partial_bulk_conversion_caught_inside_scope_requires_whole_image_rollback() {
    for provider_failure in [false, true] {
        let mut storage = Counted::fresh();
        let mut source = populated(&mut storage, 96);
        let before = storage.snapshot();
        let header = encode(&source);
        let failure = storage.panic_write_len.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut storage, || {
                ownership::scope(|o| {
                    let mut visited = 0;
                    let inner = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if provider_failure {
                            failure.set(Some(Map::<u64, Row>::node_bytes()));
                        }
                        transform::values(o, o.take(&mut source), |row| {
                            visited += 1;
                            if !provider_failure && visited == 53 {
                                panic!("partial sorted conversion");
                            }
                            row
                        });
                    }));
                    assert!(inner.is_err());
                });
                Ok(())
            })
            .unwrap();
        }));
        assert!(result.is_err());
        storage.restore(before);
        source = decode(&header).unwrap();
        // SAFETY: both provider and dependent native carrier/ledger are restored.
        unsafe { cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap() };
        using_read(&storage, || {
            for key in 0..96 {
                assert_eq!(
                    source.get(&key).unwrap().1.read().to_transient(),
                    key.to_le_bytes()
                );
            }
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
}
