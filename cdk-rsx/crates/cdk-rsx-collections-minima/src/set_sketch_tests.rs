use super::*;
use crate::hash::xxh64;
use crate::{Arena, BLOCK_BYTES, FixedBytes, NodeBuffer};
use cdk_rsx_engine_minima::{BlockRef, CollectionBlockRef};
use cdk_rsx_platform::VecMemory;

fn registers<K: FixedKey, const M: usize, const B: u32, const Q: u16>(
    sketch: &SetSketch<K, M, B, Q>,
    storage: &dyn Storage,
) -> Vec<u16> {
    let mut bytes = vec![0; M * 2];
    if sketch.allocated_blocks() != 0 {
        sketch.collection.read_at(storage, 0, &mut bytes).unwrap();
    }
    bytes
        .chunks_exact(2)
        .map(|x| u16::from_le_bytes(x.try_into().unwrap()))
        .collect()
}

fn fill<const M: usize, const B: u32, const Q: u16>(
    sketch: &mut SetSketch<u64, M, B, Q>,
    storage: &mut dyn Storage,
    keys: core::ops::Range<u64>,
    workspace: &mut Workspace<'_>,
) {
    for key in keys {
        sketch.observe(storage, &key, workspace).unwrap();
    }
}

// Frozen pre-optimization numerical expression, not a production fallback.
// Keep the original comparisons, 100 iterations and endpoint tie order so the
// optimized implementation is checked against its previous floating result.
fn original_joint_maximum(b: f64, u: f64, counts: [u32; 3]) -> f64 {
    let v = 1.0 - u;
    let upper = (u / v).min(v / u);
    let log_base = b.ln();
    let likelihood = |j: f64| {
        let p = |x: f64| -(-x.max(0.0) * (1.0 - 1.0 / b)).ln_1p() / log_base;
        let greater = p(u - v * j);
        let less = p(v - u * j);
        let probabilities = [greater, less, (1.0 - greater - less).max(0.0)];
        let mut value = 0.0;
        for (count, probability) in counts.into_iter().zip(probabilities) {
            if count != 0 {
                value += f64::from(count) * probability.ln();
            }
        }
        value
    };
    let (mut low, mut high) = (0.0, upper);
    for _ in 0..100 {
        let a = low + (high - low) / 3.0;
        let c = high - (high - low) / 3.0;
        if likelihood(a) < likelihood(c) {
            low = a;
        } else {
            high = c;
        }
    }
    let mut best = (low + high) / 2.0;
    for candidate in [0.0, upper] {
        if likelihood(candidate) >= likelihood(best) {
            best = candidate;
        }
    }
    best
}

fn joint_bits(estimate: SetSketchJointEstimate) -> [u64; 8] {
    [
        estimate.left.to_bits(),
        estimate.right.to_bits(),
        estimate.union.to_bits(),
        estimate.intersection.to_bits(),
        estimate.jaccard.to_bits(),
        u64::from(estimate.left_greater_registers),
        u64::from(estimate.right_greater_registers),
        u64::from(estimate.equal_registers),
    ]
}

fn original_register_joint<const M: usize, const B: u32, const Q: u16>(
    left: &[u16],
    right: &[u16],
) -> SetSketchJointEstimate {
    assert_eq!((left.len(), right.len()), (M, M));
    let mut sums = [EstimateSums::default(); 2];
    let mut counts = [0u32; 3];
    let log_base = SetSketch::<u64, M, B, Q>::base().ln();
    for (&left, &right) in left.iter().zip(right) {
        for (sums, rank) in sums.iter_mut().zip([left, right]) {
            assert!(rank <= Q);
            if rank == 0 {
                sums.zero += 1;
            } else if rank == Q {
                sums.saturated += 1;
            } else {
                sums.sum += (-f64::from(rank) * log_base).exp();
            }
        }
        counts[match left.cmp(&right) {
            core::cmp::Ordering::Greater => 0,
            core::cmp::Ordering::Less => 1,
            core::cmp::Ordering::Equal => 2,
        }] += 1;
    }
    assert!(sums.iter().all(|sums| sums.saturated == 0));
    let left = SetSketch::<u64, M, B, Q>::estimate_sums(sums[0]).estimate;
    let right = SetSketch::<u64, M, B, Q>::estimate_sums(sums[1]).estimate;
    let jaccard = if left == 0.0 || right == 0.0 {
        if left == right { 1.0 } else { 0.0 }
    } else {
        original_joint_maximum(
            SetSketch::<u64, M, B, Q>::base(),
            left / (left + right),
            counts,
        )
    };
    let union = (left + right) / (1.0 + jaccard);
    SetSketchJointEstimate {
        left,
        right,
        union,
        intersection: union * jaccard,
        jaccard,
        left_greater_registers: counts[0],
        right_greater_registers: counts[1],
        equal_registers: counts[2],
    }
}

fn put_registers<const M: usize, const B: u32, const Q: u16>(
    sketch: &mut SetSketch<u64, M, B, Q>,
    storage: &mut dyn Storage,
    values: &[u16],
) {
    assert_eq!(values.len(), M);
    sketch
        .collection
        .ensure_nodes(storage, SetSketch::<u64, M, B, Q>::PAGE_COUNT as u64)
        .unwrap();
    let bytes: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    sketch.collection.write_at(storage, 0, &bytes).unwrap();
}

