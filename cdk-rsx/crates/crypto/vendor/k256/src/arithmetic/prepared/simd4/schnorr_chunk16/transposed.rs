// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Public accumulator layout only. No field arithmetic or point formula changes.
use super::super::super::Word;
use super::super::{PublicSimdPoint4, F4};

// Each selected limb remains exactly one source u32 lane. Four consecutive byte
// selectors preserve its bits, including loose limbs with their high bit set.
fn selector(lane: usize) -> u32 {
    debug_assert!(lane < 4);
    0x03020100 + (lane as u32) * 0x04040404
}

/// One public pending queue, with distinct destination IDs. The same plan
/// gathers current rows into lane order and scatters each lane to its own row.
pub(super) struct LanePlan {
    gather: [Word; 4],
    scatter: [Word; 4],
    updates: [u8; 4],
    touched: u8,
    active: u8,
    indices: u16,
}

impl LanePlan {
    #[inline(always)]
    pub(super) fn new(indices: &[usize; 4], count: usize) -> Self {
        debug_assert!(count <= 4);
        let mut gather = [[u32::MAX; 4]; 4];
        let mut scatter = [[u32::MAX; 4]; 4];
        let mut updates = [0u8; 4];
        let mut touched = 0;
        let mut packed = 0;
        for lane in 0..count {
            let index = indices[lane];
            debug_assert!(index < 16);
            let block = index / 4;
            let residue = index % 4;
            debug_assert_eq!(updates[block] & (1 << residue), 0);
            gather[block][lane] = selector(residue);
            scatter[block][residue] = selector(lane);
            updates[block] |= 1 << residue;
            touched |= 1 << block;
            packed |= (index as u16) << (4 * lane);
        }
        Self {
            gather: gather.map(Word::from),
            scatter: scatter.map(Word::from),
            updates,
            touched,
            active: ((1u16 << count) - 1) as u8,
            indices: packed,
        }
    }

    #[inline(always)]
    fn index(&self, lane: usize) -> usize {
        usize::from((self.indices >> (4 * lane)) & 15)
    }
}

/// Sixteen record accumulators remain transposed in four SIMD blocks. Their
/// storage has the same per-coordinate bounds as the established point type.
pub(super) struct Rows {
    blocks: [PublicSimdPoint4; 4],
}

impl Rows {
    pub(super) fn identity() -> Self {
        Self {
            blocks: [PublicSimdPoint4::identity(); 4],
        }
    }

    #[inline(always)]
    pub(super) fn block(&self, index: usize) -> &PublicSimdPoint4 {
        &self.blocks[index]
    }

    #[inline(always)]
    pub(super) fn double(&mut self, len: usize) {
        // Fixed block addresses let the compiler forward field results into the
        // retained layout instead of unpacking/repacking sixteen scalar rows.
        self.blocks[0] = self.blocks[0].double();
        if len > 4 {
            self.blocks[1] = self.blocks[1].double();
        }
        if len > 8 {
            self.blocks[2] = self.blocks[2].double();
        }
        if len > 12 {
            self.blocks[3] = self.blocks[3].double();
        }
    }

    #[inline(always)]
    pub(super) fn gather(&self, plan: &LanePlan) -> PublicSimdPoint4 {
        if plan.active == 0 {
            return PublicSimdPoint4::identity();
        }
        let first = plan.touched.trailing_zeros() as usize;
        let source = &self.blocks[first];
        let mut x = F4(core::array::from_fn(|i| {
            source.x.0[i].swizzle_lanes(plan.gather[first])
        }));
        let mut y = F4(core::array::from_fn(|i| {
            source.y.0[i].swizzle_lanes(plan.gather[first])
        }));
        let mut z = F4(core::array::from_fn(|i| {
            source.z.0[i].swizzle_lanes(plan.gather[first])
        }));
        for block in first + 1..4 {
            if plan.updates[block] == 0 {
                continue;
            }
            let source = &self.blocks[block];
            for i in 0..10 {
                x.0[i] = x.0[i] | source.x.0[i].swizzle_lanes(plan.gather[block]);
                y.0[i] = y.0[i] | source.y.0[i].swizzle_lanes(plan.gather[block]);
                z.0[i] = z.0[i] | source.z.0[i].swizzle_lanes(plan.gather[block]);
            }
        }
        if plan.active != 15 {
            // Swizzles zero inactive X/Z and all other Y limbs; restore the
            // canonical identity's low Y limb in each padded inactive lane.
            y.0[0] = y.0[0] | (Word::mask(!plan.active & 15) & Word::splat(1));
        }
        let mut infinity = !plan.active & 15;
        for lane in 0..4 {
            if plan.active & (1 << lane) != 0 {
                let index = plan.index(lane);
                infinity |= ((self.blocks[index / 4].infinity >> (index % 4)) & 1) << lane;
            }
        }
        PublicSimdPoint4 { x, y, z, infinity }
    }

    #[inline(always)]
    pub(super) fn scatter(&mut self, plan: &LanePlan, result: &PublicSimdPoint4) {
        for block in 0..4 {
            if plan.updates[block] == 0 {
                continue;
            }
            let mask = Word::mask(plan.updates[block]);
            for i in 0..10 {
                self.blocks[block].x.0[i] = Word::select(
                    self.blocks[block].x.0[i],
                    result.x.0[i].swizzle_lanes(plan.scatter[block]),
                    mask,
                );
                self.blocks[block].y.0[i] = Word::select(
                    self.blocks[block].y.0[i],
                    result.y.0[i].swizzle_lanes(plan.scatter[block]),
                    mask,
                );
                self.blocks[block].z.0[i] = Word::select(
                    self.blocks[block].z.0[i],
                    result.z.0[i].swizzle_lanes(plan.scatter[block]),
                    mask,
                );
            }
        }
        for lane in 0..4 {
            if plan.active & (1 << lane) != 0 {
                let index = plan.index(lane);
                let mask = 1 << (index % 4);
                let target = &mut self.blocks[index / 4].infinity;
                *target = (*target & !mask) | (((result.infinity >> lane) & 1) << (index % 4));
            }
        }
    }
}
