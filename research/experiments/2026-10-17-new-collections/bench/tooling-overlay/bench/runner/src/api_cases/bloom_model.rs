//! Independent host oracle: a dense set of occupied bit positions, not Store
//! pages, radix links or collection code. XXH64's eight-byte path is checked
//! against pinned upstream C vectors; occupancy/FP goldens come from a separate
//! Python set model. See research/.../bench/reference-model/README.md.

const MASK32: u64 = u32::MAX as u64;
const SALTS: [u64; 8] = [
    0x47b6137b, 0x44974d91, 0x8824ad5b, 0xa2b7289d, 0x705495c7, 0x2df1424b, 0x9efc4947, 0x5c6bfb31,
];

fn hash_integer(key: u64) -> u64 {
    let lane = key
        .wrapping_mul(0xc2b2ae3d27d4eb4f)
        .rotate_left(31)
        .wrapping_mul(0x9e3779b185ebca87);
    let mut hash = ((0x27d4eb2f165667c5u64 + 8) ^ lane)
        .rotate_left(27)
        .wrapping_mul(0x9e3779b185ebca87)
        .wrapping_add(0x85ebca77c2b2ae63);
    hash = (hash ^ (hash >> 33)).wrapping_mul(0xc2b2ae3d27d4eb4f);
    hash = (hash ^ (hash >> 29)).wrapping_mul(0x165667b19e3779f9);
    hash ^ (hash >> 32)
}

pub struct Model {
    capacity: u64,
    bits: Vec<bool>,
    blocks: u64,
    occupied: u64,
}
impl Model {
    pub fn empty(capacity: u64) -> Self {
        let blocks = (capacity * 12).div_ceil(256);
        Self {
            capacity,
            bits: vec![false; blocks as usize * 256],
            blocks,
            occupied: 0,
        }
    }
    pub fn populated(capacity: u64) -> Self {
        let mut model = Self::empty(capacity);
        for key in 0..capacity {
            model.insert(key);
        }
        model
    }
    fn positions(&self, key: u64) -> [usize; 8] {
        let mut hash = hash_integer(key);
        hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d049bb133111eb);
        hash ^= hash >> 31;
        let block = ((hash >> 32) * self.blocks) >> 32;
        std::array::from_fn(|lane| {
            let bit = (((hash & MASK32) * SALTS[lane]) & MASK32) >> 27;
            (block * 256 + lane as u64 * 32 + bit) as usize
        })
    }
    pub fn contains(&self, key: u64) -> bool {
        self.positions(key)
            .into_iter()
            .all(|position| self.bits[position])
    }
    pub fn insert(&mut self, key: u64) -> bool {
        let before = self.occupied;
        for position in self.positions(key) {
            if !self.bits[position] {
                self.bits[position] = true;
                self.occupied += 1;
            }
        }
        self.occupied != before
    }
    pub fn info(&self) -> [u64; 5] {
        [
            self.capacity,
            self.blocks * 256,
            self.occupied,
            self.blocks,
            0,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_c_hash_vectors_and_python_occupancy() {
        for (key, hash) in [
            (0u64, 3803688792395291579u64),
            (1u64, 11468921228449061269u64),
            (99u64, 12663767419032247267u64),
            (100u64, 11664213482426085498u64),
            (1100u64, 16673606909579720u64),
            (10000u64, 2886073198908114902u64),
            (100000u64, 7267073034085609490u64),
            (100123u64, 10255392382711063537u64),
            (18446744073709551615u64, 9642548396912002761u64),
        ] {
            assert_eq!(hash_integer(key), hash);
        }
        for (capacity, occupied, positives) in [
            (64, 362, 21),
            (100, 582, 12),
            (1100, 6380, 21),
            (10000, 58480, 15),
            (100000, 583763, 26),
        ] {
            let model = Model::populated(capacity);
            assert_eq!(model.info()[2], occupied);
            assert!((0..capacity).all(|key| model.contains(key)));
            assert_eq!(
                (capacity..capacity + 4096)
                    .filter(|key| model.contains(*key))
                    .count(),
                positives
            );
        }
    }
}