#[test]
fn joint_likelihood_keeps_original_float_bits_including_boundaries_and_ties() {
    for base in [1.001, 1.002, 1.1, 2.0] {
        for u in [0.01, 0.2, 0.5, 0.7, 0.99] {
            for greater in 0..=16 {
                for less in 0..=16 - greater {
                    let counts = [greater, less, 16 - greater - less];
                    assert_eq!(
                        joint_maximum(base, u, counts).to_bits(),
                        original_joint_maximum(base, u, counts).to_bits(),
                        "base={base} u={u} counts={counts:?}"
                    );
                }
            }
        }
        for u in [
            0.0,
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            f64::EPSILON,
            0.5,
            1.0 - f64::EPSILON,
            1.0,
            f64::NAN,
        ] {
            for counts in [
                [0, 0, 0],
                [0, 0, 256],
                [256, 0, 0],
                [0, 256, 0],
                [85, 85, 86],
            ] {
                assert_eq!(
                    joint_maximum(base, u, counts).to_bits(),
                    original_joint_maximum(base, u, counts).to_bits(),
                    "boundary base={base} u={u} counts={counts:?}"
                );
            }
        }
    }
}

#[test]
fn equal_and_differing_page_prefixes_preserve_original_joint_bits() {
    fn check<const M: usize, const B: u32, const Q: u16>() {
        type S<const M: usize, const B: u32, const Q: u16> = SetSketch<u64, M, B, Q>;
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let reference: Vec<u16> = (0..M)
            .map(|at| (at % usize::from(Q.min(32) - 1)) as u16 + 1)
            .collect();
        let mut first_difference = reference.clone();
        first_difference[0] += 1;
        let mut last_difference = reference.clone();
        last_difference[M - 1] = if reference[M - 1] == Q - 1 {
            1
        } else {
            reference[M - 1] + 1
        };
        let mixed: Vec<u16> = reference
            .iter()
            .enumerate()
            .map(|(at, &rank)| {
                if at % 3 == 0 {
                    0
                } else if at % 3 == 1 {
                    rank
                } else {
                    Q - 1
                }
            })
            .collect();
        let zero = vec![0u16; M];
        let mut left = S::<M, B, Q>::new(&mut arena, 19).unwrap();
        put_registers(&mut left, &mut arena, &reference);
        let values = [
            &reference,
            &first_difference,
            &last_difference,
            &mixed,
            &zero,
        ];
        let mut peers = Vec::new();
        for registers in values {
            let mut sketch = S::<M, B, Q>::new(&mut arena, 19).unwrap();
            put_registers(&mut sketch, &mut arena, registers);
            peers.push(sketch);
        }
        peers.push(S::<M, B, Q>::new(&mut arena, 19).unwrap());
        let mut a = NodeBuffer::new();
        let mut b = NodeBuffer::new();
        let (mut wa, mut wb) = (a.workspace(), b.workspace());
        let peer_refs: Vec<_> = peers.iter().collect();
        let expected: Vec<_> = values
            .into_iter()
            .chain([&zero])
            .map(|right| original_register_joint::<M, B, Q>(&reference, right))
            .collect();
        for (peer, expected) in peer_refs.iter().zip(&expected) {
            // Poison unused workspace tails, especially the final partial page.
            wa.bytes_mut().fill(0xa5);
            wb.bytes_mut().fill(0x5a);
            assert_eq!(
                joint_bits(left.joint(&arena, peer, &mut wb, &mut wa).unwrap()),
                joint_bits(*expected),
            );
        }
        let mut output = vec![SetSketchJointEstimate::default(); peer_refs.len()];
        left.joint_many(&arena, &peer_refs, &mut output, &mut wb, &mut wa)
            .unwrap();
        assert_eq!(
            output.iter().copied().map(joint_bits).collect::<Vec<_>>(),
            expected.iter().copied().map(joint_bits).collect::<Vec<_>>()
        );
        let mut scratch = vec![0x3c; S::<M, B, Q>::PAYLOAD_BYTES + 13];
        left.joint_many_with_scratch(&arena, &peer_refs, &mut output, &mut scratch, &mut wa)
            .unwrap();
        assert!(
            scratch[S::<M, B, Q>::PAYLOAD_BYTES..]
                .iter()
                .all(|&byte| byte == 0x3c)
        );
        assert_eq!(
            output.iter().copied().map(joint_bits).collect::<Vec<_>>(),
            expected.iter().copied().map(joint_bits).collect::<Vec<_>>()
        );

        // Merge still means max-register union; the new read specialization
        // must agree with the old numerical path after an actual mutation.
        left.merge(&mut arena, &peers[1], &mut wb, &mut wa).unwrap();
        let merged: Vec<_> = reference
            .iter()
            .zip(&first_difference)
            .map(|(&a, &b)| a.max(b))
            .collect();
        assert_eq!(registers(&left, &arena), merged);
        let expected = original_register_joint::<M, B, Q>(&merged, &reference);
        assert_eq!(
            joint_bits(left.joint(&arena, &peers[0], &mut wb, &mut wa).unwrap()),
            joint_bits(expected)
        );
    }
    check::<16, 2000, 16>();
    check::<256, 1001, 65535>();
    check::<2053, 1001, 65535>();
    check::<32768, 2000, 128>();
}

