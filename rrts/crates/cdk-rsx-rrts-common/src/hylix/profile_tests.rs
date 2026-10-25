use super::{
    page_reuse::{GRANULE_BYTES, MAX_REGIONS, REGION_BYTES, Regions},
    *,
};
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_engine_hylix::{Arena, WorkingSetConfig, using, with_storage};

fn reset() {
    COUNTS.with_borrow_mut(|slot| assert!(slot.take().is_none()));
    TURNS.with(|turns| turns.set(0));
}
fn capture(turn: Turn) -> Counts {
    let counts = COUNTS
        .with_borrow_mut(Option::take)
        .expect("active diagnostic");
    drop(turn);
    counts
}
fn values() -> [u64; 15] {
    COUNTS.with_borrow(|slot| slot.as_ref().expect("active diagnostic").values)
}
fn memory(bytes: usize) -> CountedMemory<VecMemory> {
    CountedMemory(VecMemory::from_bytes(vec![0; bytes]))
}

#[test]
fn repeated_provider_reads_and_writes_count_each_request_and_exact_regions() {
    reset();
    let mut memory = memory(2 * REGION_BYTES as usize);
    let turn = begin();
    memory.read(17, &mut [0; 5]).unwrap();
    memory.read(31, &mut [0; 7]).unwrap();
    memory.read(REGION_BYTES + 3, &mut [0; 4]).unwrap();
    memory.write(23, &[7; 11]).unwrap();
    memory.write(23, &[9; 11]).unwrap();
    let counts = capture(turn);
    assert_eq!(&counts.values[4..8], &[3, 16, 2, 22]);
    assert!(counts.regions.exact());
    let summary = counts.regions.summary();
    assert_eq!((summary.unique_reads, summary.unique_writes), (2, 1));
    assert_eq!(
        (
            summary.repeated_reads,
            summary.repeated_writes,
            summary.overlap
        ),
        (1, 1, 1)
    );
    assert_eq!(summary.read_histogram, [1, 1, 0, 0, 0]);
    assert_eq!(summary.write_histogram, [0, 1, 0, 0, 0]);
}

#[test]
fn five_bytes_crossing_an_absolute_64k_boundary_touch_both_regions() {
    reset();
    let mut memory = memory(11 * REGION_BYTES as usize);
    let turn = begin();
    let offset = 10 * REGION_BYTES - 2;
    memory.write(offset, &[1, 2, 3, 4, 5]).unwrap();
    let mut bytes = [0; 5];
    memory.read(offset, &mut bytes).unwrap();
    assert_eq!(bytes, [1, 2, 3, 4, 5]);
    let counts = capture(turn);
    assert_eq!(&counts.values[4..8], &[1, 5, 1, 5]);
    assert_eq!(
        (counts.regions.read_touches, counts.regions.write_touches),
        (2, 2)
    );
    assert_eq!(
        (
            counts.regions.crossing_reads,
            counts.regions.crossing_writes
        ),
        (1, 1)
    );
    let summary = counts.regions.summary();
    assert_eq!(
        (summary.unique_reads, summary.unique_writes, summary.overlap),
        (2, 2, 2)
    );
    let json: serde_json::Value =
        serde_json::from_str(&counts.regions.json(0, 0, &counts.values)).unwrap();
    assert_eq!(json["scope"], "controller_turn");
    assert_eq!(json["regions"]["top"][0]["id"], 9);
    assert_eq!(json["regions"]["top"][1]["id"], 10);
}

#[test]
fn zero_length_calls_have_no_region_and_rejected_ranges_have_no_api_count() {
    reset();
    let mut memory = memory(REGION_BYTES as usize);
    let turn = begin();
    memory.read(REGION_BYTES, &mut []).unwrap();
    memory.write(REGION_BYTES, &[]).unwrap();
    assert!(memory.read(REGION_BYTES, &mut [0; 1]).is_err());
    assert!(memory.write(REGION_BYTES, &[1]).is_err());
    let counts = capture(turn);
    assert_eq!(&counts.values[4..8], &[1, 0, 1, 0]);
    assert_eq!(
        (counts.regions.zero_reads, counts.regions.zero_writes),
        (1, 1)
    );
    assert_eq!(
        (counts.regions.read_touches, counts.regions.write_touches),
        (0, 0)
    );
    assert_eq!(counts.regions.summary(), Default::default());
    assert_eq!(counts.regions.granules.read_touches, 0);
    assert_eq!(counts.regions.granules.write_touches, 0);
    assert_eq!(counts.regions.granules.wholly_novel_reads, 0);
    assert_eq!(counts.regions.granules.prior_overlap_reads, 0);
    assert_eq!(counts.regions.granules.unknown_reads, 0);
}

