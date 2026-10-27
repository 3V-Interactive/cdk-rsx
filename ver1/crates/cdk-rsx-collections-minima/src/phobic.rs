// SPDX-License-Identifier: Apache-2.0
//! PHOBIC minimal perfect hashing with optimized buckets and interleaved seeds.
//!
//! Hermann, Lehmann, Pibiri, Sanders and Walzer, *PHOBIC: Perfect Hashing with
//! Optimized Bucket Sizes and Interleaved Coding*, arXiv:2404.18497v1,
//! 29 April 2024: <https://arxiv.org/abs/2404.18497>. CPU reference reviewed at
//! `jermp/pthash`, phobic revision `e626b424f04fb93a4049cf5e66ebe08734feab2b`.
//! See `phobic-NOTICE` for its MIT license and provenance.
//!
//! This implementation retains PHOBIC's essential components: small independent
//! partitions, the optimized perturbed beta bucket distribution, descending-size
//! bucket placement using seeds p=s*m+d, and one separately bit-packed Compact
//! encoder for each bucket position across **all** partitions. It is not an
//! ordinary hash table. Every original key is independently rehashed and the
//! compressed representation verified collision-free before publication.
//!
//! Fixed source parameters are expected partition size P=256, lambda=4 and
//! epsilon=lambda/(5*sqrt(P))=.05. A frozen Q32 table with 2048 intervals
//! approximates beta_epsilon(x)=x+.95*(1-x)*ln(1-x), with exact integer
//! interpolation. No platform logarithm is evaluated at construction/query.
//! The reference uses floating-point tabulation and other hash functions.
//!
//! Output is a permutation of 0..n for the build keys. Nonmembers may map to
//! arbitrary occupied indices; `Some` does not establish membership. Partition
//! offsets and the 64 column descriptors are retained metadata, not compressed
//! as in the paper. Stable payload contains only the truly bit-packed seeds.
//! Whole-block minima, retained metadata and workspace must be counted when
//! comparing this representation to the paper's succinct implementation.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("phobic.rs");

use crate::hash::{XXH64_POLICY, Xxh64Word, xxh64};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
use core::marker::PhantomData;

type RetainedVec<T> = std::vec::Vec<T, Nyxus>;
const EXPECTED_PARTITION: usize = 256;
const BUCKETS: usize = 64;
const BUCKET_DOMAIN: u64 = 0x7fb2_4e91_01ce_664d;
const PLACEMENT_DOMAIN: u64 = 0xd140_9e57_8e16_aa4b;