#[test]
fn equal_prefix_does_not_hide_late_saturation_or_corrupt_rank() {
    type S = SetSketch<u64, 2053, 2000, 16>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = S::new(&mut arena, 23).unwrap();
    let mut right = S::new(&mut arena, 23).unwrap();
    let values = vec![4u16; S::REGISTER_COUNT];
    put_registers(&mut left, &mut arena, &values);
    put_registers(&mut right, &mut arena, &values);
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    for rank in [16u16, 17] {
        right
            .collection
            .write_at(
                &mut arena,
                (S::PAYLOAD_BYTES - 2) as u64,
                &rank.to_le_bytes(),
            )
            .unwrap();
        let expected = if rank == 16 {
            Error::InvalidInput("SetSketch joint saturated registers")
        } else {
            Error::Corrupt("SetSketch rank")
        };
        assert_eq!(
            left.joint(&arena, &right, &mut wb, &mut wa).unwrap_err(),
            expected
        );
        let mut output = [SetSketchJointEstimate::default(); 2];
        assert_eq!(
            left.joint_many(&arena, &[&left, &right], &mut output, &mut wb, &mut wa)
                .unwrap_err(),
            expected
        );
        assert_eq!(output[0].jaccard, 1.0);
    }
    // Even identical byte images must validate their shared saturated ranks.
    let saturated = vec![16u16; S::REGISTER_COUNT];
    put_registers(&mut left, &mut arena, &saturated);
    put_registers(&mut right, &mut arena, &saturated);
    assert_eq!(
        left.estimate(&arena, &mut wa).unwrap().status,
        SetSketchStatus::RegisterRangeSaturated
    );
    assert_eq!(
        left.joint(&arena, &right, &mut wb, &mut wa).unwrap_err(),
        Error::InvalidInput("SetSketch joint saturated registers")
    );
}

#[test]
fn identical_extreme_ranks_keep_original_nonfinite_arithmetic() {
    type S = SetSketch<u64, 16, 2000>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = S::new(&mut arena, 29).unwrap();
    let mut right = S::new(&mut arena, 29).unwrap();
    // Interior ranks can underflow every exponential without being Q. Keep
    // that preexisting infinity/NaN behavior, rather than replacing it with 1.
    let values = vec![40_000u16; S::REGISTER_COUNT];
    put_registers(&mut left, &mut arena, &values);
    put_registers(&mut right, &mut arena, &values);
    let expected = original_register_joint::<16, 2000, 65535>(&values, &values);
    assert!(expected.left.is_infinite() && expected.jaccard.is_nan());
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    assert_eq!(
        joint_bits(left.joint(&arena, &right, &mut wb, &mut wa).unwrap()),
        joint_bits(expected)
    );
    let mut output = [SetSketchJointEstimate::default(); 2];
    left.joint_many(&arena, &[&right, &left], &mut output, &mut wb, &mut wa)
        .unwrap();
    assert!(
        output
            .into_iter()
            .all(|row| joint_bits(row) == joint_bits(expected))
    );
}

#[test]
fn geometry_contract_and_nyxus_admission() {
    fn admitted<T: NyxusData>() {}
    admitted::<SetSketch<u64>>();
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = SetSketch::<u64>::new(&mut arena, 7).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(sketch.allocated_blocks(), 0);
    assert_eq!(
        sketch.estimate(&arena, &mut workspace).unwrap().estimate,
        0.0
    );
    assert_eq!(SetSketch::<u64>::PAYLOAD_BYTES, 2048);
    assert_eq!(SetSketch::<u64, 32_768>::PAGE_COUNT, 16);
    sketch.observe(&mut arena, &42, &mut workspace).unwrap();
    assert_eq!(sketch.allocated_blocks(), 1);
    assert_eq!(arena.root().allocated_blocks(), 1);
    assert_ne!(
        SetSketch::<u64>::CONTRACT,
        SetSketch::<u64, 1024, 1100>::CONTRACT
    );
    assert_ne!(
        SetSketch::<u64>::CONTRACT,
        SetSketch::<u64, 1024, 1001, 300>::CONTRACT
    );
    assert_ne!(
        SetSketch::<u64>::CONTRACT,
        SetSketch::<FixedBytes<8>>::CONTRACT
    );
    sketch.clear(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 0);
    assert_eq!(sketch.seed(), 7);
    assert_eq!(
        sketch.estimate(&arena, &mut workspace).unwrap().estimate,
        0.0
    );
    let memory = arena.into_memory().unwrap();
    assert_eq!(
        cdk_rsx_platform::memory::Memory::len(&memory),
        2 * BLOCK_BYTES
    );
}

#[test]
fn registers_follow_independent_exponential_definition() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = SetSketch::<u64, 64>::new(&mut arena, 13).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    fill(&mut sketch, &mut arena, 0..40, &mut workspace);
    // Independent direct maximum calculation, using log_b(-ln(1-u)/a).
    let expected: Vec<u16> = (0..64u64)
        .map(|register| {
            (0..40u64)
                .map(|key| {
                    let hash = xxh64(&key.to_le_bytes(), 13);
                    let mut identity = hash.to_le_bytes().to_vec();
                    identity.extend(register.to_le_bytes());
                    let lane = xxh64(&identity, 13 ^ 0x5365_7453_6b65_7463) >> 12;
                    let u = (lane as f64 + 0.5) / 2f64.powi(52);
                    let e = -(1.0 - u).ln() / 20.0;
                    (1.0 - e.log(1.001)).floor().max(0.0) as u16
                })
                .max()
                .unwrap()
        })
        .collect();
    assert_eq!(registers(&sketch, &arena), expected);
    let before = registers(&sketch, &arena);
    for key in (0..40).rev() {
        assert_eq!(
            sketch
                .observe(&mut arena, &key, &mut workspace)
                .unwrap()
                .pages_written,
            0
        );
    }
    assert_eq!(registers(&sketch, &arena), before);
}

