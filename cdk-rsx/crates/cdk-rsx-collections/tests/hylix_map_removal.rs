use cdk_rsx_collections::hylix::{self, Blob, Map, Set, Shared, String, ownership};
include!("support_hylix/counting.rs");

fn name(key: u64) -> std::string::String {
    format!("key-{key:05}-{}", "x".repeat((key * 37 % 127) as usize))
}
fn payload(key: u64) -> std::vec::Vec<u8> {
    vec![(key % 251) as u8; (key * 197 % 8193) as usize]
}

#[test]
fn borrowed_owned_keys_and_shared_variable_payloads_move_without_edge_changes() {
    const ROWS: u64 = 1024;
    type Value = (u64, Shared<Blob>, [u8; 13]);
    let mut storage = Counted::fresh();
    let mut map = Map::<String, Value>::new();
    let mut anchors = vec![];
    let mut expected = BTreeMap::new();
    using(&mut storage, || {
        for key in 0..ROWS {
            anchors.push(Shared::new(Blob::from_slice(&payload(key))));
        }
        for key in (0..ROWS).map(|i| i * 719 % ROWS) {
            let text = name(key);
            assert!(
                map.insert(
                    String::from_str(&text),
                    (key, anchors[key as usize].share(), [key as u8; 13])
                )
                .is_none()
            );
            expected.insert(text, key);
        }
        Ok(())
    })
    .unwrap();
    using_read(&storage, || {
        let row = map.get(name(511).as_str()).unwrap();
        assert_eq!(row.1.strong_count(), 2);
        assert_eq!(row.1.read().to_transient(), payload(511));
        Ok(())
    })
    .unwrap();
    let mut random = 0x6ae17u64;
    for turn in 0..ROWS {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        using(&mut storage, || {
            // Lowest, highest and interior keys force both rebalance directions.
            let index = match turn % 3 {
                0 => 0,
                1 => expected.len() - 1,
                _ => random as usize % expected.len(),
            };
            let (text, key) = expected
                .iter()
                .nth(index)
                .map(|(text, &key)| (text.clone(), key))
                .unwrap();
            let removed = if turn % 3 == 0 {
                let (saved, value) = map.pop_first().unwrap();
                assert_eq!(saved.to_transient(), text);
                hylix::retire(saved);
                value
            } else if turn % 3 == 1 {
                let (saved, value) = map.remove_entry(text.as_str()).unwrap();
                assert_eq!(saved.to_transient(), text);
                hylix::retire(saved);
                value
            } else {
                // This public form must retire exactly its removed key.
                map.remove(text.as_str()).unwrap()
            };
            expected.remove(&text);
            assert_eq!(removed.0, key);
            assert_eq!(removed.2, [key as u8; 13]);
            assert_eq!(removed.1.strong_count(), 2);
            assert_eq!(encode(&removed.1), encode(&anchors[key as usize]));
            assert_eq!(removed.1.read().to_transient(), payload(key));
            hylix::retire(removed);
            assert_eq!(anchors[key as usize].strong_count(), 1);
            assert_eq!(map.len(), expected.len());
            if turn % 67 == 0 {
                for ((saved, row), (text, &key)) in map.iter().zip(&expected) {
                    assert_eq!(saved.to_transient(), *text);
                    assert_eq!(row.0, key);
                    assert_eq!(row.1.strong_count(), 2);
                    assert_eq!(encode(&row.1), encode(&anchors[key as usize]));
                }
            }
            Ok(())
        })
        .unwrap();
        if turn % 113 == 0 {
            map = decode(&encode(&map)).unwrap();
            // Drop every cached byte and reopen the exact persisted image.
            storage.snapshot();
        }
    }
    using(&mut storage, || {
        assert!(map.is_empty());
        hylix::retire(map);
        for owner in anchors {
            hylix::retire(owner);
        }
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

#[test]
fn set_zero_value_planes_match_model_during_random_deletion_and_reopen() {
    let mut storage = Counted::fresh();
    let mut set = Set::new();
    let mut expected = std::collections::BTreeSet::new();
    let mut random = 739u64;
    for turn in 0..10_000 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = (random >> 32) % 1024;
        using(&mut storage, || {
            match random % 5 {
                0 | 1 => assert_eq!(set.insert(key), expected.insert(key)),
                2 | 3 => assert_eq!(set.remove(&key), expected.remove(&key)),
                _ => assert_eq!(set.pop_first(), expected.pop_first()),
            }
            assert_eq!(set.len(), expected.len());
            if turn % 71 == 0 {
                assert_eq!(
                    set.iter().map(|key| *key).collect::<std::vec::Vec<_>>(),
                    expected.iter().copied().collect::<std::vec::Vec<_>>()
                );
            }
            Ok(())
        })
        .unwrap();
        if turn % 193 == 0 {
            set = decode(&encode(&set)).unwrap();
            storage.snapshot();
        }
    }
    using(&mut storage, || {
        while let Some(key) = expected.pop_first() {
            assert_eq!(set.pop_first(), Some(key));
        }
        assert!(set.pop_first().is_none());
        hylix::retire(set);
        Ok(())
    })
    .unwrap();
    storage.assert_empty();
}

struct FailingWrite {
    storage: Counted,
    writes: usize,
    fail_at: usize,
}
impl Storage for FailingWrite {
    fn frame_begin(&self, writable: bool) -> Result<()> {
        self.storage.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> Result<()> {
        self.storage.frame_finish()
    }
    fn frame_discard(&self) {
        self.storage.frame_discard()
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        self.storage.allocate(len)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        self.storage.deallocate(block)
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        self.storage.resize(block, len)
    }
    fn len(&self, block: Block) -> Result<u64> {
        self.storage.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.storage.read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.storage.write(block, at, bytes)?;
        self.writes += 1;
        if self.writes == self.fail_at {
            return Err(cdk_rsx_engine_hylix::Error::Corrupt(
                "injected after mutation",
            ));
        }
        Ok(())
    }
}

#[test]
fn removal_write_errors_trap_and_whole_image_rollback_restores_owners() {
    // Bottom-up insertion leaves a 16-key left leaf in this sorted fixture.
    // Remove one owner before the snapshot so the tested deletion must first
    // rebalance that minimum-sized leaf. Inject after each of its three
    // structural writes, retaining the original complete rollback assertions.
    for fail_at in 1..=3 {
        let mut storage = Counted::fresh();
        let mut map = populated(&mut storage, 96);
        using(&mut storage, || {
            hylix::retire(map.remove_entry(&0).unwrap());
            Ok(())
        })
        .unwrap();
        let before = storage.snapshot();
        let header = encode(&map);
        let mut provider = FailingWrite {
            storage,
            writes: 0,
            fail_at,
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut provider, || -> Result<()> {
                let _ = map.remove_entry(&1);
                panic!("write injection was not reached");
            })
            .unwrap();
        }));
        let error = result.unwrap_err();
        assert!(matches!(
            error.downcast_ref::<cdk_rsx_engine_hylix::Error>(),
            Some(cdk_rsx_engine_hylix::Error::Corrupt(
                "injected after mutation"
            ))
        ));
        assert_eq!(provider.writes, fail_at);
        provider.storage.restore(before);
        map = decode(&header).unwrap();
        // SAFETY: the complete provider, owning carrier and allocation ledger
        // above are restored together; no transient reference survives.
        unsafe {
            cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap();
        }
        provider.fail_at = usize::MAX;
        using(&mut provider, || {
            assert!(map.get(&0).is_none());
            for key in 1..96 {
                let row = map.get(&key).unwrap();
                assert_eq!(row.1.strong_count(), 1);
                assert_eq!(row.1.read().to_transient(), key.to_le_bytes());
            }
            hylix::retire(map);
            Ok(())
        })
        .unwrap();
        provider.storage.assert_empty();
    }
}
