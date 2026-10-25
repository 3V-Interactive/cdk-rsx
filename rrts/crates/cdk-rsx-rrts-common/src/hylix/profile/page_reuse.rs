//! Bounded per-controller-turn observations of physical provider requests.
//! This table is diagnostic heap state, never stable state or a page-fee model.
use std::fmt::Write;

pub(super) const REGION_BYTES: u64 = 65_536;
pub(super) const MAX_REGIONS: usize = 4096;
pub(super) const GRANULE_BYTES: u64 = 4096;
const GRANULES_PER_REGION: u64 = REGION_BYTES / GRANULE_BYTES;
const SLOTS: usize = MAX_REGIONS * 2;
const TOP: usize = 8;
const EMPTY: u64 = u64::MAX;

#[derive(Clone, Copy)]
struct Region {
    id: u64,
    reads: u64,
    writes: u64,
    read_granules: u16,
    write_granules: u16,
}
// Two masks reuse each tracked region's identity: no second table or full-size
// initialization. Padding adds 8 bytes/slot, 64 KiB total over the 64-KiB-only
// observer. Each bit describes one absolute aligned 4-KiB granule.
const _: () = assert!(core::mem::size_of::<Region>() == 32);
impl Default for Region {
    fn default() -> Self {
        Self {
            id: EMPTY,
            reads: 0,
            writes: 0,
            read_granules: 0,
            write_granules: 0,
        }
    }
}