#[test]
fn conservative_uniform_cutoff_preserves_every_possible_increase() {
    fn check<const B: u32>() {
        type S<const B: u32> = SetSketch<u64, 16, B>;
        let log_base = S::<B>::base().ln();
        for minimum in (0..=65_535u16).step_by(17).chain([0, 1, 2, 65_535]) {
            let cutoff = S::<B>::uniform_cutoff(minimum, log_base);
            let lane = (cutoff * 4_503_599_627_370_496.0) as u64;
            for lane in [
                0,
                1,
                lane.saturating_sub(2),
                lane.saturating_sub(1),
                lane,
                lane.saturating_add(1),
                lane.saturating_add(2),
                (1 << 51) - 1,
                (1 << 52) - 1,
            ] {
                if lane >= 1 << 52 {
                    continue;
                }
                let uniform = (lane as f64 + 0.5) / 4_503_599_627_370_496.0;
                if uniform > cutoff {
                    assert!(S::<B>::rank(uniform, log_base) <= minimum);
                }
            }
        }
    }
    check::<1001>();
    check::<1002>();
    check::<1100>();
    check::<2000>();
}

#[test]
fn multi_page_observations_match_unskipped_hash_and_rank_bytes() {
    type S = SetSketch<u64, 2053>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = S::new(&mut arena, 91).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reference = vec![0; S::REGISTER_COUNT];
    for key in (0..80u64).chain((0..80u64).rev()) {
        let key_hash = xxh64(&key.to_le_bytes(), 91);
        for (index, old) in reference.iter_mut().enumerate() {
            let mut identity = [0; 16];
            identity[..8].copy_from_slice(&key_hash.to_le_bytes());
            identity[8..].copy_from_slice(&(index as u64).to_le_bytes());
            let hash = xxh64(&identity, 91 ^ 0x5365_7453_6b65_7463);
            let uniform = ((hash >> 12) as f64 + 0.5) / 4_503_599_627_370_496.0;
            *old = (*old).max(S::rank(uniform, S::base().ln()));
        }
        let stats = sketch.observe(&mut arena, &key, &mut workspace).unwrap();
        assert_eq!(stats.pages_read, 2);
        assert_eq!(registers(&sketch, &arena), reference);
    }
}

#[test]
fn joint_reads_each_payload_page_once_and_keeps_empty_workspace_untouched() {
    use crate::{Block, CollectionId, Root};
    use core::cell::Cell;

    struct ReadCount<'a> {
        storage: &'a mut dyn Storage,
        reads: Cell<u32>,
        read_bytes: Cell<usize>,
    }
    impl Storage for ReadCount<'_> {
        fn root(&self) -> Root {
            self.storage.root()
        }
        fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
            self.storage.allocate(owner)
        }
        fn validate(&self, owner: CollectionId) -> Result<()> {
            self.storage.validate(owner)
        }
        fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
            self.reads.set(self.reads.get() + 1);
            self.read_bytes.set(self.read_bytes.get() + out.len());
            self.storage.read(block, at, out)
        }
        fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
            self.storage.write(block, at, bytes)
        }
        fn read_collection(
            &self,
            block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
            at: u64,
            out: &mut [u8],
        ) -> Result<()> {
            self.reads.set(self.reads.get() + 1);
            self.read_bytes.set(self.read_bytes.get() + out.len());
            self.storage.read_collection(block, at, out)
        }
        fn write_collection(
            &mut self,
            block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
            at: u64,
            bytes: &[u8],
        ) -> Result<()> {
            self.storage.write_collection(block, at, bytes)
        }
    }

    type S = SetSketch<u64, 2053>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = S::new(&mut arena, 11).unwrap();
    let mut right = S::new(&mut arena, 11).unwrap();
    let empty = S::new(&mut arena, 11).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    fill(&mut left, &mut arena, 0..40, &mut wa);
    fill(&mut right, &mut arena, 20..60, &mut wb);
    let left_estimate = left.estimate(&arena, &mut wa).unwrap().estimate;
    let right_estimate = right.estimate(&arena, &mut wb).unwrap().estimate;
    let counted = ReadCount {
        storage: &mut arena,
        reads: Cell::new(0),
        read_bytes: Cell::new(0),
    };
    let joint = left.joint(&counted, &right, &mut wb, &mut wa).unwrap();
    assert_eq!(joint.left.to_bits(), left_estimate.to_bits());
    assert_eq!(joint.right.to_bits(), right_estimate.to_bits());
    assert_eq!(counted.reads.get(), 2 * S::PAGE_COUNT as u32);
    assert_eq!(counted.read_bytes.get(), 2 * S::PAYLOAD_BYTES);
    counted.reads.set(0);
    counted.read_bytes.set(0);
    wa.bytes_mut().fill(0xa5);
    let joint = empty.joint(&counted, &right, &mut wb, &mut wa).unwrap();
    assert_eq!(joint.left, 0.0);
    assert_eq!(joint.right.to_bits(), right_estimate.to_bits());
    assert_eq!(joint.right_greater_registers, S::REGISTER_COUNT as u32);
    assert_eq!(counted.reads.get(), S::PAGE_COUNT as u32);
    assert_eq!(counted.read_bytes.get(), S::PAYLOAD_BYTES);
    assert!(wa.bytes().iter().all(|&byte| byte == 0xa5));

    let peers = [&right, &empty, &left, &right];
    let expected: Vec<_> = peers
        .iter()
        .map(|other| left.joint(&counted, other, &mut wb, &mut wa).unwrap())
        .collect();
    let mut output = [SetSketchJointEstimate::default(); 4];
    let mut reference = vec![0xa5; S::PAYLOAD_BYTES + 7];
    counted.reads.set(0);
    counted.read_bytes.set(0);
    left.joint_many_with_scratch(&counted, &peers, &mut output, &mut reference, &mut wa)
        .unwrap();
    assert_eq!(output, expected.as_slice());
    assert_eq!(counted.reads.get(), 4 * S::PAGE_COUNT as u32);
    assert_eq!(counted.read_bytes.get(), 4 * S::PAYLOAD_BYTES);
    assert!(reference[S::PAYLOAD_BYTES..].iter().all(|&x| x == 0xa5));
    counted.reads.set(0);
    left.joint_many(&counted, &peers, &mut output, &mut wb, &mut wa)
        .unwrap();
    assert_eq!(output, expected.as_slice());
    assert_eq!(counted.reads.get(), 4 * S::PAGE_COUNT as u32);
}