/// Include this policy and the concrete key contract in owning admission.
pub const PHOBIC_POLICY: [u8; 32] = crate::contract(
    "MinimaPHOBIC/P256-lambda4-epsilon0.05/Q32-beta2048/interleaved-Compact/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

#[derive(Clone, Copy, Debug)]
pub struct PhobicBuildConfig {
    pub max_entries: usize,
    pub max_partitions: u32,
    pub max_partition_entries: u32,
    /// Exclusive upper bound on the pilot p=s*m+d considered per bucket.
    pub max_pilot: u32,
    /// Total candidate key checks, including salted-coordinate construction.
    pub max_key_checks: u64,
    /// Admitted extra vector backing upper bound: 17*n + 8*64*partitions +
    /// 8*(partitions+1) + 5*max_partition_entries. Excludes input Vec,
    /// allocator overhead, fixed stack and the node workspace. Includes the
    /// retained prefix backing while it is copied from transient scratch.
    pub max_work_bytes: usize,
    pub seed: u64,
}
impl Default for PhobicBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 1_048_576,
            max_partitions: 4096,
            max_partition_entries: 1024,
            max_pilot: 1_048_576,
            max_key_checks: 256 * 1024 * 1024,
            max_work_bytes: 64 * 1024 * 1024,
            seed: 0x7068_6f62_6963_3234,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhobicBuildError {
    InvalidConfig,
    Capacity,
    WorkLimit,
    DuplicateKey,
    /// Canonical distinct keys share the placement hash. This hash family
    /// cannot separate them; reject rather than publish a collision.
    HashCollision,
    PilotExhausted {
        partition: u32,
        bucket: u8,
    },
    Storage(Error),
}
impl From<Error> for PhobicBuildError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}
impl core::fmt::Display for PhobicBuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PhobicBuildError {}
pub type PhobicBuildResult<T> = core::result::Result<T, PhobicBuildError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhobicBuildStats {
    pub entries: u64,
    pub partitions: u32,
    pub max_partition_entries: u32,
    pub seed_bits: u64,
    pub seed_bytes: u64,
    pub raw_seed_bytes: u64,
    pub retained_prefix_bytes: usize,
    pub column_metadata_bytes: usize,
    pub key_checks: u64,
    pub work_bytes: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Column {
    bit_offset: u64,
    width: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    base: u64,
    partition: u32,
    bucket: u32,
}
const _: () = assert!(core::mem::size_of::<Entry>() == 16);

/// Move-only Nyxus descriptor; original keys and construction vectors are not
/// retained. Seeds are compressed stable payload; offsets are retained data.
#[repr(C)]
pub struct FrozenPhobic<K: FixedKey> {
    collection: Collection,
    offsets: RetainedVec<u32>,
    columns: [Column; BUCKETS],
    seed: u64,
    seed_bits: u64,
    key_checks: u64,
    work_bytes: usize,
    entries: u32,
    partitions: u32,
    max_partition_entries: u32,
    key: PhantomData<fn() -> K>,
}
// SAFETY: Collection and the Nyxus prefix Vec contain the complete ownership.
// Columns and other fields are inline data; no K/provider/loan is persisted.
unsafe impl<K: FixedKey> NyxusData for FrozenPhobic<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey> FrozenPhobic<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaFrozenPhobic/FixedKey/v1",
        &[],
        &[PHOBIC_POLICY, K::CONTRACT],
    );

    /// Consume the complete static key set. Reject duplicates and every finite
    /// limit before publication. No geometry growth or unbounded seed retry.
    /// A provider write failure traps and relies on IC rollback.
    pub fn build(
        storage: &mut dyn Storage,
        mut keys: Vec<K>,
        config: PhobicBuildConfig,
        workspace: &mut Workspace,
    ) -> PhobicBuildResult<Self> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "PHOBIC key exceeds workspace");
        }
        if config.max_pilot == 0
            || config.max_partition_entries == 0
            || config.max_partition_entries > 65536
        {
            return Err(PhobicBuildError::InvalidConfig);
        }
        if keys.len() > config.max_entries || keys.len() > u32::MAX as usize {
            return Err(PhobicBuildError::Capacity);
        }
        let partitions = keys.len().div_ceil(EXPECTED_PARTITION) as u32;
        if partitions > config.max_partitions {
            return Err(PhobicBuildError::Capacity);
        }
        let work_bytes = work_bytes(keys.len(), partitions, config.max_partition_entries)?;
        if work_bytes > config.max_work_bytes {
            return Err(PhobicBuildError::WorkLimit);
        }
        keys.sort_unstable();
        if keys.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(PhobicBuildError::DuplicateKey);
        }
        let mut records = reserved(keys.len())?;
        for key in &keys {
            records.push(hash_entry(key, config.seed, partitions, workspace));
        }
        records.sort_unstable_by_key(|entry| entry.base);
        if records.windows(2).any(|pair| pair[0].base == pair[1].base) {
            return Err(PhobicBuildError::HashCollision);
        }
        records.sort_unstable_by_key(|entry| (entry.partition, entry.bucket, entry.base));
        let mut prefix = zeroed(partitions as usize + 1, 0u32)?;
        for record in &records {
            prefix[record.partition as usize + 1] += 1;
        }
        let mut largest = 0;
        for partition in 0..partitions as usize {
            let count = prefix[partition + 1];
            largest = largest.max(count);
            if count > config.max_partition_entries {
                return Err(PhobicBuildError::Capacity);
            }
            prefix[partition + 1] += prefix[partition];
        }
        let mut seeds = zeroed(partitions as usize * BUCKETS, 0u32)?;
        let mut occupied = zeroed(largest as usize, 0u8)?;
        let mut positions = reserved::<u32>(largest as usize)?;
        let mut checks = 0;
        for partition in 0..partitions {
            let slice = &records
                [prefix[partition as usize] as usize..prefix[partition as usize + 1] as usize];
            let size = slice.len() as u32;
            if size == 0 {
                continue;
            }
            occupied[..size as usize].fill(0);
            let mut boundaries = [0usize; BUCKETS + 1];
            for record in slice {
                boundaries[record.bucket as usize + 1] += 1;
            }
            for i in 1..=BUCKETS {
                boundaries[i] += boundaries[i - 1];
            }
            let mut order = core::array::from_fn::<_, BUCKETS, _>(|i| i);
            order.sort_unstable_by_key(|&bucket| {
                (
                    core::cmp::Reverse(boundaries[bucket + 1] - boundaries[bucket]),
                    bucket,
                )
            });
            let mut next_free = 0;
            for bucket in order {
                let bucket_keys = &slice[boundaries[bucket]..boundaries[bucket + 1]];
                if bucket_keys.is_empty() {
                    continue;
                }
                let pilot = find_pilot(
                    bucket_keys,
                    size,
                    &mut occupied[..size as usize],
                    &mut positions,
                    &mut next_free,
                    config,
                    &mut checks,
                )
                .ok_or(PhobicBuildError::PilotExhausted {
                    partition,
                    bucket: bucket as u8,
                })??;
                seeds[bucket * partitions as usize + partition as usize] = pilot;
            }
        }
        let mut columns = [Column::default(); BUCKETS];
        let mut seed_bits = 0u64;
        for (bucket, column) in columns.iter_mut().enumerate() {
            let maximum = seeds[bucket * partitions as usize..(bucket + 1) * partitions as usize]
                .iter()
                .copied()
                .max()
                .unwrap_or(0);
            let width = (32 - maximum.leading_zeros()) as u8;
            *column = Column {
                bit_offset: seed_bits,
                width,
            };
            seed_bits += u64::from(width) * u64::from(partitions);
        }
        let mut encoded = zeroed(seed_bits.div_ceil(8) as usize, 0u8)?;
        for (bucket, column) in columns.iter().enumerate() {
            for partition in 0..partitions {
                pack(
                    &mut encoded,
                    column.bit_offset + u64::from(partition) * u64::from(column.width),
                    column.width,
                    seeds[bucket * partitions as usize + partition as usize],
                );
            }
        }
        // Verify the actual compressed stream, independently re-encoding every
        // original key, not just trusting raw-seed placement bookkeeping.
        let mut seen = zeroed(keys.len(), 0u8)?;
        for key in &keys {
            let entry = hash_entry(key, config.seed, partitions, workspace);
            let size = prefix[entry.partition as usize + 1] - prefix[entry.partition as usize];
            let column = columns[entry.bucket as usize];
            let pilot = unpack(
                &encoded,
                column.bit_offset + u64::from(entry.partition) * u64::from(column.width),
                column.width,
            );
            let index = prefix[entry.partition as usize] + position(entry.base, pilot, size);
            assert_eq!(seen[index as usize], 0, "PHOBIC compressed index collision");
            seen[index as usize] = 1;
        }
        let mut offsets = RetainedVec::new_in(Nyxus);
        offsets
            .try_reserve_exact(prefix.len())
            .map_err(|_| PhobicBuildError::WorkLimit)?;
        offsets.extend_from_slice(&prefix);
        let mut collection = Collection::new(storage)?;
        collection.ensure_nodes(storage, (encoded.len() as u64).div_ceil(NODE_BYTES as u64))?;
        // The verified stream already has its final byte representation. The
        // owner splits physical block crossings and leaves its zeroed tail.
        collection
            .write_at(storage, 0, &encoded)
            .unwrap_or_else(|error| panic!("PHOBIC stable write failed: {error}"));
        Ok(Self {
            collection,
            offsets,
            columns,
            seed: config.seed,
            seed_bits,
            key_checks: checks,
            work_bytes,
            entries: keys.len() as u32,
            partitions,
            max_partition_entries: largest,
            key: PhantomData,
        })
    }

    pub fn replace(
        &mut self,
        storage: &mut dyn Storage,
        keys: Vec<K>,
        config: PhobicBuildConfig,
        workspace: &mut Workspace,
    ) -> PhobicBuildResult<()> {
        self.collection.validate(storage)?;
        *self = Self::build(storage, keys, config, workspace)?;
        Ok(())
    }
    /// Minimal collision-free index for build keys. `None` means the selected
    /// partition is empty. `Some` is NOT membership evidence for unknown keys.
    /// Fetches at most five encoded bytes, with no stable header or cache.
    pub fn index(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<Option<u64>> {
        if self.entries == 0 {
            self.collection.validate(storage)?;
            return Ok(None);
        }
        let entry = hash_entry(key, self.seed, self.partitions, workspace);
        let low = self.offsets[entry.partition as usize];
        let size = self.offsets[entry.partition as usize + 1] - low;
        if size == 0 {
            self.collection.validate(storage)?;
            return Ok(None);
        }
        let column = self.columns[entry.bucket as usize];
        let bit = column.bit_offset + u64::from(entry.partition) * u64::from(column.width);
        let pilot = if column.width == 0 {
            self.collection.validate(storage)?;
            0
        } else {
            let count = ((bit % 8 + u64::from(column.width)).div_ceil(8)) as usize;
            let bytes = &mut workspace.bytes_mut()[..count];
            let first = count.min(NODE_BYTES - (bit / 8 % NODE_BYTES as u64) as usize);
            self.collection
                .read_at(storage, bit / 8, &mut bytes[..first])?;
            if first < count {
                self.collection
                    .read_at(storage, bit / 8 + first as u64, &mut bytes[first..])?;
            }
            unpack(bytes, bit % 8, column.width)
        };
        Ok(Some(u64::from(low + position(entry.base, pilot, size))))
    }
    pub const fn len(&self) -> u64 {
        self.entries as u64
    }
    pub const fn is_empty(&self) -> bool {
        self.entries == 0
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }
    pub const fn seed_bytes(&self) -> u64 {
        self.seed_bits.div_ceil(8)
    }
    pub fn stats(&self) -> PhobicBuildStats {
        PhobicBuildStats {
            entries: self.len(),
            partitions: self.partitions,
            max_partition_entries: self.max_partition_entries,
            seed_bits: self.seed_bits,
            seed_bytes: self.seed_bytes(),
            raw_seed_bytes: u64::from(self.partitions) * BUCKETS as u64 * 4,
            retained_prefix_bytes: self.offsets.capacity() * 4,
            column_metadata_bytes: core::mem::size_of_val(&self.columns),
            key_checks: self.key_checks,
            work_bytes: self.work_bytes,
        }
    }
}
fn work_bytes(entries: usize, partitions: u32, max_partition: u32) -> PhobicBuildResult<usize> {
    entries
        .checked_mul(17)
        .and_then(|n| n.checked_add(partitions as usize * BUCKETS * 8))
        .and_then(|n| n.checked_add((partitions as usize + 1) * 8))
        .and_then(|n| n.checked_add(max_partition as usize * 5))
        .ok_or(PhobicBuildError::WorkLimit)
}
fn reserved<T>(len: usize) -> PhobicBuildResult<Vec<T>> {
    let mut out = Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| PhobicBuildError::WorkLimit)?;
    Ok(out)
}
fn zeroed<T: Copy>(len: usize, value: T) -> PhobicBuildResult<Vec<T>> {
    let mut out = reserved(len)?;
    out.resize(len, value);
    Ok(out)
}
fn hash_entry<K: FixedKey>(
    key: &K,
    seed: u64,
    partitions: u32,
    workspace: &mut Workspace,
) -> Entry {
    let bytes = &mut workspace.bytes_mut()[..K::WIDTH];
    key.encode(bytes);
    let seeds = [seed ^ PLACEMENT_DOMAIN, seed, seed ^ BUCKET_DOMAIN];
    let [base, partition_hash, bucket_hash] = if K::WIDTH == 8 {
        let hash = Xxh64Word::new(u64::from_le_bytes((&*bytes).try_into().unwrap()));
        seeds.map(|seed| hash.hash(seed))
    } else {
        seeds.map(|seed| xxh64(bytes, seed))
    };
    Entry {
        base,
        partition: ((u128::from(partition_hash) * u128::from(partitions)) >> 64) as u32,
        bucket: bucket(bucket_hash),
    }
}
fn bucket(hash: u64) -> u32 {
    let x = (hash >> 32) as u32;
    let knot = (x >> 21) as usize;
    let fraction = u64::from(x & ((1 << 21) - 1));
    let low = u64::from(BETA_Q32[knot]);
    let high = u64::from(BETA_Q32[knot + 1]);
    let y = low + ((high - low) * fraction >> 21);
    ((y * BUCKETS as u64) >> 32) as u32
}
fn mixed(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}
fn initial(base: u64, salt: u32, size: u32) -> u32 {
    ((u128::from(mixed(base.wrapping_add(u64::from(salt)))) * u128::from(size)) >> 64) as u32
}
fn position(base: u64, pilot: u32, size: u32) -> u32 {
    (initial(base, pilot / size, size) + pilot % size) % size
}
fn charge(checks: &mut u64, limit: u64) -> PhobicBuildResult<()> {
    if *checks == limit {
        return Err(PhobicBuildError::WorkLimit);
    }
    *checks += 1;
    Ok(())
}
fn find_pilot(
    keys: &[Entry],
    size: u32,
    occupied: &mut [u8],
    positions: &mut Vec<u32>,
    next_free: &mut usize,
    config: PhobicBuildConfig,
    checks: &mut u64,
) -> Option<PhobicBuildResult<u32>> {
    if keys.len() == 1 {
        if let Err(error) = charge(checks, config.max_key_checks) {
            return Some(Err(error));
        }
        while occupied[*next_free] != 0 {
            *next_free += 1;
        }
        let first = initial(keys[0].base, 0, size);
        let displacement = (*next_free as u32 + size - first) % size;
        if displacement >= config.max_pilot {
            return None;
        }
        occupied[*next_free] = 1;
        return Some(Ok(displacement));
    }
    for salt in 0..=(config.max_pilot - 1) / size {
        positions.clear();
        for key in keys {
            if let Err(error) = charge(checks, config.max_key_checks) {
                return Some(Err(error));
            }
            positions.push(initial(key.base, salt, size));
        }
        positions.sort_unstable();
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            continue;
        }
        let remaining =
            config.max_pilot - u32::try_from(u64::from(salt) * u64::from(size)).unwrap();
        for displacement in 0..size.min(remaining) {
            let mut clear = true;
            for &base in positions.iter() {
                if let Err(error) = charge(checks, config.max_key_checks) {
                    return Some(Err(error));
                }
                if occupied[((base + displacement) % size) as usize] != 0 {
                    clear = false;
                    break;
                }
            }
            if clear {
                for &base in positions.iter() {
                    occupied[((base + displacement) % size) as usize] = 1;
                }
                return Some(Ok(salt * size + displacement));
            }
        }
    }
    None
}
fn pack(out: &mut [u8], bit: u64, width: u8, value: u32) {
    if width == 0 {
        return;
    }
    let shifted = u64::from(value) << (bit % 8);
    let at = (bit / 8) as usize;
    let count = (bit % 8 + u64::from(width)).div_ceil(8) as usize;
    for offset in 0..count {
        out[at + offset] |= (shifted >> (8 * offset)) as u8;
    }
}
fn unpack(bytes: &[u8], bit: u64, width: u8) -> u32 {
    if width == 0 {
        return 0;
    }
    let at = (bit / 8) as usize;
    let count = (bit % 8 + u64::from(width)).div_ceil(8) as usize;
    let mut word = 0u64;
    for offset in 0..count {
        word |= u64::from(bytes[at + offset]) << (8 * offset);
    }
    ((word >> (bit % 8)) & ((1u64 << width) - 1)) as u32
}