#[test]
fn cache_hits_do_not_count_provider_reads_and_capture_includes_final_flush() {
    reset();
    let arena = Arena::format_with_config(
        CountedMemory(VecMemory::new()),
        [71; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 4,
            retain_clean: false,
        },
    )
    .unwrap();
    let mut storage = CountedStorage(arena);
    let row = storage.allocate(64).unwrap();
    storage.write(row, 0, &[0; 64]).unwrap();
    let turn = begin();
    using(&mut storage, || {
        with_storage(|storage| {
            storage.read(row, 0, &mut [0; 8])?;
            let after_first = values()[4];
            storage.read(row, 0, &mut [0; 8])?;
            assert_eq!(
                values()[4],
                after_first,
                "buffered read does not reach Memory"
            );
            storage.write(row, 8, &[5; 5])?;
            assert_eq!(
                values()[6],
                0,
                "write remains dirty until frame finalization"
            );
            Ok(())
        })
    })
    .unwrap();
    let counts = capture(turn);
    assert_eq!(&counts.values[..8], &[2, 16, 1, 5, 1, 4096, 1, 5]);
    assert_eq!(counts.regions.summary().overlap, 1);
    // Reopening the provider discards all cache state and proves final bytes.
    let arena = Arena::open(storage.0.into_memory(), [71; 32]).unwrap();
    let mut bytes = [0; 5];
    arena.read(row, 8, &mut bytes).unwrap();
    assert_eq!(bytes, [5; 5]);
}

#[test]
fn each_controller_turn_resets_counts_and_the_seventeenth_is_disabled() {
    reset();
    let memory = memory(2 * REGION_BYTES as usize);
    let turn = begin();
    memory.read(0, &mut [0; 8]).unwrap();
    assert_eq!(capture(turn).regions.summary().unique_reads, 1);
    let turn = begin();
    memory.read(REGION_BYTES, &mut [0; 3]).unwrap();
    let counts = capture(turn);
    assert_eq!(counts.turn, 1);
    assert_eq!(&counts.values[4..8], &[1, 3, 0, 0]);
    assert_eq!(counts.regions.summary().repeated_reads, 0);
    let json: serde_json::Value =
        serde_json::from_str(&counts.regions.json(1, 0, &counts.values)).unwrap();
    assert_eq!(json["regions"]["top"][0]["id"], 1);
    for expected in 2..16 {
        let turn = begin();
        assert_eq!(capture(turn).turn, expected);
    }
    let turn = begin();
    memory.read(0, &mut [0; 1]).unwrap();
    COUNTS.with_borrow(|slot| assert!(slot.is_none()));
    drop(turn);
}

#[test]
fn overflow_retains_known_regions_and_marks_all_region_summaries_as_bounds() {
    let mut regions = Regions::default();
    regions.read(0, (MAX_REGIONS + 1) * REGION_BYTES as usize);
    regions.read(MAX_REGIONS as u64 * REGION_BYTES, 1);
    regions.write(0, 1);
    regions.write(MAX_REGIONS as u64 * REGION_BYTES, 1);
    assert!(!regions.exact());
    assert_eq!(regions.read_touches, MAX_REGIONS as u64 + 2);
    assert_eq!((regions.untracked_reads, regions.untracked_writes), (2, 1));
    let summary = regions.summary();
    assert_eq!(summary.unique_reads, MAX_REGIONS as u64);
    assert_eq!((summary.unique_writes, summary.overlap), (1, 1));
    assert_eq!(
        summary.repeated_reads, 0,
        "unseen repeated region cannot be claimed exact"
    );
    let json: serde_json::Value = serde_json::from_str(&regions.json(0, 0, &[0; 15])).unwrap();
    assert_eq!(json["regions"]["tracked"], MAX_REGIONS);
    assert_eq!(json["regions"]["exact"], false);
}

#[test]
fn huge_single_range_updates_previously_tracked_high_regions_with_bounded_work() {
    let mut regions = Regions::default();
    let high = 100_000;
    regions.read(high * REGION_BYTES, 1);
    regions.read(0, (high as usize + 1) * REGION_BYTES as usize);
    let summary = regions.summary();
    assert_eq!(summary.unique_reads, MAX_REGIONS as u64);
    assert_eq!(summary.repeated_reads, 1);
    assert_eq!(regions.untracked_reads, high + 1 - MAX_REGIONS as u64);
    assert_eq!(regions.read_touches, high + 2);
}

#[test]
fn histogram_and_top_regions_are_bounded_and_ordered_by_observed_call_reuse() {
    let mut regions = Regions::default();
    for (id, calls) in [1, 2, 4, 16, 64, 1, 1, 1, 1, 1].into_iter().enumerate() {
        for _ in 0..calls {
            regions.read(id as u64 * REGION_BYTES, 1);
        }
    }
    let summary = regions.summary();
    assert_eq!(summary.read_histogram, [6, 1, 1, 1, 1]);
    let json: serde_json::Value = serde_json::from_str(&regions.json(0, 0, &[0; 15])).unwrap();
    let top = json["regions"]["top"].as_array().unwrap();
    assert_eq!(top.len(), 8);
    assert_eq!(top[0]["id"], 4);
    assert_eq!(top[0]["reads"], 64);
    assert_eq!(top[1]["id"], 3);
}