#[test]
fn joint_many_preserves_every_scalar_result_bit_across_geometries() {
    fn bits(x: &SetSketchJointEstimate) -> [u64; 8] {
        [
            x.left.to_bits(),
            x.right.to_bits(),
            x.union.to_bits(),
            x.intersection.to_bits(),
            x.jaccard.to_bits(),
            u64::from(x.left_greater_registers),
            u64::from(x.right_greater_registers),
            u64::from(x.equal_registers),
        ]
    }
    fn check<const M: usize, const B: u32>() {
        type S<const M: usize, const B: u32> = SetSketch<u64, M, B>;
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut left = S::<M, B>::new(&mut arena, 11).unwrap();
        let mut right = S::<M, B>::new(&mut arena, 11).unwrap();
        let empty = S::<M, B>::new(&mut arena, 11).unwrap();
        let mut a = NodeBuffer::new();
        let mut b = NodeBuffer::new();
        let (mut wa, mut wb) = (a.workspace(), b.workspace());
        fill(&mut left, &mut arena, 0..16, &mut wa);
        fill(&mut right, &mut arena, 8..24, &mut wa);
        let peers = [&right, &empty, &left, &right];
        for reference in [&left, &empty] {
            let mut expected = Vec::new();
            for other in peers {
                expected.push(reference.joint(&arena, other, &mut wb, &mut wa).unwrap());
            }
            let mut output = [SetSketchJointEstimate::default(); 4];
            for count in [0, 1, 4] {
                reference
                    .joint_many(
                        &arena,
                        &peers[..count],
                        &mut output[..count],
                        &mut wb,
                        &mut wa,
                    )
                    .unwrap();
                for (actual, expected) in output[..count].iter().zip(&expected) {
                    assert_eq!(bits(actual), bits(expected));
                }
            }
            let mut scratch = vec![0xff; S::<M, B>::PAYLOAD_BYTES];
            reference
                .joint_many_with_scratch(&arena, &peers, &mut output, &mut scratch, &mut wa)
                .unwrap();
            for (actual, expected) in output.iter().zip(&expected) {
                assert_eq!(bits(actual), bits(expected));
            }
        }
    }
    check::<16, 2000>();
    check::<256, 1001>();
    check::<2048, 1100>();
    check::<2053, 1001>();
    check::<32_768, 2000>();
}

#[test]
fn joint_many_rejects_bounds_contracts_and_roots_before_output_or_scratch() {
    type S = SetSketch<u64, 64>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let mut left = S::new(&mut arena, 5).unwrap();
    let right = S::new(&mut arena, 5).unwrap();
    let wrong_seed = S::new(&mut arena, 6).unwrap();
    let wrong_count = SetSketch::<u64, 128>::new(&mut arena, 5).unwrap();
    let wrong_base = SetSketch::<u64, 64, 2000>::new(&mut arena, 5).unwrap();
    let wrong_key = SetSketch::<FixedBytes<8>, 64>::new(&mut arena, 5).unwrap();
    let remote = S::new(&mut foreign, 5).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    left.observe(&mut arena, &1, &mut wa).unwrap();
    let sentinel = SetSketchJointEstimate {
        left: -1.0,
        ..SetSketchJointEstimate::default()
    };
    let mut output = [sentinel; 2];
    let mut scratch = [0xa5; S::PAYLOAD_BYTES];
    for peers in [[&right, &wrong_seed], [&right, &remote]] {
        assert!(
            left.joint_many_with_scratch(&arena, &peers, &mut output, &mut scratch, &mut wa)
                .is_err()
        );
        assert!(
            left.joint_many(&arena, &peers, &mut output, &mut wb, &mut wa)
                .is_err()
        );
    }
    assert!(
        left.joint_many_with_scratch(
            &arena,
            &[&wrong_count, &wrong_count],
            &mut output,
            &mut scratch,
            &mut wa,
        )
        .is_err()
    );
    assert!(
        left.joint_many_with_scratch(
            &arena,
            &[&wrong_base, &wrong_base],
            &mut output,
            &mut scratch,
            &mut wa,
        )
        .is_err()
    );
    assert!(
        left.joint_many_with_scratch(
            &arena,
            &[&wrong_key, &wrong_key],
            &mut output,
            &mut scratch,
            &mut wa,
        )
        .is_err()
    );
    assert_eq!(
        left.joint_many(&arena, &[&right], &mut output, &mut wb, &mut wa),
        Err(Error::Bounds)
    );
    assert_eq!(
        left.joint_many_with_scratch(
            &arena,
            &[&right, &right],
            &mut output,
            &mut scratch[..S::PAYLOAD_BYTES - 1],
            &mut wa,
        ),
        Err(Error::Bounds)
    );
    let too_many = vec![&right; SET_SKETCH_MAX_JOINT_BATCH + 1];
    assert_eq!(
        left.joint_many(&arena, &too_many, &mut output, &mut wb, &mut wa),
        Err(Error::Capacity)
    );
    assert!(
        left.joint_many(&foreign, &[&right, &right], &mut output, &mut wb, &mut wa)
            .is_err()
    );
    assert_eq!(output, [sentinel; 2]);
    assert_eq!(scratch, [0xa5; S::PAYLOAD_BYTES]);
}