// floor(2^32 * [x + (19/20)*(1-x)*ln(1-x)]) at x=i/2048,
// clamped to u32::MAX at x=1. Generated with Python decimal precision80,
// ROUND_FLOOR. This complete source table is the encoder contract.
const BETA_Q32: [u32; 2049] = [
    0, 105344, 211661, 318952, 427217, 536457, 646673, 757864, 870031, 983174, 1097295, 1212393,
    1328470, 1445524, 1563558, 1682572, 1802565, 1923539, 2045494, 2168430, 2292348, 2417248,
    2543132, 2669999, 2797849, 2926684, 3056504, 3187309, 3319100, 3451877, 3585641, 3720392,
    3856131, 3992858, 4130574, 4269279, 4408974, 4549659, 4691335, 4834002, 4977660, 5122311,
    5267954, 5414591, 5562221, 5710846, 5860465, 6011079, 6162689, 6315295, 6468898, 6623498,
    6779095, 6935691, 7093285, 7251879, 7411472, 7572065, 7733659, 7896254, 8059850, 8224449,
    8390051, 8556655, 8724264, 8892876, 9062494, 9233116, 9404744, 9577378, 9751019, 9925668,
    10101324, 10277988, 10455661, 10634343, 10814035, 10994738, 11176451, 11359175, 11542912,
    11727660, 11913422, 12100197, 12287985, 12476788, 12666607, 12857440, 13049290, 13242156,
    13436039, 13630939, 13826858, 14023795, 14221751, 14420726, 14620722, 14821739, 15023777,
    15226836, 15430917, 15636022, 15842149, 16049301, 16257476, 16466677, 16676903, 16888155,
    17100433, 17313738, 17528071, 17743431, 17959821, 18177239, 18395687, 18615165, 18835674,
    19057214, 19279785, 19503389, 19728026, 19953696, 20180400, 20408138, 20636912, 20866721,
    21097566, 21329447, 21562366, 21796322, 22031316, 22267350, 22504422, 22742534, 22981687,
    23221881, 23463116, 23705393, 23948712, 24193075, 24438481, 24684931, 24932427, 25180967,
    25430553, 25681186, 25932865, 26185592, 26439367, 26694191, 26950064, 27206986, 27464959,
    27723982, 27984057, 28245184, 28507363, 28770595, 29034881, 29300221, 29566615, 29834065,
    30102571, 30372133, 30642751, 30914428, 31187162, 31460955, 31735807, 32011719, 32288691,
    32566724, 32845819, 33125975, 33407194, 33689476, 33972822, 34257232, 34542707, 34829248,
    35116854, 35405527, 35695267, 35986074, 36277950, 36570895, 36864909, 37159993, 37456148,
    37753373, 38051671, 38351041, 38651483, 38952999, 39255589, 39559254, 39863994, 40169809,
    40476701, 40784670, 41093716, 41403841, 41715044, 42027326, 42340688, 42655131, 42970654,
    43287259, 43604947, 43923717, 44243570, 44564508, 44886529, 45209637, 45533829, 45859108,
    46185474, 46512928, 46841470, 47171100, 47501819, 47833629, 48166529, 48500520, 48835602,
    49171777, 49509045, 49847406, 50186862, 50527412, 50869057, 51211798, 51555635, 51900570,
    52246602, 52593733, 52941963, 53291292, 53641721, 53993251, 54345882, 54699615, 55054451,
    55410389, 55767432, 56125579, 56484831, 56845188, 57206652, 57569223, 57932901, 58297687,
    58663582, 59030586, 59398700, 59767924, 60138260, 60509707, 60882267, 61255940, 61630726,
    62006627, 62383643, 62761774, 63141021, 63521385, 63902867, 64285466, 64669184, 65054021,
    65439979, 65827056, 66215255, 66604576, 66995019, 67386585, 67779275, 68173089, 68568028,
    68964093, 69361284, 69759602, 70159047, 70559620, 70961323, 71364154, 71768116, 72173208,
    72579432, 72986788, 73395276, 73804898, 74215653, 74627543, 75040569, 75454730, 75870027,
    76286462, 76704035, 77122746, 77542596, 77963586, 78385716, 78808988, 79233401, 79658957,
    80085655, 80513497, 80942484, 81372615, 81803893, 82236316, 82669887, 83104605, 83540471,
    83977487, 84415652, 84854967, 85295433, 85737051, 86179821, 86623744, 87068821, 87515052,
    87962438, 88410979, 88860677, 89311532, 89763544, 90216715, 90671045, 91126534, 91583184,
    92040995, 92499967, 92960102, 93421400, 93883862, 94347488, 94812279, 95278235, 95745359,
    96213649, 96683107, 97153734, 97625530, 98098496, 98572632, 99047940, 99524419, 100002071,
    100480897, 100960896, 101442071, 101924420, 102407946, 102892648, 103378528, 103865586,
    104353823, 104843240, 105333837, 105825615, 106318574, 106812716, 107308041, 107804550,
    108302243, 108801121, 109301185, 109802436, 110304874, 110808500, 111313315, 111819320,
    112326514, 112834899, 113344476, 113855245, 114367208, 114880363, 115394714, 115910259,
    116427000, 116944938, 117464073, 117984406, 118505938, 119028669, 119552601, 120077733,
    120604067, 121131604, 121660343, 122190286, 122721434, 123253787, 123787346, 124322112,
    124858085, 125395267, 125933657, 126473257, 127014067, 127556089, 128099322, 128643768,
    129189427, 129736300, 130284388, 130833692, 131384212, 131935949, 132488904, 133043077,
    133598470, 134155082, 134712916, 135271971, 135832248, 136393748, 136956472, 137520421,
    138085594, 138651994, 139219621, 139788475, 140358557, 140929869, 141502410, 142076182,
    142651185, 143227420, 143804888, 144383590, 144963526, 145544697, 146127105, 146710749,
    147295630, 147881749, 148469108, 149057706, 149647545, 150238625, 150830947, 151424512,
    152019321, 152615374, 153212672, 153811217, 154411008, 155012046, 155614333, 156217869,
    156822655, 157428691, 158035979, 158644519, 159254312, 159865359, 160477660, 161091217,
    161706030, 162322100, 162939428, 163558015, 164177860, 164798966, 165421333, 166044961,
    166669853, 167296007, 167923426, 168552109, 169182058, 169813274, 170445757, 171079509,
    171714529, 172350819, 172988380, 173627212, 174267316, 174908694, 175551345, 176195271,
    176840472, 177486950, 178134705, 178783737, 179434049, 180085640, 180738511, 181392664,
    182048099, 182704816, 183362817, 184022103, 184682674, 185344532, 186007676, 186672108,
    187337829, 188004839, 188673140, 189342732, 190013616, 190685792, 191359263, 192034028,
    192710088, 193387445, 194066099, 194746050, 195427300, 196109850, 196793701, 197478852,
    198165306, 198853063, 199542124, 200232489, 200924160, 201617138, 202311422, 203007015,
    203703917, 204402129, 205101651, 205802485, 206504631, 207208091, 207912865, 208618954,
    209326359, 210035081, 210745120, 211456478, 212169155, 212883153, 213598471, 214315112,
    215033075, 215752363, 216472975, 217194913, 217918177, 218642768, 219368687, 220095936,
    220824515, 221554424, 222285665, 223018239, 223752146, 224487388, 225223965, 225961879,
    226701129, 227441717, 228183645, 228926912, 229671520, 230417469, 231164761, 231913397,
    232663376, 233414701, 234167372, 234921391, 235676757, 236433472, 237191537, 237950952,
    238711719, 239473839, 240237312, 241002140, 241768322, 242535862, 243304758, 244075012,
    244846625, 245619599, 246393933, 247169628, 247946687, 248725109, 249504896, 250286048,
    251068567, 251852453, 252637708, 253424332, 254212326, 255001691, 255792428, 256584538,
    257378023, 258172882, 258969117, 259766729, 260565719, 261366087, 262167836, 262970965,
    263775475, 264581368, 265388645, 266197306, 267007353, 267818786, 268631606, 269445815,
    270261413, 271078401, 271896781, 272716553, 273537718, 274360277, 275184232, 276009582,
    276836330, 277664476, 278494021, 279324966, 280157312, 280991060, 281826211, 282662766,
    283500726, 284340093, 285180866, 286023047, 286866637, 287711637, 288558048, 289405871,
    290255107, 291105757, 291957822, 292811303, 293666200, 294522516, 295380251, 296239406,
    297099982, 297961980, 298825401, 299690247, 300556517, 301424213, 302293337, 303163889,
    304035869, 304909281, 305784123, 306660398, 307538106, 308417248, 309297826, 310179840,
    311063291, 311948181, 312834511, 313722281, 314611492, 315502147, 316394245, 317287788,
    318182776, 319079211, 319977095, 320876427, 321777209, 322679442, 323583128, 324488266,
    325394859, 326302907, 327212412, 328123373, 329035794, 329949674, 330865014, 331781816,
    332700081, 333619810, 334541004, 335463664, 336387790, 337313385, 338240450, 339168984,
    340098990, 341030469, 341963421, 342897847, 343833750, 344771129, 345709987, 346650323,
    347592140, 348535438, 349480218, 350426481, 351374230, 352323463, 353274184, 354226393,
    355180090, 356135278, 357091957, 358050128, 359009793, 359970953, 360933608, 361897760,
    362863410, 363830559, 364799208, 365769358, 366741011, 367714168, 368688830, 369664997,
    370642671, 371621854, 372602546, 373584748, 374568462, 375553688, 376540429, 377528685,
    378518456, 379509746, 380502553, 381496881, 382492729, 383490099, 384488992, 385489410,
    386491353, 387494823, 388499821, 389506348, 390514404, 391523993, 392535113, 393547768,
    394561957, 395577683, 396594945, 397613747, 398634087, 399655969, 400679393, 401704360,
    402730871, 403758928, 404788531, 405819683, 406852384, 407886635, 408922438, 409959794,
    410998704, 412039169, 413081191, 414124770, 415169909, 416216607, 417264867, 418314689,
    419366075, 420419026, 421473544, 422529629, 423587283, 424646506, 425707301, 426769668,
    427833609, 428899125, 429966217, 431034887, 432105135, 433176963, 434250373, 435325365,
    436401940, 437480101, 438559847, 439641181, 440724104, 441808617, 442894722, 443982418,
    445071709, 446162595, 447255077, 448349157, 449444835, 450542114, 451640995, 452741478,
    453843566, 454947259, 456052558, 457159466, 458267982, 459378110, 460489849, 461603201,
    462718168, 463834751, 464952951, 466072769, 467194207, 468317267, 469441948, 470568253,
    471696184, 472825740, 473956925, 475089738, 476224182, 477360257, 478497966, 479637308,
    480778287, 481920902, 483065156, 484211050, 485358585, 486507762, 487658583, 488811049,
    489965162, 491120923, 492278333, 493437393, 494598106, 495760472, 496924492, 498090169,
    499257503, 500426496, 501597149, 502769464, 503943442, 505119085, 506296393, 507475368,
    508656012, 509838326, 511022311, 512207969, 513395302, 514584309, 515774994, 516967358,
    518161401, 519357125, 520554532, 521753624, 522954400, 524156864, 525361016, 526566858,
    527774391, 528983617, 530194537, 531407153, 532621465, 533837476, 535055187, 536274599,
    537495715, 538718534, 539943059, 541169291, 542397232, 543626883, 544858246, 546091322,
    547326112, 548562618, 549800842, 551040785, 552282448, 553525833, 554770942, 556017776,
    557266336, 558516624, 559768641, 561022389, 562277870, 563535084, 564794034, 566054722,
    567317147, 568581313, 569847220, 571114870, 572384264, 573655405, 574928293, 576202931,
    577479319, 578757459, 580037354, 581319003, 582602410, 583887574, 585174499, 586463186,
    587753635, 589045849, 590339830, 591635578, 592933095, 594232383, 595533444, 596836279,
    598140890, 599447278, 600755445, 602065392, 603377121, 604690634, 606005932, 607323017,
    608641890, 609962553, 611285008, 612609256, 613935299, 615263138, 616592776, 617924213,
    619257452, 620592493, 621929340, 623267992, 624608453, 625950722, 627294804, 628640697,
    629988406, 631337930, 632689273, 634042434, 635397417, 636754223, 638112853, 639473309,
    640835593, 642199706, 643565651, 644933429, 646303041, 647674489, 649047775, 650422901,
    651799868, 653178678, 654559332, 655941833, 657326183, 658712382, 660100433, 661490337,
    662882096, 664275712, 665671186, 667068520, 668467717, 669868777, 671271703, 672676495,
    674083157, 675491690, 676902095, 678314374, 679728529, 681144562, 682562474, 683982268,
    685403945, 686827506, 688252954, 689680291, 691109518, 692540637, 693973650, 695408558,
    696845364, 698284069, 699724675, 701167184, 702611597, 704057918, 705506146, 706956285,
    708408335, 709862300, 711318180, 712775977, 714235694, 715697332, 717160894, 718626380,
    720093793, 721563134, 723034406, 724507611, 725982750, 727459825, 728938838, 730419790,
    731902685, 733387523, 734874307, 736363039, 737853720, 739346352, 740840937, 742337478,
    743835975, 745336432, 746838850, 748343230, 749849575, 751357887, 752868168, 754380419,
    755894643, 757410841, 758929016, 760449169, 761971303, 763495419, 765021519, 766549606,
    768079681, 769611746, 771145804, 772681856, 774219904, 775759950, 777301997, 778846046,
    780392100, 781940159, 783490228, 785042306, 786596397, 788152502, 789710624, 791270765,
    792832926, 794397109, 795963318, 797531553, 799101817, 800674111, 802248439, 803824802,
    805403202, 806983641, 808566121, 810150645, 811737214, 813325831, 814916497, 816509215,
    818103988, 819700816, 821299702, 822900649, 824503658, 826108731, 827715872, 829325081,
    830936361, 832549714, 834165143, 835782649, 837402235, 839023902, 840647654, 842273491,
    843901417, 845531434, 847163543, 848797748, 850434049, 852072450, 853712952, 855355558,
    857000271, 858647091, 860296022, 861947066, 863600224, 865255500, 866912895, 868572412,
    870234053, 871897820, 873563716, 875231743, 876901902, 878574197, 880248630, 881925203,
    883603917, 885284777, 886967783, 888652939, 890340246, 892029706, 893721323, 895415099,
    897111035, 898809135, 900509400, 902211832, 903916436, 905623211, 907332162, 909043290,
    910756598, 912472088, 914189763, 915909624, 917631675, 919355918, 921082355, 922810988,
    924541820, 926274854, 928010092, 929747536, 931487188, 933229052, 934973130, 936719424,
    938467936, 940218669, 941971626, 943726809, 945484220, 947243863, 949005739, 950769851,
    952536201, 954304793, 956075628, 957848709, 959624039, 961401620, 963181455, 964963546,
    966747896, 968534507, 970323382, 972114524, 973907935, 975703618, 977501575, 979301809,
    981104322, 982909118, 984716198, 986525565, 988337223, 990151173, 991967419, 993785962,
    995606806, 997429954, 999255407, 1001083168, 1002913241, 1004745628, 1006580332, 1008417355,
    1010256699, 1012098369, 1013942366, 1015788693, 1017637353, 1019488349, 1021341683, 1023197358,
    1025055377, 1026915743, 1028778458, 1030643526, 1032510948, 1034380728, 1036252869, 1038127372,
    1040004242, 1041883481, 1043765092, 1045649078, 1047535441, 1049424184, 1051315310, 1053208822,
    1055104723, 1057003016, 1058903703, 1060806788, 1062712273, 1064620162, 1066530456, 1068443160,
    1070358276, 1072275806, 1074195755, 1076118124, 1078042916, 1079970136, 1081899785, 1083831867,
    1085766384, 1087703340, 1089642737, 1091584579, 1093528869, 1095475609, 1097424803, 1099376453,
    1101330562, 1103287135, 1105246173, 1107207680, 1109171659, 1111138112, 1113107044, 1115078457,
    1117052354, 1119028738, 1121007612, 1122988980, 1124972845, 1126959209, 1128948077, 1130939450,
    1132933332, 1134929727, 1136928637, 1138930066, 1140934017, 1142940493, 1144949498, 1146961033,
    1148975104, 1150991712, 1153010862, 1155032556, 1157056798, 1159083591, 1161112938, 1163144842,
    1165179307, 1167216337, 1169255934, 1171298101, 1173342842, 1175390161, 1177440061, 1179492544,
    1181547615, 1183605277, 1185665533, 1187728386, 1189793841, 1191861899, 1193932566, 1196005843,
    1198081735, 1200160245, 1202241376, 1204325133, 1206411517, 1208500534, 1210592186, 1212686476,
    1214783409, 1216882988, 1218985216, 1221090097, 1223197634, 1225307832, 1227420692, 1229536220,
    1231654419, 1233775291, 1235898842, 1238025074, 1240153991, 1242285596, 1244419894, 1246556888,
    1248696581, 1250838978, 1252984082, 1255131896, 1257282424, 1259435671, 1261591639, 1263750333,
    1265911755, 1268075911, 1270242804, 1272412436, 1274584813, 1276759938, 1278937815, 1281118448,
    1283301840, 1285487995, 1287676917, 1289868610, 1292063078, 1294260324, 1296460353, 1298663169,
    1300868774, 1303077174, 1305288373, 1307502373, 1309719179, 1311938796, 1314161226, 1316386474,
    1318614545, 1320845441, 1323079167, 1325315727, 1327555125, 1329797366, 1332042452, 1334290389,
    1336541179, 1338794829, 1341051340, 1343310719, 1345572968, 1347838092, 1350106095, 1352376981,
    1354650755, 1356927420, 1359206981, 1361489442, 1363774807, 1366063081, 1368354267, 1370648371,
    1372945395, 1375245345, 1377548225, 1379854040, 1382162792, 1384474488, 1386789130, 1389106724,
    1391427275, 1393750785, 1396077260, 1398406705, 1400739122, 1403074518, 1405412897, 1407754262,
    1410098619, 1412445972, 1414796325, 1417149683, 1419506050, 1421865432, 1424227832, 1426593256,
    1428961707, 1431333191, 1433707712, 1436085274, 1438465883, 1440849543, 1443236258, 1445626034,
    1448018875, 1450414786, 1452813771, 1455215835, 1457620984, 1460029221, 1462440552, 1464854981,
    1467272514, 1469693155, 1472116909, 1474543780, 1476973774, 1479406896, 1481843151, 1484282543,
    1486725077, 1489170759, 1491619593, 1494071584, 1496526738, 1498985059, 1501446553, 1503911224,
    1506379078, 1508850119, 1511324354, 1513801786, 1516282421, 1518766264, 1521253321, 1523743596,
    1526237096, 1528733824, 1531233786, 1533736988, 1536243434, 1538753131, 1541266083, 1543782296,
    1546301775, 1548824525, 1551350552, 1553879862, 1556412459, 1558948348, 1561487537, 1564030029,
    1566575831, 1569124948, 1571677385, 1574233149, 1576792244, 1579354676, 1581920451, 1584489574,
    1587062052, 1589637889, 1592217091, 1594799665, 1597385615, 1599974948, 1602567669, 1605163784,
    1607763298, 1610366219, 1612972551, 1615582300, 1618195473, 1620812074, 1623432111, 1626055588,
    1628682513, 1631312890, 1633946726, 1636584027, 1639224798, 1641869047, 1644516779, 1647168000,
    1649822716, 1652480934, 1655142659, 1657807898, 1660476656, 1663148941, 1665824759, 1668504115,
    1671187016, 1673873469, 1676563479, 1679257053, 1681954198, 1684654919, 1687359224, 1690067119,
    1692778609, 1695493703, 1698212405, 1700934724, 1703660664, 1706390234, 1709123439, 1711860287,
    1714600783, 1717344935, 1720092749, 1722844233, 1725599392, 1728358234, 1731120765, 1733886992,
    1736656923, 1739430564, 1742207921, 1744989003, 1747773815, 1750562366, 1753354661, 1756150708,
    1758950514, 1761754087, 1764561433, 1767372559, 1770187473, 1773006181, 1775828692, 1778655012,
    1781485149, 1784319110, 1787156902, 1789998532, 1792844009, 1795693340, 1798546531, 1801403591,
    1804264528, 1807129347, 1809998058, 1812870668, 1815747184, 1818627615, 1821511967, 1824400249,
    1827292468, 1830188632, 1833088749, 1835992827, 1838900874, 1841812898, 1844728906, 1847648906,
    1850572908, 1853500917, 1856432944, 1859368995, 1862309080, 1865253205, 1868201380, 1871153613,
    1874109911, 1877070284, 1880034739, 1883003285, 1885975931, 1888952684, 1891933554, 1894918549,
    1897907677, 1900900947, 1903898367, 1906899947, 1909905695, 1912915620, 1915929730, 1918948034,
    1921970541, 1924997261, 1928028202, 1931063372, 1934102781, 1937146439, 1940194353, 1943246534,
    1946302990, 1949363730, 1952428764, 1955498101, 1958571751, 1961649722, 1964732024, 1967818667,
    1970909659, 1974005012, 1977104733, 1980208833, 1983317321, 1986430208, 1989547502, 1992669213,
    1995795352, 1998925928, 2002060951, 2005200431, 2008344379, 2011492803, 2014645714, 2017803123,
    2020965039, 2024131473, 2027302435, 2030477935, 2033657983, 2036842591, 2040031768, 2043225526,
    2046423873, 2049626822, 2052834383, 2056046566, 2059263382, 2062484843, 2065710958, 2068941739,
    2072177197, 2075417343, 2078662187, 2081911742, 2085166017, 2088425025, 2091688776, 2094957283,
    2098230555, 2101508605, 2104791445, 2108079085, 2111371537, 2114668813, 2117970925, 2121277885,
    2124589704, 2127906393, 2131227966, 2134554434, 2137885809, 2141222104, 2144563330, 2147909499,
    2151260624, 2154616718, 2157977793, 2161343860, 2164714934, 2168091026, 2171472149, 2174858315,
    2178249539, 2181645831, 2185047207, 2188453677, 2191865256, 2195281957, 2198703792, 2202130775,
    2205562920, 2209000240, 2212442748, 2215890457, 2219343382, 2222801537, 2226264934, 2229733588,
    2233207512, 2236686721, 2240171229, 2243661049, 2247156197, 2250656686, 2254162530, 2257673745,
    2261190344, 2264712342, 2268239754, 2271772595, 2275310879, 2278854622, 2282403838, 2285958542,
    2289518750, 2293084476, 2296655737, 2300232548, 2303814923, 2307402879, 2310996432, 2314595596,
    2318200389, 2321810825, 2325426922, 2329048694, 2332676159, 2336309332, 2339948231, 2343592871,
    2347243268, 2350899441, 2354561405, 2358229178, 2361902776, 2365582217, 2369267517, 2372958694,
    2376655766, 2380358750, 2384067663, 2387782523, 2391503348, 2395230156, 2398962965, 2402701793,
    2406446658, 2410197579, 2413954573, 2417717661, 2421486860, 2425262189, 2429043667, 2432831313,
    2436625146, 2440425186, 2444231452, 2448043964, 2451862740, 2455687801, 2459519167, 2463356858,
    2467200894, 2471051295, 2474908081, 2478771274, 2482640893, 2486516960, 2490399495, 2494288520,
    2498184056, 2502086124, 2505994745, 2509909942, 2513831735, 2517760148, 2521695202, 2525636918,
    2529585321, 2533540431, 2537502272, 2541470867, 2545446238, 2549428409, 2553417403, 2557413243,
    2561415954, 2565425558, 2569442079, 2573465543, 2577495973, 2581533393, 2585577828, 2589629303,
    2593687843, 2597753473, 2601826219, 2605906105, 2609993158, 2614087403, 2618188867, 2622297575,
    2626413555, 2630536832, 2634667434, 2638805388, 2642950721, 2647103460, 2651263632, 2655431267,
    2659606392, 2663789034, 2667979223, 2672176988, 2676382357, 2680595359, 2684816023, 2689044380,
    2693280459, 2697524290, 2701775904, 2706035331, 2710302601, 2714577746, 2718860797, 2723151785,
    2727450743, 2731757701, 2736072694, 2740395752, 2744726909, 2749066198, 2753413652, 2757769304,
    2762133190, 2766505342, 2770885795, 2775274585, 2779671745, 2784077312, 2788491321, 2792913808,
    2797344808, 2801784360, 2806232498, 2810689262, 2815154688, 2819628813, 2824111677, 2828603318,
    2833103774, 2837613085, 2842131290, 2846658428, 2851194542, 2855739670, 2860293854, 2864857136,
    2869429556, 2874011158, 2878601983, 2883202074, 2887811476, 2892430231, 2897058384, 2901695979,
    2906343061, 2910999675, 2915665868, 2920341686, 2925027175, 2929722382, 2934427356, 2939142144,
    2943866795, 2948601358, 2953345882, 2958100418, 2962865016, 2967639727, 2972424603, 2977219696,
    2982025059, 2986840744, 2991666806, 2996503299, 3001350278, 3006207798, 3011075915, 3015954687,
    3020844170, 3025744422, 3030655501, 3035577468, 3040510381, 3045454302, 3050409291, 3055375410,
    3060352721, 3065341289, 3070341177, 3075352449, 3080375171, 3085409410, 3090455232, 3095512704,
    3100581896, 3105662877, 3110755717, 3115860487, 3120977258, 3126106105, 3131247099, 3136400316,
    3141565832, 3146743722, 3151934063, 3157136936, 3162352417, 3167580589, 3172821531, 3178075328,
    3183342061, 3188621816, 3193914678, 3199220735, 3204540073, 3209872783, 3215218954, 3220578678,
    3225952049, 3231339159, 3236740105, 3242154983, 3247583892, 3253026930, 3258484199, 3263955801,
    3269441841, 3274942422, 3280457654, 3285987643, 3291532500, 3297092336, 3302667266, 3308257405,
    3313862869, 3319483777, 3325120251, 3330772412, 3336440385, 3342124296, 3347824274, 3353540451,
    3359272957, 3365021929, 3370787504, 3376569821, 3382369022, 3388185251, 3394018655, 3399869384,
    3405737590, 3411623426, 3417527052, 3423448626, 3429388312, 3435346276, 3441322688, 3447317719,
    3453331546, 3459364348, 3465416306, 3471487608, 3477578442, 3483689002, 3489819485, 3495970093,
    3502141031, 3508332508, 3514544739, 3520777942, 3527032339, 3533308160, 3539605636, 3545925006,
    3552266514, 3558630407, 3565016940, 3571426374, 3577858974, 3584315014, 3590794772, 3597298534,
    3603826593, 3610379249, 3616956809, 3623559589, 3630187912, 3636842109, 3643522522, 3650229499,
    3656963400, 3663724594, 3670513459, 3677330385, 3684175774, 3691050038, 3697953602, 3704886902,
    3711850389, 3718844529, 3725869799, 3732926694, 3740015725, 3747137418, 3754292317, 3761480985,
    3768704005, 3775961979, 3783255532, 3790585310, 3797951985, 3805356253, 3812798836, 3820280486,
    3827801985, 3835364146, 3842967816, 3850613878, 3858303255, 3866036908, 3873815845, 3881641118,
    3889513832, 3897435142, 3905406266, 3913428479, 3921503127, 3929631628, 3937815477, 3946056256,
    3954355641, 3962715408, 3971137444, 3979623759, 3988176496, 3996797946, 4005490565, 4014256990,
    4023100060, 4032022843, 4041028662, 4050121130, 4059304189, 4068582154, 4077959776, 4087442303,
    4097035571, 4106746100, 4116581229, 4126549276, 4136659750, 4146923630, 4157353727, 4167965192,
    4178776220, 4189809072, 4201091613, 4212659743, 4224561478, 4236864371, 4249670660, 4263153927,
    4277679658, 4294967295,
];

#[cfg(test)]
#[path = "phobic_tests.rs"]
mod tests;
