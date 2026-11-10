use super::*;
use crate::FixedBytes;

// Generated with the independent official xxHash v0.8.3 C reference, seed zero
// plus two nonzero seeds. The source/header receipt and raw vectors live under
// playground/minima-collections-20261021/results/filters/oracle.
#[test]
fn xxh64_matches_official_reference_across_all_tail_and_stripe_boundaries() {
    let bytes: Vec<_> = (0..4096).map(|at| at as u8).collect();
    for (len, seed, expected) in [
        (0, 0x0000000000000000, 0xef46db3751d8e999),
        (1, 0x0000000000000000, 0xe934a84adb052768),
        (3, 0x0000000000000000, 0xe5c7bb4533bc65dd),
        (4, 0x0000000000000000, 0xffced8604453cc1e),
        (7, 0x0000000000000000, 0x14cc643f630c72d2),
        (8, 0x0000000000000000, 0x884a173614b81b8d),
        (15, 0x0000000000000000, 0xa948f5f0f6abac2d),
        (16, 0x0000000000000000, 0x44b6ef2fb84169f7),
        (31, 0x0000000000000000, 0xc346d2b59b4d8ee1),
        (32, 0x0000000000000000, 0xcbf59c5116ff32b4),
        (33, 0x0000000000000000, 0x0c535d1acafb8ead),
        (63, 0x0000000000000000, 0xe26aa9e2a95f8e4f),
        (64, 0x0000000000000000, 0xf7c67301db6713f0),
        (65, 0x0000000000000000, 0xc31eb63b2ae4465b),
        (100, 0x0000000000000000, 0x6ac1e58032166597),
        (512, 0x0000000000000000, 0x7b3bfcaac0348ac0),
        (4096, 0x0000000000000000, 0x0f6e64be186af6a4),
        (0, 0x0000000000000001, 0xd5afba1336a3be4b),
        (1, 0x0000000000000001, 0x771917c7f6ee2451),
        (3, 0x0000000000000001, 0xa2168d89c582b451),
        (4, 0x0000000000000001, 0x94506f8c7e5870a9),
        (7, 0x0000000000000001, 0xaf4c5311c47c77b7),
        (8, 0x0000000000000001, 0x9d2b7c7354fe4e23),
        (15, 0x0000000000000001, 0xc60aa95976ed0e4e),
        (16, 0x0000000000000001, 0xdd4230f47b0d28c1),
        (31, 0x0000000000000001, 0xf031031d65977dfc),
        (32, 0x0000000000000001, 0xd74e6766ce9dba94),
        (33, 0x0000000000000001, 0xa371825f4210fe99),
        (63, 0x0000000000000001, 0x5264ec0719e10595),
        (64, 0x0000000000000001, 0x3ce5bdf7575926c0),
        (65, 0x0000000000000001, 0xc99ab598618e37c3),
        (100, 0x0000000000000001, 0x3d19a3a2098a7023),
        (512, 0x0000000000000001, 0x9430a93ace18b966),
        (4096, 0x0000000000000001, 0x56a5998059d44c19),
        (0, 0x123456789abcdef0, 0x7fef5b0c316777ed),
        (1, 0x123456789abcdef0, 0x0a9efd78b83ca7a4),
        (3, 0x123456789abcdef0, 0x1eef4d8d8d0a4655),
        (4, 0x123456789abcdef0, 0x1a725257c823a7de),
        (7, 0x123456789abcdef0, 0x8b80eabe2289dfaf),
        (8, 0x123456789abcdef0, 0x3628c1fc52d8cfda),
        (15, 0x123456789abcdef0, 0x858f60062275a44b),
        (16, 0x123456789abcdef0, 0x451a6e6a9fe0a5cc),
        (31, 0x123456789abcdef0, 0x4dc93917dd69cc0f),
        (32, 0x123456789abcdef0, 0xee4cfa0342f3ee7b),
        (33, 0x123456789abcdef0, 0xcb469aa381b2d18b),
        (63, 0x123456789abcdef0, 0x77066d2e3628f795),
        (64, 0x123456789abcdef0, 0x5ef63339845139fe),
        (65, 0x123456789abcdef0, 0x1e15b901e0c2d201),
        (100, 0x123456789abcdef0, 0x31da36536b451675),
        (512, 0x123456789abcdef0, 0xfea15368d4067896),
        (4096, 0x123456789abcdef0, 0xf0c3f5335d96f7ec),
    ] {
        assert_eq!(
            xxh64(&bytes[..len], seed),
            expected,
            "len={len} seed={seed}"
        );
    }
}