#[test]
fn joint_many_rejects_saturated_and_corrupt_reference_and_peer_ranks() {
    type S = SetSketch<u64, 16, 2000, 16>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut valid = S::new(&mut arena, 9).unwrap();
    let mut damaged = S::new(&mut arena, 9).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    valid.observe(&mut arena, &1, &mut wa).unwrap();
    damaged.observe(&mut arena, &1, &mut wa).unwrap();
    let mut output = [SetSketchJointEstimate::default(); 2];
    for rank in [16u16, 17u16] {
        damaged
            .collection
            .write_at(&mut arena, 0, &rank.to_le_bytes())
            .unwrap();
        let expected_error = if rank == 16 {
            Error::InvalidInput("SetSketch joint saturated registers")
        } else {
            Error::Corrupt("SetSketch rank")
        };
        assert_eq!(
            damaged.joint_many(&arena, &[&valid, &valid], &mut output, &mut wb, &mut wa),
            Err(expected_error.clone())
        );
        assert_eq!(
            valid.joint_many(&arena, &[&valid, &damaged], &mut output, &mut wb, &mut wa),
            Err(expected_error)
        );
        assert_eq!(
            output[0],
            valid.joint(&arena, &valid, &mut wb, &mut wa).unwrap()
        );
    }
}

#[test]
fn union_is_exact_associative_idempotent_and_order_independent() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = SetSketch::<u64, 256>::new(&mut arena, 9).unwrap();
    let mut right = SetSketch::<u64, 256>::new(&mut arena, 9).unwrap();
    let mut union = SetSketch::<u64, 256>::new(&mut arena, 9).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    fill(&mut left, &mut arena, 0..100, &mut wa);
    fill(&mut right, &mut arena, 50..150, &mut wa);
    fill(&mut union, &mut arena, 0..150, &mut wa);
    left.merge(&mut arena, &right, &mut wb, &mut wa).unwrap();
    assert_eq!(registers(&left, &arena), registers(&union, &arena));
    assert_eq!(
        left.merge(&mut arena, &right, &mut wb, &mut wa)
            .unwrap()
            .pages_written,
        0
    );
    assert_eq!(
        left.joint(&arena, &union, &mut wb, &mut wa)
            .unwrap()
            .jaccard,
        1.0
    );
}

#[test]
fn expected_rejections_precede_mutation() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let mut left = SetSketch::<u64, 64>::new(&mut arena, 5).unwrap();
    let wrong_seed = SetSketch::<u64, 64>::new(&mut arena, 6).unwrap();
    let wrong_base = SetSketch::<u64, 64, 2000>::new(&mut arena, 5).unwrap();
    let wrong_count = SetSketch::<u64, 128>::new(&mut arena, 5).unwrap();
    let wrong_key = SetSketch::<FixedBytes<8>, 64>::new(&mut arena, 5).unwrap();
    let remote = SetSketch::<u64, 64>::new(&mut foreign, 5).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    left.observe(&mut arena, &1, &mut wa).unwrap();
    let before = registers(&left, &arena);
    assert!(
        left.merge(&mut arena, &wrong_seed, &mut wb, &mut wa)
            .is_err()
    );
    assert!(
        left.merge(&mut arena, &wrong_base, &mut wb, &mut wa)
            .is_err()
    );
    assert!(
        left.merge(&mut arena, &wrong_count, &mut wb, &mut wa)
            .is_err()
    );
    assert!(
        left.merge(&mut arena, &wrong_key, &mut wb, &mut wa)
            .is_err()
    );
    assert!(left.merge(&mut arena, &remote, &mut wb, &mut wa).is_err());
    assert!(left.observe(&mut foreign, &2, &mut wa).is_err());
    assert!(left.estimate(&foreign, &mut wa).is_err());
    assert!(left.clear(&mut foreign).is_err());
    assert_eq!(registers(&left, &arena), before);
}

