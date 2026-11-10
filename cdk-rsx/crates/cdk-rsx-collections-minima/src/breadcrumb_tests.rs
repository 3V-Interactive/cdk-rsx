use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::collections::{BTreeMap, BTreeSet};

fn config() -> BreadcrumbConfig {
    BreadcrumbConfig {
        primary_buckets: 4,
        seed: 77,
    }
}
fn image(arena: &Arena<VecMemory>) -> Vec<u8> {
    arena.with_memory(|m| {
        let mut bytes = vec![0; m.len() as usize];
        m.read(0, &mut bytes).unwrap();
        bytes
    })
}
fn assert_model(
    filter: &BreadcrumbFilter<u64>,
    arena: &Arena<VecMemory>,
    exact: &BTreeSet<u64>,
    w: &mut Workspace,
) {
    let mut expected = BTreeMap::new();
    for key in exact {
        *expected.entry(filter.fingerprint(key, w)).or_insert(0u64) += 1;
    }
    let mut actual = BTreeMap::new();
    let mut cursor = Some(0);
    while let Some(at) = cursor {
        cursor = filter
            .scan_fingerprints(arena, at, 1, |f| *actual.entry(f).or_insert(0u64) += 1, w)
            .unwrap();
    }
    assert_eq!(actual, expected);
    assert_eq!(filter.len(), exact.len() as u64);
    for key in exact {
        assert!(filter.may_contain(arena, key, w).unwrap());
        assert_eq!(
            filter.count(arena, key, w).unwrap(),
            expected[&filter.fingerprint(key, w)]
        );
    }
    // Independent prefix/occupancy invariant across the enumerable multiset.
    for primary in 0..filter.config.primary_buckets {
        let front = filter.read_bucket(arena, false, primary, w).unwrap();
        let mut all = Vec::new();
        for (bucket, crumb) in filter.destinations(primary) {
            let back = filter.read_bucket(arena, true, bucket, w).unwrap();
            for entry in &back.entries[..back.len] {
                if entry.tag >> 8 == crumb {
                    all.push(Entry {
                        tag: entry.tag & 255,
                        ..*entry
                    });
                }
            }
        }
        if !all.is_empty() {
            assert_eq!(front.len, BREADCRUMB_PRIMARY_CAPACITY);
            assert!(all.iter().all(|e| *e >= front.entries[front.len - 1]));
        }
    }
}

#[test]
fn unary_mini_filter_has_an_independent_byte_fixture_and_full_boundaries() {
    let mut bucket = Bucket::empty();
    for entry in [
        Entry { mini: 0, tag: 7 },
        Entry { mini: 0, tag: 9 },
        Entry { mini: 2, tag: 11 },
    ] {
        bucket.insert(entry);
    }
    // One bit per tag, zero delimiter per mini-bucket: 11 0 0 1 0 ...
    let encoded = encode_bucket(&bucket, false);
    assert_eq!(&encoded[..8], &19u64.to_le_bytes());
    assert_eq!(&encoded[8..11], &[7, 9, 11]);
    let decoded = decode_bucket(&encoded, false).unwrap();
    assert_eq!(decoded.entries[..decoded.len], bucket.entries[..bucket.len]);
    for overflow in [false, true] {
        for mini in [0, 15] {
            let mut bucket = Bucket::empty();
            let count = if overflow {
                BREADCRUMB_OVERFLOW_CAPACITY
            } else {
                BREADCRUMB_PRIMARY_CAPACITY
            };
            for tag in 0..count {
                bucket.insert(Entry {
                    mini,
                    tag: tag as u16,
                });
            }
            assert_eq!(
                decode_bucket(&encode_bucket(&bucket, overflow), overflow)
                    .unwrap()
                    .len,
                count
            );
        }
    }
}

#[test]
fn encoded_queries_match_complete_bucket_counts_for_every_mini_bucket() {
    for overflow in [false, true] {
        let capacity = if overflow {
            BREADCRUMB_OVERFLOW_CAPACITY
        } else {
            BREADCRUMB_PRIMARY_CAPACITY
        };
        let mut bucket = Bucket::empty();
        for len in 0..=capacity {
            let bytes = encode_bucket(&bucket, overflow);
            for mini in 0..16 {
                for tag in [0, 1, 7, 15, 127, 255, 256, 511, 1023] {
                    if !overflow && tag > 255 {
                        continue;
                    }
                    let entry = Entry { mini, tag };
                    let probe = probe_bucket(&bytes, overflow, entry).unwrap();
                    assert_eq!(probe.len, bucket.len);
                    if len != 0 {
                        assert_eq!(probe.last, bucket.entries[len - 1]);
                    }
                    assert_eq!(
                        probe.count,
                        bucket.entries[..bucket.len]
                            .iter()
                            .filter(|e| **e == entry)
                            .count() as u64
                    );
                }
            }
            if len != capacity {
                bucket.insert(Entry {
                    mini: ((len * 7) % 16) as u8,
                    tag: if overflow {
                        ((len % 4) * 256 + len % 8) as u16
                    } else {
                        (len % 8) as u16
                    },
                });
            }
        }
    }
}