#[test]
fn different_4k_granules_in_one_64k_region_are_wholly_novel_until_revisited() {
    let mut regions = Regions::default();
    regions.read(0, 1);
    regions.read(GRANULE_BYTES, 1);
    regions.read(GRANULE_BYTES + 99, 1);
    assert_eq!(regions.summary().repeated_reads, 2);
    assert_eq!(regions.granules.wholly_novel_reads, 2);
    assert_eq!(regions.granules.prior_overlap_reads, 1);
    assert_eq!(regions.granules.unknown_reads, 0);
    assert_eq!(regions.summary().read_granules, 2);
    let json: serde_json::Value = serde_json::from_str(&regions.json(0, 0, &[0; 15])).unwrap();
    assert_eq!(json["granules4k"]["bytes"], 4096);
    assert_eq!(json["granules4k"]["tracked"], 2);
    assert_eq!(json["granules4k"]["capacity"], MAX_REGIONS * 16);
    assert_eq!(json["granules4k"]["exact"], true);
}

#[test]
fn successful_provider_writes_affect_only_subsequent_read_classification() {
    reset();
    let mut memory = memory(REGION_BYTES as usize);
    // Provider traffic before the interval is deliberately not eligible history.
    memory.write(0, &[1]).unwrap();
    let turn = begin();
    memory.read(17, &mut [0; 1]).unwrap();
    memory.write(GRANULE_BYTES + 10, &[2]).unwrap();
    memory.read(GRANULE_BYTES + 20, &mut [0; 1]).unwrap();
    memory.write(30, &[3]).unwrap();
    memory.read(40, &mut [0; 1]).unwrap();
    let counts = capture(turn);
    assert_eq!(counts.regions.granules.wholly_novel_reads, 1);
    assert_eq!(counts.regions.granules.prior_overlap_reads, 2);
    let summary = counts.regions.summary();
    assert_eq!(
        (
            summary.read_granules,
            summary.write_granules,
            summary.granule_overlap
        ),
        (2, 2, 2)
    );
}

#[test]
fn five_bytes_crossing_4k_boundary_classify_any_prior_granule_overlap() {
    let mut regions = Regions::default();
    regions.read(GRANULE_BYTES - 2, 5);
    assert_eq!(regions.granules.wholly_novel_reads, 1);
    assert_eq!(regions.summary().read_granules, 2);
    regions.read(2 * GRANULE_BYTES - 2, 5);
    assert_eq!(regions.granules.prior_overlap_reads, 1);
    assert_eq!(regions.summary().read_granules, 3);
    assert_eq!(regions.granules.read_touches, 4);
    assert_eq!(
        regions.crossing_reads, 0,
        "both requests stay within one 64-KiB region"
    );
}

#[test]
fn rejected_provider_write_does_not_pollute_4k_history_for_later_reads() {
    reset();
    let mut memory = memory(GRANULE_BYTES as usize);
    let turn = begin();
    // A failed crossing write includes a valid granule in its rejected range.
    assert!(memory.write(GRANULE_BYTES - 1, &[1, 2]).is_err());
    memory.read(GRANULE_BYTES - 1, &mut [0; 1]).unwrap();
    let counts = capture(turn);
    assert_eq!(counts.regions.granules.wholly_novel_reads, 1);
    assert_eq!(counts.regions.granules.prior_overlap_reads, 0);
    assert_eq!(counts.regions.granules.write_touches, 0);
    assert_eq!(counts.regions.summary().write_granules, 0);
}

#[test]
fn identical_4k_source_is_novel_again_in_each_controller_turn() {
    reset();
    let memory = memory(GRANULE_BYTES as usize);
    for _ in 0..2 {
        let turn = begin();
        memory.read(10, &mut [0; 5]).unwrap();
        let counts = capture(turn);
        assert_eq!(counts.regions.granules.wholly_novel_reads, 1);
        assert_eq!(counts.regions.granules.prior_overlap_reads, 0);
    }
}

#[test]
fn overflow_keeps_known_overlap_certain_and_unknown_history_out_of_novel_reads() {
    let mut regions = Regions::default();
    for id in 0..MAX_REGIONS as u64 {
        regions.write(id * REGION_BYTES, 1);
    }
    let boundary = MAX_REGIONS as u64 * REGION_BYTES;
    regions.read(boundary, 1);
    regions.read(boundary, 1);
    assert_eq!(
        regions.granules.unknown_reads, 2,
        "repeated untracked source remains unknown"
    );
    regions.read(GRANULE_BYTES, 1);
    assert_eq!(
        regions.granules.wholly_novel_reads, 1,
        "a tracked region's other granules keep complete history"
    );
    regions.write(boundary - 1, 1);
    regions.read(boundary - 2, 5);
    assert_eq!(
        regions.granules.prior_overlap_reads, 1,
        "known overlap wins even when the other granule is untracked"
    );
    assert_eq!(regions.granules.unknown_reads, 2);
    assert_eq!(regions.granules.untracked_reads, 3);
    let json: serde_json::Value = serde_json::from_str(&regions.json(0, 0, &[0; 15])).unwrap();
    assert_eq!(json["granules4k"]["exact"], false);
    assert_eq!(json["granules4k"]["wholly_novel_reads"], 1);
    assert_eq!(json["granules4k"]["prior_overlap_reads"], 1);
    assert_eq!(json["granules4k"]["unknown_reads"], 2);
}