#[test]
fn fixed_u64_hashes_exact_little_endian_identity_bytes() {
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    for (key, expected) in [
        (0u64, 0x34c96acdcadb1bbb),
        (1u64, 0x9f29cb17a2a49995),
        (2u64, 0xeac73e4044e82db0),
        (7u64, 0x0876cd406afde455),
        (42u64, 0xb556806fb6d14353),
        (12345678u64, 0xe4fc629b8375452c),
        (18446744073709551615u64, 0x85d136adb773c6c9),
    ] {
        assert_eq!(hash_key(&key, 0, &mut workspace), expected);
    }
    let exact = FixedBytes::<32>(core::array::from_fn(|at| at as u8));
    assert_eq!(hash_key(&exact, 0, &mut workspace), 0xcbf59c5116ff32b4);
    assert_eq!(hash_key(&(), 0, &mut workspace), 0xef46db3751d8e999);
}

#[test]
fn prepared_pair_is_exact_xxh64_of_both_little_endian_lanes() {
    let first = 0x0706_0504_0302_0100;
    let second = 0x0f0e_0d0c_0b0a_0908;
    for (seed, expected) in [
        (0, 0x44b6_ef2f_b841_69f7),
        (1, 0xdd42_30f4_7b0d_28c1),
        (0x1234_5678_9abc_def0, 0x451a_6e6a_9fe0_a5cc),
    ] {
        assert_eq!(Xxh64Pair::new(first, seed).hash(second), expected);
        assert_eq!(
            Xxh64Pair::new(first, seed).hash_prepared_second(&Xxh64Word::new(second)),
            expected
        );
    }
    for seed in [0, 1, u64::MAX, 0x5365_7453_6b65_7463, 0x5153_6b65_7463_6831] {
        for first in [0, 1, u64::MAX, 1 << 63, 0x5f13_4cae_19d2_7b06] {
            let prepared = Xxh64Pair::new(first, seed);
            let mut bytes = [0; 16];
            bytes[..8].copy_from_slice(&first.to_le_bytes());
            for second in (0..=65_536u64).step_by(13).chain([1 << 63, u64::MAX]) {
                bytes[8..].copy_from_slice(&second.to_le_bytes());
                assert_eq!(prepared.hash(second), xxh64(&bytes, seed));
                assert_eq!(
                    prepared.hash_prepared_second(&Xxh64Word::new(second)),
                    xxh64(&bytes, seed)
                );
            }
        }
    }
}

#[test]
fn fixed_short_paths_preserve_general_xxh64_for_all_supported_widths() {
    fn check<const N: usize>(state: &mut u64) {
        let mut buffer = crate::NodeBuffer::new();
        for _ in 0..4096 {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            let seed = *state;
            let bytes =
                core::array::from_fn(|at| seed.rotate_left((at as u32).wrapping_mul(7)) as u8);
            let key = FixedBytes::<N>(bytes);
            assert_eq!(
                hash_key(&key, seed, &mut buffer.workspace()),
                xxh64(&bytes, seed),
                "width={N} seed={seed}"
            );
        }
    }
    let mut state = 0x6a09_e667_f3bc_c909;
    check::<0>(&mut state);
    check::<1>(&mut state);
    check::<2>(&mut state);
    check::<4>(&mut state);
    check::<8>(&mut state);
    check::<16>(&mut state);
    check::<31>(&mut state);
    check::<32>(&mut state);
    check::<65>(&mut state);
}

#[test]
fn every_cuckoo_fingerprint_and_prepared_word_keeps_the_seeded_hash() {
    for seed in [0, 1, u64::MAX, 0x6375_636b_6f6f_0001] {
        for value in 0..=u16::MAX {
            assert_eq!(xxh64_u16(value, seed), xxh64(&value.to_le_bytes(), seed));
        }
        for value in (0..=65_536u64)
            .step_by(7)
            .chain([1 << 63, u64::MAX, 0x0706_0504_0302_0100])
        {
            assert_eq!(
                Xxh64Word::new(value).hash(seed),
                xxh64(&value.to_le_bytes(), seed)
            );
        }
    }
}