#[test]
fn crumb_mapping_is_reversible_and_total_collisions_are_disjoint() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    for primary_buckets in [4, 8, 16, 64, 256, 1024] {
        let filter = BreadcrumbFilter::<u64>::new(
            &mut arena,
            BreadcrumbConfig {
                primary_buckets,
                ..config()
            },
        )
        .unwrap();
        let mut pairs = BTreeMap::new();
        for primary in 0..primary_buckets {
            for (bucket, crumb) in filter.destinations(primary) {
                assert!(bucket < primary_buckets / 2);
                assert_eq!(filter.invert(bucket, crumb).unwrap(), primary);
                assert!(pairs.insert((bucket, crumb), primary).is_none());
            }
        }
        assert_eq!(pairs.len(), primary_buckets as usize * 2);
    }
}

#[test]
fn randomized_insert_delete_counts_and_enumeration_match_exact_oracle() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = BreadcrumbFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut exact = BTreeSet::new();
    let mut random = 9u64;
    let mut full = 0;
    for step in 0..800 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        if step % 5 == 4 && !exact.is_empty() {
            let key = *exact.iter().nth(random as usize % exact.len()).unwrap();
            assert!(
                filter
                    .remove_known_present(&mut arena, &key, &mut w)
                    .unwrap()
            );
            exact.remove(&key);
        } else if !exact.contains(&random) {
            let before = image(&arena);
            let len = filter.len();
            match filter.try_insert(&mut arena, &random, &mut w).unwrap() {
                BreadcrumbInsert::Inserted => {
                    exact.insert(random);
                }
                BreadcrumbInsert::Full => {
                    full += 1;
                    assert_eq!(image(&arena), before);
                    assert_eq!(filter.len(), len);
                }
            }
        }
        assert_model(&filter, &arena, &exact, &mut w);
    }
    assert!(full > 0);
}

#[test]
fn identical_fingerprints_keep_counts_across_both_tiers_and_promote_on_delete() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = BreadcrumbFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let key = 0u64;
    // Duplicate occurrences model authorized exact-multiset transitions.
    for count in 1..=72 {
        assert_eq!(
            filter.try_insert(&mut arena, &key, &mut w).unwrap(),
            BreadcrumbInsert::Inserted
        );
        assert_eq!(filter.count(&arena, &key, &mut w).unwrap(), count);
    }
    for count in (0..72).rev() {
        assert!(
            filter
                .remove_known_present(&mut arena, &key, &mut w)
                .unwrap()
        );
        assert_eq!(filter.count(&arena, &key, &mut w).unwrap(), count);
        assert_eq!(
            filter.may_contain(&arena, &key, &mut w).unwrap(),
            count != 0
        );
    }
}

#[test]
fn full_overflow_does_not_publish_the_staged_primary_eviction() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = BreadcrumbFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let keys: Vec<_> = (0..100_000u64)
        .filter(|key| filter.fingerprint(key, &mut w).primary_bucket == 0)
        .take(120)
        .collect();
    let mut exact = BTreeSet::new();
    for key in &keys {
        let before = image(&arena);
        let len = filter.len();
        match filter.try_insert(&mut arena, key, &mut w).unwrap() {
            BreadcrumbInsert::Inserted => {
                exact.insert(*key);
            }
            BreadcrumbInsert::Full => {
                assert_eq!(image(&arena), before);
                assert_eq!(filter.len(), len);
            }
        }
    }
    assert!(exact.len() < keys.len());
    assert_model(&filter, &arena, &exact, &mut w);
    for key in exact.clone() {
        assert!(
            filter
                .remove_known_present(&mut arena, &key, &mut w)
                .unwrap()
        );
        exact.remove(&key);
        assert_model(&filter, &arena, &exact, &mut w);
    }
}

#[test]
fn root_contract_lazy_allocation_bounds_and_provider_reopen() {
    fn admitted<T: NyxusData>() {}
    admitted::<BreadcrumbFilter<u64>>();
    assert_ne!(
        BreadcrumbFilter::<u64>::CONTRACT,
        BreadcrumbFilter::<crate::FixedBytes<8>>::CONTRACT
    );
    assert_ne!(
        config().contract(),
        BreadcrumbConfig {
            seed: 78,
            ..config()
        }
        .contract()
    );
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    for size in [0, 1, 2, 3, 5, (1 << 20) + 1] {
        assert!(
            BreadcrumbFilter::<u64>::new(
                &mut arena,
                BreadcrumbConfig {
                    primary_buckets: size,
                    ..config()
                }
            )
            .is_err()
        );
    }
    let mut filter = BreadcrumbFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert_eq!(filter.block_count(), 0);
    assert!(!filter.may_contain(&arena, &0u64, &mut w).unwrap());
    assert_eq!(
        filter.try_insert(&mut arena, &u64::MAX, &mut w).unwrap(),
        BreadcrumbInsert::Inserted
    );
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut arena = Arena::open(memory, root.clone()).unwrap();
    assert!(filter.may_contain(&arena, &u64::MAX, &mut w).unwrap());
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let before = image(&arena);
    assert!(filter.try_insert(&mut foreign, &0, &mut w).is_err());
    assert!(
        filter
            .remove_known_present(&mut foreign, &u64::MAX, &mut w)
            .is_err()
    );
    assert_eq!(image(&arena), before);
    assert!(
        filter
            .scan_fingerprints(&arena, 0, 0, |_| {}, &mut w)
            .is_err()
    );
    assert!(
        filter
            .scan_fingerprints(&arena, 7, 1, |_| {}, &mut w)
            .is_err()
    );
    filter.retire(&mut arena).unwrap();
    assert_eq!(root.allocated_blocks(), 0);
}
