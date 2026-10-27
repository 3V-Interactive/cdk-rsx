use super::*;
use std::{vec, vec::Vec};

struct Row {
    public: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
}

impl Row {
    fn item(&self) -> Item<'_> {
        Item {
            public_key: &self.public,
            message: &self.message,
            signature: &self.signature,
        }
    }
}

fn hash_row(seed: u8, length: usize) -> Row {
    let public: Vec<_> = (0..32)
        .map(|i| seed.wrapping_add(3u8.wrapping_mul(i)))
        .collect();
    let mut signature = vec![0u8; 64];
    for (i, byte) in signature[..32].iter_mut().enumerate() {
        *byte = seed.wrapping_mul(7).wrapping_add(5 * i as u8);
    }
    signature[63] = 1;
    Row {
        public,
        message: (0..length)
            .map(|i| {
                seed.wrapping_mul(11)
                    .wrapping_add(13u8.wrapping_mul(i as u8))
            })
            .collect(),
        signature,
    }
}

fn point_row(seed: u8, length: usize) -> Row {
    let mut row = hash_row(seed, length);
    row.public =
        crate::tests::hex("79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
    row.signature[..32].copy_from_slice(&row.public);
    row.signature[32..].copy_from_slice(&Scalar::from(u64::from(seed) + 1).to_bytes());
    row
}

fn streaming_digest(item: Item<'_>) -> [u8; 32] {
    // Independently process the full standard message from the IV: no fixed
    // challenge midstate, block layout or SIMD helper is used by this oracle.
    let tag = Sha256::digest(b"BIP0340/challenge");
    Sha256::new()
        .chain_update(tag)
        .chain_update(tag)
        .chain_update(&item.signature[..32])
        .chain_update(item.public_key)
        .chain_update(item.message)
        .finalize()
        .into()
}

#[test]
fn four_challenge_digests_match_independent_python_hashlib_hex_vectors() {
    // Python 3 hashlib, with seed=0..7 and i=0..31:
    // tag=sha256(b"BIP0340/challenge").digest()
    // P=bytes((seed+3*i)%256 for i in range(32))
    // R=bytes((7*seed+5*i)%256 for i in range(32))
    // m=bytes((11*seed+13*i)%256 for i in range(32))
    // sha256(tag+tag+R+P+m).hexdigest()
    let expected = [
        "b687d460c739b6e19a996b36d6ea47fa796b99f88f53c99c10d231d0955ed5f6",
        "6061c9798b3596aa77bf922512c38ca03a0c6d176d34d0f633dd2e4ca1492d35",
        "c1a206c33b97e8ac14838ea1867f375889285dff4d1d3dedd9dcf4c245406041",
        "c7f7640d399b22698254cecada09b5ee355602442b1633f1e56c7f87554d756f",
        "dc012e604b180fe328baa80a5bcc1f952080992be4f0fb58ccde00122bc66605",
        "9e87a55b550bf2d8f1964d3406b2d7ccd6e43db7c686617c1283e650c9e7d48e",
        "3fe0399cfe906b750b55156cf1cec5ed0cbbc02b7f49c10e6c295514a48d37c9",
        "4d82bddb2454d7e1ebb6d1a2960bbd8ca3f2b49c345a2d25de480f479b420628",
    ];
    let rows: Vec<_> = (0..8).map(|seed| hash_row(seed, 32)).collect();
    for (group, chunk) in rows.chunks_exact(4).enumerate() {
        let items = core::array::from_fn(|lane| chunk[lane].item());
        let digests = challenge_hash32_four(items);
        let scalars = challenge_scalars4(items, &challenge_prefix());
        for lane in 0..4 {
            assert_eq!(
                digests[lane].as_slice(),
                crate::tests::hex(expected[4 * group + lane])
            );
            assert_eq!(digests[lane], streaming_digest(items[lane]));
            assert_eq!(
                scalars[lane],
                <Scalar as Reduce<U256>>::reduce_bytes(&digests[lane].into())
            );
        }
    }
}

#[test]
fn four_way_and_scalar_challenges_match_every_row_of_100_and_105() {
    for count in [100, 105] {
        let rows: Vec<_> = (0..count).map(|seed| hash_row(seed as u8, 32)).collect();
        let prefix = challenge_prefix();
        let mut chunks = rows.chunks_exact(4);
        for chunk in chunks.by_ref() {
            let items = core::array::from_fn(|lane| chunk[lane].item());
            let digests = challenge_hash32_four(items);
            let scalars = challenge_scalars4(items, &prefix);
            for lane in 0..4 {
                let item = items[lane];
                let expected = streaming_digest(item);
                assert_eq!(digests[lane], expected);
                assert_eq!(
                    digests[lane],
                    challenge_hash32(
                        item.public_key.try_into().unwrap(),
                        item.signature[..32].try_into().unwrap(),
                        item.message.try_into().unwrap(),
                    )
                );
                assert_eq!(
                    scalars[lane],
                    <Scalar as Reduce<U256>>::reduce_bytes(&expected.into())
                );
            }
        }
        assert_eq!(chunks.remainder().len(), count % 4);
        for row in chunks.remainder() {
            let item = row.item();
            assert_eq!(
                challenge_with_prefix(
                    &prefix,
                    item.public_key.try_into().unwrap(),
                    item.signature[..32].try_into().unwrap(),
                    item.message,
                ),
                <Scalar as Reduce<U256>>::reduce_bytes(&streaming_digest(item).into())
            );
        }
    }
}

#[test]
fn ragged_four_row_groups_preserve_standard_padding_at_hash_boundaries() {
    for length in [
        0, 1, 31, 32, 33, 55, 56, 57, 63, 64, 65, 119, 120, 121, 256, 2048,
    ] {
        let rows = [
            hash_row(9, 32),
            hash_row(13, length),
            hash_row(27, 32),
            hash_row(41, length),
        ];
        let items = rows.each_ref().map(Row::item);
        let scalars = challenge_scalars4(items, &challenge_prefix());
        for lane in 0..4 {
            assert_eq!(
                scalars[lane],
                <Scalar as Reduce<U256>>::reduce_bytes(&streaming_digest(items[lane]).into()),
                "length {length}, lane {lane}"
            );
        }
    }
}

#[test]
fn preparation_preserves_each_challenge_scalar_point_and_partial_group() {
    for count in [1, 2, 3, 4, 5, 6, 7, 100, 105] {
        for ragged in [false, true] {
            let rows: Vec<_> = (0..count)
                .map(|seed| point_row(seed as u8, if ragged && seed % 3 == 1 { 33 } else { 32 }))
                .collect();
            let items: Vec<_> = rows.iter().map(Row::item).collect();
            crate::tests::with_workspace(count, |workspace| {
                assert_eq!(
                    prepare(&items, workspace, Algorithm::BinaryStraus),
                    transcript_hash(&items)
                );
                for (i, item) in items.iter().copied().enumerate() {
                    assert_eq!(workspace.terms[2 * i].point, AffinePoint::GENERATOR);
                    assert_eq!(workspace.terms[2 * i + 1].point, AffinePoint::GENERATOR);
                    assert_eq!(workspace.terms[2 * i].scalar, Scalar::from(i as u64 + 1));
                    assert_eq!(
                        workspace.terms[2 * i + 1].scalar,
                        <Scalar as Reduce<U256>>::reduce_bytes(&streaming_digest(item).into())
                    );
                }
            });
        }
    }
}

#[test]
fn grouped_preparation_retains_shape_point_and_canonical_scalar_errors() {
    let order =
        crate::tests::hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
    for bad_index in [0, 3, 4, 6] {
        for kind in 0..5 {
            let mut rows: Vec<_> = (0..7).map(|seed| point_row(seed, 32)).collect();
            let expected = match kind {
                0 => {
                    rows[bad_index].public.pop();
                    Error::PublicKey(bad_index)
                }
                1 => {
                    rows[bad_index].signature.pop();
                    Error::Signature(bad_index)
                }
                2 => {
                    rows[bad_index].public.fill(0xff);
                    Error::PublicKey(bad_index)
                }
                3 => {
                    rows[bad_index].signature[..32].fill(0xff);
                    Error::Signature(bad_index)
                }
                _ => {
                    rows[bad_index].signature[32..].copy_from_slice(&order);
                    Error::Signature(bad_index)
                }
            };
            let items: Vec<_> = rows.iter().map(Row::item).collect();
            crate::tests::with_workspace(7, |workspace| {
                assert_eq!(
                    prepare(&items, workspace, Algorithm::BinaryStraus),
                    Err(expected)
                );
            });
        }
    }
}

#[test]
fn supplied_challenge_never_bypasses_canonical_s_or_writes_a_rejected_row() {
    let mut row = point_row(0, 32);
    let mut terms = [Term::ZERO; 2];
    for bytes in [
        [0u8; 32],
        Scalar::ONE.to_bytes().into(),
        (-Scalar::ONE).to_bytes().into(),
    ] {
        row.signature[32..].copy_from_slice(&bytes);
        assert_eq!(
            store_prepared_item_with_challenge(
                row.item(),
                0,
                AffinePoint::GENERATOR,
                AffinePoint::GENERATOR,
                &mut terms,
                Scalar::from(17u64),
            ),
            Ok(())
        );
        assert_eq!(terms[1].scalar, Scalar::from(17u64));
    }
    let before = terms;
    row.signature[32..].fill(0xff);
    assert_eq!(
        store_prepared_item_with_challenge(
            row.item(),
            0,
            AffinePoint::GENERATOR,
            AffinePoint::GENERATOR,
            &mut terms,
            Scalar::from(19u64),
        ),
        Err(Error::Signature(0))
    );
    for (actual, expected) in terms.iter().zip(before) {
        assert_eq!(actual.point, expected.point);
        assert_eq!(actual.scalar, expected.scalar);
    }
}

#[test]
fn grouping_preserves_batch_message_and_workspace_admission_bounds() {
    let mut row = point_row(0, MAX_MESSAGE_BYTES);
    assert_eq!(validate_shape(&[row.item()]), Ok(()));
    row.message.push(0);
    assert_eq!(validate_shape(&[row.item()]), Err(Error::MessageBounds));
    row.message.pop();
    assert_eq!(validate_shape(&[row.item(); 16]), Ok(()));
    assert_eq!(validate_shape(&[row.item(); 17]), Err(Error::MessageBounds));
    assert_eq!(validate_shape(&[]), Err(Error::BatchSize));
    let small = point_row(1, 32);
    assert_eq!(validate_shape(&[small.item(); MAX_BATCH]), Ok(()));
    assert_eq!(
        validate_shape(&[small.item(); MAX_BATCH + 1]),
        Err(Error::BatchSize)
    );
    crate::tests::with_workspace(3, |workspace| {
        assert_eq!(
            prepare(&[small.item(); 4], workspace, Algorithm::BinaryStraus),
            Err(Error::Workspace)
        );
    });
}