#[test]
fn finite_range_empty_and_saturated_boundaries() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = SetSketch::<u64, 32, 2000, 16>::new(&mut arena, 0).unwrap();
    let empty = SetSketch::<u64, 32, 2000, 16>::new(&mut arena, 0).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    assert_eq!(
        left.joint(&arena, &empty, &mut wb, &mut wa)
            .unwrap()
            .jaccard,
        1.0
    );
    left.observe(&mut arena, &1, &mut wa).unwrap();
    assert_eq!(
        left.joint(&arena, &empty, &mut wb, &mut wa)
            .unwrap()
            .jaccard,
        0.0
    );
    // Controlled finite-register states independently exercise the censored
    // estimator, including mixed lower/upper endpoints and exact saturation.
    let mut state = [0u8; 64];
    for (index, pair) in state.chunks_exact_mut(2).enumerate() {
        pair.copy_from_slice(
            &(if index < 8 {
                0u16
            } else if index < 16 {
                16
            } else {
                4
            })
            .to_le_bytes(),
        );
    }
    left.collection.write_at(&mut arena, 0, &state).unwrap();
    let estimate = left.estimate(&arena, &mut wa).unwrap();
    assert!(estimate.estimate.is_finite() && estimate.estimate > 0.0);
    assert_eq!(estimate.zero_registers, 8);
    assert_eq!(estimate.saturated_registers, 8);
    assert!(left.joint(&arena, &empty, &mut wb, &mut wa).is_err());
    for pair in state.chunks_exact_mut(2) {
        pair.copy_from_slice(&16u16.to_le_bytes());
    }
    left.collection.write_at(&mut arena, 0, &state).unwrap();
    let estimate = left.estimate(&arena, &mut wa).unwrap();
    assert_eq!(estimate.status, SetSketchStatus::RegisterRangeSaturated);
    assert_eq!(estimate.estimate, f64::INFINITY);
    left.collection
        .write_at(&mut arena, 0, &17u16.to_le_bytes())
        .unwrap();
    assert_eq!(
        left.estimate(&arena, &mut wa).unwrap_err(),
        Error::Corrupt("SetSketch rank")
    );
}

#[test]
fn correction_series_match_direct_infinite_sums() {
    for base in [1.001f64, 1.1, 2.0] {
        for x in [0.01f64, 0.25, 0.9, 0.999] {
            let mut lower = 0.0;
            let mut upper = 0.0;
            for i in 0..100_000 {
                let f = base.powi(i);
                let term = f * (x.powf(f) - x.powf(base * f));
                if term.is_finite() {
                    lower += term;
                }
                let f = base.powi(-i - 1);
                upper += f * (x.powf(f) - x.powf(base * f));
            }
            assert!((sigma(base, x) - lower).abs() < 1e-9);
            assert!((tau(base, x) - upper).abs() < 1e-11);
        }
    }
}

#[test]
fn joint_optimizer_recovers_constructed_multinomial_likelihood() {
    for base in [1.001f64, 1.1, 2.0] {
        for u in [0.2f64, 0.5, 0.7] {
            let v = 1.0 - u;
            for fraction in [0.0f64, 0.25, 0.75, 1.0] {
                let j = fraction * (u / v).min(v / u);
                let p = |x: f64| -(1.0 - x * (1.0 - 1.0 / base)).ln() / base.ln();
                let greater = (p(u - v * j) * 1_000_000.0).round() as u32;
                let less = (p(v - u * j) * 1_000_000.0).round() as u32;
                let estimate = joint_maximum(base, u, [greater, less, 1_000_000 - greater - less]);
                assert!(
                    (estimate - j).abs() < 5e-6,
                    "b={base} u={u} j={j} got={estimate}"
                );
            }
        }
    }
}

#[test]
fn seeded_cardinality_and_similarity_ensembles() {
    let mut cardinality_squared_error = 0.0;
    let mut similarity_squared_error = 0.0;
    let mut singleton_sum = 0.0;
    for seed in 0..20u64 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut left = SetSketch::<u64, 256>::new(&mut arena, seed).unwrap();
        let mut right = SetSketch::<u64, 256>::new(&mut arena, seed).unwrap();
        let mut a = NodeBuffer::new();
        let mut b = NodeBuffer::new();
        let (mut wa, mut wb) = (a.workspace(), b.workspace());
        left.observe(&mut arena, &0, &mut wa).unwrap();
        singleton_sum += left.estimate(&arena, &mut wa).unwrap().estimate;
        fill(&mut left, &mut arena, 1..400, &mut wa);
        fill(&mut right, &mut arena, 200..600, &mut wa);
        let cardinality = left.estimate(&arena, &mut wa).unwrap().estimate;
        cardinality_squared_error += (cardinality / 400.0 - 1.0).powi(2);
        let joint = left.joint(&arena, &right, &mut wb, &mut wa).unwrap();
        similarity_squared_error += (joint.jaccard - 1.0 / 3.0).powi(2);
        assert!(joint.intersection <= joint.left.min(joint.right));
    }
    assert!((singleton_sum / 20.0 - 1.0).abs() < 0.06);
    assert!((cardinality_squared_error / 20.0).sqrt() < 0.10);
    assert!((similarity_squared_error / 20.0).sqrt() < 0.055);
}

