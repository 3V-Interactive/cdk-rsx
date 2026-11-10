use super::{Aes128, BatchScratch};
use aes::cipher::{BlockEncrypt, KeyInit};
use zeroize::ZeroizeOnDrop;

fn hex16(hex: &str) -> [u8; 16] {
    assert_eq!(hex.len(), 32);
    core::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
}

fn reference(key: &[u8; 16], input: &[[u8; 16]; 4]) -> [[u8; 16]; 4] {
    let cipher = aes::Aes128Enc::new(key.into());
    let mut blocks = input.map(aes::Block::from);
    cipher.encrypt_blocks(&mut blocks);
    core::array::from_fn(|i| blocks[i].into())
}

fn check_all_apis(key: &[u8; 16], input: &[[u8; 16]; 4], expected: &[[u8; 16]; 4]) {
    let cipher = Aes128::new(key);
    let mut four = [[0xa5; 16]; 4];
    cipher.encrypt_four(input, &mut four);
    assert_eq!(&four, expected);
    four = *input;
    cipher.encrypt_four_in_place(&mut four);
    assert_eq!(&four, expected);

    for offset in [0, 2] {
        let pair = [input[offset], input[offset + 1]];
        let mut two = [[0xa5; 16]; 2];
        cipher.encrypt_two(&pair, &mut two);
        assert_eq!(two, [expected[offset], expected[offset + 1]]);
        two = pair;
        cipher.encrypt_two_in_place(&mut two);
        assert_eq!(two, [expected[offset], expected[offset + 1]]);
    }

    for i in 0..4 {
        let mut block = [0xa5; 16];
        cipher.encrypt_block(&input[i], &mut block);
        assert_eq!(block, expected[i]);
        block = input[i];
        cipher.encrypt_block_in_place(&mut block);
        assert_eq!(block, expected[i]);
    }
}

#[test]
fn fips_197_aes128_example() {
    let key = hex16("000102030405060708090a0b0c0d0e0f");
    let input = hex16("00112233445566778899aabbccddeeff");
    let expected = hex16("69c4e0d86a7b0430d8cdb78070b4c55a");
    check_all_apis(&key, &[input; 4], &[expected; 4]);
}

#[test]
fn sp800_38a_f1_1_four_independent_blocks() {
    let key = hex16("2b7e151628aed2a6abf7158809cf4f3c");
    let input = [
        hex16("6bc1bee22e409f96e93d7e117393172a"),
        hex16("ae2d8a571e03ac9c9eb76fac45af8e51"),
        hex16("30c81c46a35ce411e5fbc1191a0a52ef"),
        hex16("f69f2445df4f9b17ad2b417be66c3710"),
    ];
    let expected = [
        hex16("3ad77bb40d7a3660a89ecaf32466ef97"),
        hex16("f5d3d58503b9699de785895a96fdbaaf"),
        hex16("43b1cd7f598ece23881b00e3ed030688"),
        hex16("7b0c785e27e8ad3f8223207104725dd4"),
    ];
    check_all_apis(&key, &input, &expected);
    let reversed = [input[3], input[2], input[1], input[0]];
    let reversed_expected = [expected[3], expected[2], expected[1], expected[0]];
    check_all_apis(&key, &reversed, &reversed_expected);
}

#[test]
fn zero_key_zero_block_known_answer() {
    check_all_apis(
        &[0; 16],
        &[[0; 16]; 4],
        &[hex16("66e94bd4ef8a2c3b884cfa59ca342b2e"); 4],
    );
}

#[test]
fn every_nibble_key_and_input_pattern_matches_registry_aes() {
    // Exhaust all 16 x 16 nibble patterns, in both halves of every byte and
    // distinct lane/byte positions. This is a bounded differential corpus,
    // rather than a claim to exhaust the 128-bit key or block spaces.
    for key_nibble in 0u8..16 {
        let key =
            core::array::from_fn(|i| (key_nibble << 4) | ((key_nibble.wrapping_add(i as u8)) & 15));
        for input_nibble in 0u8..16 {
            let input = core::array::from_fn(|lane| {
                core::array::from_fn(|i| {
                    (((input_nibble.wrapping_add(lane as u8)) & 15) << 4)
                        | ((input_nibble.wrapping_add(i as u8)) & 15)
                })
            });
            check_all_apis(&key, &input, &reference(&key, &input));
        }
    }
}

#[test]
fn every_key_and_block_bit_position_matches_registry_aes() {
    for bit in 0..128 {
        let mut key = [0; 16];
        key[bit / 8] = 1 << (bit % 8);
        let mut input = [[0; 16]; 4];
        input[0][bit / 8] = 1 << (bit % 8);
        input[1][15 - bit / 8] = 0x80 >> (bit % 8);
        input[2] = [0xff; 16];
        input[2][bit / 8] ^= 1 << (bit % 8);
        input[3] = key.map(|byte| !byte);
        check_all_apis(&key, &input, &reference(&key, &input));
    }
}

#[test]
fn deterministic_full_byte_corpus_matches_registry_aes() {
    // Public test data only. This generator is not an algorithm API or RNG.
    let mut state = 0xd7c3_286a_97bd_41e5u64;
    for _case in 0..256 {
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        };
        let key = core::array::from_fn(|_| next());
        let input = core::array::from_fn(|_| core::array::from_fn(|_| next()));
        check_all_apis(&key, &input, &reference(&key, &input));
    }
}

#[test]
fn unaligned_borrowed_buffers_preserve_adjacent_bytes() {
    let key = hex16("2b7e151628aed2a6abf7158809cf4f3c");
    let input = hex16("6bc1bee22e409f96e93d7e117393172a");
    let expected = hex16("3ad77bb40d7a3660a89ecaf32466ef97");
    let cipher = Aes128::new(&key);
    let mut input_storage = [0x93; 19];
    input_storage[1..17].copy_from_slice(&input);
    let mut output_storage = [0xa7; 21];
    let borrowed_input: &[u8; 16] = input_storage[1..17].try_into().unwrap();
    let borrowed_output: &mut [u8; 16] = (&mut output_storage[3..19]).try_into().unwrap();
    cipher.encrypt_block(borrowed_input, borrowed_output);
    assert_eq!(&output_storage[3..19], &expected);
    assert_eq!(&output_storage[..3], &[0xa7; 3]);
    assert_eq!(&output_storage[19..], &[0xa7; 2]);
    assert_eq!(input_storage[0], 0x93);
    assert_eq!(&input_storage[17..], &[0x93; 2]);

    let borrowed_in_place: &mut [u8; 16] = (&mut input_storage[1..17]).try_into().unwrap();
    cipher.encrypt_block_in_place(borrowed_in_place);
    assert_eq!(&input_storage[1..17], &expected);
    assert_eq!(input_storage[0], 0x93);
    assert_eq!(&input_storage[17..], &[0x93; 2]);
}

#[test]
fn secret_owners_have_drop_wiping_and_no_original_key_storage() {
    fn requires_wiping<T: ZeroizeOnDrop>() {}
    requires_wiping::<Aes128>();
    requires_wiping::<BatchScratch>();
    assert!(core::mem::needs_drop::<Aes128>());
    assert!(core::mem::needs_drop::<BatchScratch>());
    assert_eq!(core::mem::size_of::<Aes128>(), 88 * 4);
    assert_eq!(core::mem::size_of::<BatchScratch>(), 2 * 16);
}