pub(super) struct Regions {
    slots: Box<[Region]>,
    tracked: usize,
    pub(super) read_touches: u64,
    pub(super) write_touches: u64,
    pub(super) untracked_reads: u64,
    pub(super) untracked_writes: u64,
    pub(super) crossing_reads: u64,
    pub(super) crossing_writes: u64,
    pub(super) zero_reads: u64,
    pub(super) zero_writes: u64,
    pub(super) granules: Granules,
}
impl Default for Regions {
    fn default() -> Self {
        Self {
            slots: vec![Region::default(); SLOTS].into_boxed_slice(),
            tracked: 0,
            read_touches: 0,
            write_touches: 0,
            untracked_reads: 0,
            untracked_writes: 0,
            crossing_reads: 0,
            crossing_writes: 0,
            zero_reads: 0,
            zero_writes: 0,
            granules: Granules::default(),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    pub(super) unique_reads: u64,
    pub(super) unique_writes: u64,
    pub(super) repeated_reads: u64,
    pub(super) repeated_writes: u64,
    pub(super) overlap: u64,
    // Region counts in touch buckets: 1, 2..3, 4..15, 16..63, >=64.
    pub(super) read_histogram: [u64; 5],
    pub(super) write_histogram: [u64; 5],
    pub(super) read_granules: u64,
    pub(super) write_granules: u64,
    pub(super) granule_overlap: u64,
}

#[derive(Default)]
pub(super) struct Granules {
    pub(super) read_touches: u64,
    pub(super) write_touches: u64,
    pub(super) untracked_reads: u64,
    pub(super) untracked_writes: u64,
    pub(super) wholly_novel_reads: u64,
    pub(super) prior_overlap_reads: u64,
    pub(super) unknown_reads: u64,
}

impl Regions {
    pub(super) fn read(&mut self, at: u64, len: usize) {
        self.touch(at, len, false);
    }
    pub(super) fn write(&mut self, at: u64, len: usize) {
        self.touch(at, len, true);
    }

    fn slot(&mut self, id: u64) -> &mut Region {
        // Absolute 64-KiB region IDs have useful low bits; avalanche so distant
        // allocator runs do not form long clusters. At most half the table fills.
        let mut hash = id;
        hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d049bb133111eb);
        hash ^= hash >> 31;
        let mut at = hash as usize & (SLOTS - 1);
        while self.slots[at].id != EMPTY && self.slots[at].id != id {
            at = (at + 1) & (SLOTS - 1);
        }
        &mut self.slots[at]
    }

    fn add(region: &mut Region, write: bool, mask: u16) -> bool {
        let prior_overlap = (region.read_granules | region.write_granules) & mask != 0;
        if write {
            region.writes += 1;
            region.write_granules |= mask;
        } else {
            region.reads += 1;
            region.read_granules |= mask;
        }
        prior_overlap
    }

    fn touch(&mut self, at: u64, len: usize, write: bool) {
        if len == 0 {
            if write {
                self.zero_writes += 1;
            } else {
                self.zero_reads += 1;
            }
            return;
        }
        // Called only after a successful provider request: its range fits u64.
        let first = at / REGION_BYTES;
        let end = at
            .checked_add(len as u64 - 1)
            .expect("accepted provider range");
        let last = end / REGION_BYTES;
        let touches = last - first + 1;
        let first_granule = at / GRANULE_BYTES;
        let last_granule = end / GRANULE_BYTES;
        let granule_touches = last_granule - first_granule + 1;
        if write {
            self.write_touches += touches;
            self.crossing_writes += u64::from(first != last);
        } else {
            self.read_touches += touches;
            self.crossing_reads += u64::from(first != last);
        }
        let mut observed = 0;
        let mut observed_granules = 0;
        let mut prior_overlap = false;
        if touches <= MAX_REGIONS as u64 {
            for id in first..=last {
                let can_insert = self.tracked < MAX_REGIONS;
                let region = self.slot(id);
                if region.id == EMPTY {
                    if !can_insert {
                        continue;
                    }
                    region.id = id;
                    let mask = granule_mask(id, first_granule, last_granule);
                    prior_overlap |= Self::add(region, write, mask);
                    observed_granules += u64::from(mask.count_ones());
                    self.tracked += 1;
                } else {
                    let mask = granule_mask(id, first_granule, last_granule);
                    prior_overlap |= Self::add(region, write, mask);
                    observed_granules += u64::from(mask.count_ones());
                }
                observed += 1;
            }
        } else {
            // A huge single request must not trigger an unbounded page walk.
            // Update known regions, then admit a bounded prefix into free slots.
            for region in self.slots.iter_mut() {
                if (first..=last).contains(&region.id) {
                    let mask = granule_mask(region.id, first_granule, last_granule);
                    prior_overlap |= Self::add(region, write, mask);
                    observed_granules += u64::from(mask.count_ones());
                    observed += 1;
                }
            }
            let mut id = first;
            while self.tracked < MAX_REGIONS {
                let region = self.slot(id);
                if region.id == EMPTY {
                    region.id = id;
                    let mask = granule_mask(id, first_granule, last_granule);
                    prior_overlap |= Self::add(region, write, mask);
                    observed_granules += u64::from(mask.count_ones());
                    self.tracked += 1;
                    observed += 1;
                }
                id += 1;
            }
        }
        if write {
            self.untracked_writes += touches - observed;
            self.granules.write_touches += granule_touches;
            self.granules.untracked_writes += granule_touches - observed_granules;
        } else {
            self.untracked_reads += touches - observed;
            self.granules.read_touches += granule_touches;
            self.granules.untracked_reads += granule_touches - observed_granules;
            // Classify against history before this successful request. A known
            // overlap remains certain even when another part is untracked.
            // Without one, an untracked part prevents a novelty claim.
            if prior_overlap {
                self.granules.prior_overlap_reads += 1;
            } else if granule_touches != observed_granules {
                self.granules.unknown_reads += 1;
            } else {
                self.granules.wholly_novel_reads += 1;
            }
        }
    }

    pub(super) fn exact(&self) -> bool {
        self.untracked_reads == 0 && self.untracked_writes == 0
    }

    pub(super) fn summary(&self) -> Summary {
        let mut summary = Summary::default();
        for region in self.slots.iter().filter(|region| region.id != EMPTY) {
            if region.reads != 0 {
                summary.unique_reads += 1;
                summary.repeated_reads += region.reads - 1;
                summary.read_histogram[bucket(region.reads)] += 1;
            }
            if region.writes != 0 {
                summary.unique_writes += 1;
                summary.repeated_writes += region.writes - 1;
                summary.write_histogram[bucket(region.writes)] += 1;
            }
            summary.overlap += u64::from(region.reads != 0 && region.writes != 0);
            summary.read_granules += u64::from(region.read_granules.count_ones());
            summary.write_granules += u64::from(region.write_granules.count_ones());
            summary.granule_overlap +=
                u64::from((region.read_granules & region.write_granules).count_ones());
        }
        summary
    }

    pub(super) fn json(&self, turn: u32, instructions: u64, values: &[u64; 15]) -> String {
        let summary = self.summary();
        let mut top = [Region::default(); TOP];
        for region in self.slots.iter().filter(|region| region.id != EMPTY) {
            if let Some(at) = top.iter().position(|old| {
                let total = region.reads + region.writes;
                let old_total = old.reads + old.writes;
                total > old_total || (total == old_total && region.id < old.id)
            }) {
                top.copy_within(at..TOP - 1, at + 1);
                top[at] = *region;
            }
        }
        let mut out = format!(
            "{{\"stable_turn\":{turn},\"scope\":\"controller_turn\",\"instructions\":{instructions},\"storage\":{{\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{},\"allocations\":{},\"allocated_bytes\":{},\"frees\":{},\"resizes\":{},\"lengths\":{}}},\"api\":{{\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{},\"zero_reads\":{},\"zero_writes\":{},\"growths\":{},\"grown_pages\":{}}},\"regions\":{{\"bytes\":{REGION_BYTES},\"capacity\":{MAX_REGIONS},\"tracked\":{},\"exact\":{},\"read_touches\":{},\"write_touches\":{},\"untracked_read_touches\":{},\"untracked_write_touches\":{},\"unique_read\":{},\"unique_write\":{},\"repeated_read_touches\":{},\"repeated_write_touches\":{},\"read_write_overlap\":{},\"crossing_reads\":{},\"crossing_writes\":{},\"read_histogram\":{:?},\"write_histogram\":{:?},\"top\":[",
            values[0],
            values[1],
            values[2],
            values[3],
            values[8],
            values[9],
            values[10],
            values[11],
            values[12],
            values[4],
            values[5],
            values[6],
            values[7],
            self.zero_reads,
            self.zero_writes,
            values[13],
            values[14],
            self.tracked,
            self.exact(),
            self.read_touches,
            self.write_touches,
            self.untracked_reads,
            self.untracked_writes,
            summary.unique_reads,
            summary.unique_writes,
            summary.repeated_reads,
            summary.repeated_writes,
            summary.overlap,
            self.crossing_reads,
            self.crossing_writes,
            summary.read_histogram,
            summary.write_histogram,
        );
        for (index, region) in top.iter().filter(|region| region.id != EMPTY).enumerate() {
            if index != 0 {
                out.push(',');
            }
            write!(
                out,
                "{{\"id\":{},\"reads\":{},\"writes\":{}}}",
                region.id, region.reads, region.writes
            )
            .unwrap();
        }
        write!(out,
            "]}},\"granules4k\":{{\"bytes\":{GRANULE_BYTES},\"capacity\":{},\"tracked\":{},\"exact\":{},\"read_touches\":{},\"write_touches\":{},\"untracked_read_touches\":{},\"untracked_write_touches\":{},\"unique_read\":{},\"unique_write\":{},\"read_write_overlap\":{},\"wholly_novel_reads\":{},\"prior_overlap_reads\":{},\"unknown_reads\":{}}}}}",
            MAX_REGIONS as u64 * GRANULES_PER_REGION,
            summary.read_granules + summary.write_granules - summary.granule_overlap,
            self.granules.untracked_reads == 0 && self.granules.untracked_writes == 0,
            self.granules.read_touches, self.granules.write_touches,
            self.granules.untracked_reads, self.granules.untracked_writes,
            summary.read_granules, summary.write_granules, summary.granule_overlap,
            self.granules.wholly_novel_reads, self.granules.prior_overlap_reads, self.granules.unknown_reads,
        ).unwrap();
        out
    }
}

fn granule_mask(region: u64, first: u64, last: u64) -> u16 {
    let base = region * GRANULES_PER_REGION;
    let start = first.saturating_sub(base);
    let end = (last - base).min(GRANULES_PER_REGION - 1);
    (((1u32 << (end - start + 1)) - 1) << start) as u16
}

fn bucket(touches: u64) -> usize {
    match touches {
        1 => 0,
        2..=3 => 1,
        4..=15 => 2,
        16..=63 => 3,
        _ => 4,
    }
}