#[test]
fn batch_observations_preserve_scalar_registers_and_intermediate_increase_counts() {
    fn check<const M: usize, const B: u32, const Q: u16>() {
        type S<const M: usize, const B: u32, const Q: u16> = SetSketch<u64, M, B, Q>;
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar = S::<M, B, Q>::new(&mut arena, 91).unwrap();
        let mut batch = S::<M, B, Q>::new(&mut arena, 91).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut scratch: [SetSketchBatchEntry; 17] = core::array::from_fn(|_| Default::default());
        let keys: Vec<_> = (0..151).map(|i| i * 197 % 73).collect();
        for keys in keys.chunks(scratch.len()) {
            let mut increases = 0;
            for key in keys {
                increases += scalar
                    .observe(&mut arena, key, &mut workspace)
                    .unwrap()
                    .registers_increased;
            }
            let stats = batch
                .observe_many(&mut arena, keys, &mut scratch, &mut workspace)
                .unwrap();
            assert_eq!(stats.registers_increased, increases);
            assert_eq!(stats.pages_read as usize, S::<M, B, Q>::PAGE_COUNT);
            assert!(stats.pages_written <= stats.pages_read);
            assert_eq!(registers(&batch, &arena), registers(&scalar, &arena));
        }
        assert_eq!(
            batch.estimate(&arena, &mut workspace).unwrap(),
            scalar.estimate(&arena, &mut workspace).unwrap()
        );
        let before = registers(&batch, &arena);
        assert!(
            batch
                .observe_many(&mut arena, &[1, 2], &mut scratch[..1], &mut workspace)
                .is_err()
        );
        assert!(
            batch
                .observe_many(
                    &mut arena,
                    &vec![0; SET_SKETCH_MAX_BATCH + 1],
                    &mut scratch,
                    &mut workspace
                )
                .is_err()
        );
        let mut foreign = Arena::format(VecMemory::new()).unwrap();
        assert!(
            batch
                .observe_many(&mut foreign, &[1], &mut scratch, &mut workspace)
                .is_err()
        );
        assert_eq!(registers(&batch, &arena), before);
        assert_eq!(
            batch
                .observe_many(&mut arena, &[], &mut [], &mut workspace)
                .unwrap(),
            SetSketchUpdate::default()
        );
    }
    check::<19, 1001, 65_535>();
    check::<2053, 1001, 65_535>();
    check::<65, 2000, 65_535>();
    check::<19, 1001, 31>();
}

#[test]
fn fresh_large_batch_retains_every_input_order_increase_and_exact_rank() {
    fn check<const B: u32, const Q: u16>() {
        type S<const B: u32, const Q: u16> = SetSketch<u64, 128, B, Q>;
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut sketch = S::<B, Q>::new(&mut arena, 91).unwrap();
        let keys: Vec<u64> = (0..1024).map(|n| (n * 197) % 733).collect();
        let mut expected = [0u16; 128];
        let mut increases = 0;
        let log_base = S::<B, Q>::base().ln();
        for key in &keys {
            let first = xxh64(&key.to_le_bytes(), 91);
            for (register, old) in expected.iter_mut().enumerate() {
                let mut input = [0; 16];
                input[..8].copy_from_slice(&first.to_le_bytes());
                input[8..].copy_from_slice(&(register as u64).to_le_bytes());
                let hash = xxh64(&input, 91 ^ 0x5365_7453_6b65_7463);
                let uniform = ((hash >> 12) as f64 + 0.5) / 4_503_599_627_370_496.0;
                let rank = S::<B, Q>::rank(uniform, log_base);
                if rank > *old {
                    *old = rank;
                    increases += 1;
                }
            }
        }
        let mut scratch: Vec<_> = keys
            .iter()
            .map(|_| SetSketchBatchEntry::default())
            .collect();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let stats = sketch
            .observe_many(&mut arena, &keys, &mut scratch, &mut ws)
            .unwrap();
        assert_eq!(stats.registers_increased, increases);
        assert_eq!(registers(&sketch, &arena), expected);
        assert_eq!(
            sketch
                .observe_many(&mut arena, &keys, &mut scratch, &mut ws)
                .unwrap()
                .registers_increased,
            0
        );
    }
    check::<1001, 65_535>();
    check::<1065, 65_535>();
    check::<2000, 65_535>();
    check::<1001, 31>();
}

#[test]
fn sketch_batch_late_mutation_faults_trap() {
    struct FailWrite<'a> {
        inner: &'a mut dyn Storage,
        left: usize,
    }
    impl Storage for FailWrite<'_> {
        fn root(&self) -> crate::Root {
            self.inner.root()
        }
        fn allocate(&mut self, owner: CollectionId) -> Result<crate::Block> {
            self.inner.allocate(owner)
        }
        fn validate(&self, owner: CollectionId) -> Result<()> {
            self.inner.validate(owner)
        }
        fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
            self.inner.read(block, at, out)
        }
        fn read_collection(
            &self,
            block: CollectionBlockRef<'_>,
            at: u64,
            out: &mut [u8],
        ) -> Result<()> {
            self.inner.read_collection(block, at, out)
        }
        fn write_collection(
            &mut self,
            block: CollectionBlockRef<'_>,
            at: u64,
            bytes: &[u8],
        ) -> Result<()> {
            if self.left == 0 {
                return Err(Error::Capacity);
            }
            self.left -= 1;
            self.inner.write_collection(block, at, bytes)
        }
        fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
            if self.left == 0 {
                return Err(Error::Capacity);
            }
            self.left -= 1;
            self.inner.write(block, at, bytes)
        }
    }
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut set = SetSketch::<u64, 2053>::new(&mut arena, 91).unwrap();
    let mut q = crate::qsketch::QSketch::<u64, 4099>::new(&mut arena, 91).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    set.observe(&mut arena, &0, &mut w).unwrap();
    q.observe(&mut arena, &0, &mut w).unwrap();
    let keys: Vec<_> = (1..34).collect();
    let mut ss: [SetSketchBatchEntry; 33] = core::array::from_fn(|_| Default::default());
    let mut qs: [crate::qsketch::QSketchBatchEntry; 33] =
        core::array::from_fn(|_| Default::default());
    let mut failing = FailWrite {
        inner: &mut arena,
        left: 1,
    };
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = set.observe_many(&mut failing, &keys, &mut ss, &mut w);
        }))
        .is_err()
    );
    failing.left = 1;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = q.observe_many(&mut failing, &keys, &mut qs, &mut w);
        }))
        .is_err()
    );
}
