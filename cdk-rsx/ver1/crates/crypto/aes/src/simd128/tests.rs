use super::{Aes128, ZeroKeyAes128, State, orthogonalize, vector::V};
use aes::cipher::{BlockEncrypt, KeyInit};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

fn hex16(hex: &str) -> [u8; 16] {
    assert_eq!(hex.len(), 32);
    core::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
}

fn reference(key: &[u8; 16], input: &[[u8; 16]; 8]) -> [[u8; 16]; 8] {
    let cipher = aes::Aes128Enc::new(key.into());
    let mut blocks = input.map(aes::Block::from);
    cipher.encrypt_blocks(&mut blocks);
    core::array::from_fn(|i| blocks[i].into())
}

trait Encrypt {
    fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]);
    fn encrypt_two(&self, input: &[[u8; 16]; 2], output: &mut [[u8; 16]; 2]);
    fn encrypt_four(&self, input: &[[u8; 16]; 4], output: &mut [[u8; 16]; 4]);
    fn encrypt_eight(&self, input: &[[u8; 16]; 8], output: &mut [[u8; 16]; 8]);
    fn encrypt_block_in_place(&self, block: &mut [u8; 16]);
    fn encrypt_two_in_place(&self, blocks: &mut [[u8; 16]; 2]);
    fn encrypt_four_in_place(&self, blocks: &mut [[u8; 16]; 4]);
    fn encrypt_eight_in_place(&self, blocks: &mut [[u8; 16]; 8]);
}
macro_rules! test_owner {
    ($owner:ty) => {
        impl Encrypt for $owner {
            fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]) { <$owner>::encrypt_block(self, input, output); }
            fn encrypt_block_in_place(&self, blocks: &mut [u8; 16]) { <$owner>::encrypt_block_in_place(self, blocks); }
            fn encrypt_two(&self, input: &[[u8; 16]; 2], output: &mut [[u8; 16]; 2]) { <$owner>::encrypt_two(self, input, output); }
            fn encrypt_two_in_place(&self, blocks: &mut [[u8; 16]; 2]) { <$owner>::encrypt_two_in_place(self, blocks); }
            fn encrypt_four(&self, input: &[[u8; 16]; 4], output: &mut [[u8; 16]; 4]) { <$owner>::encrypt_four(self, input, output); }
            fn encrypt_four_in_place(&self, blocks: &mut [[u8; 16]; 4]) { <$owner>::encrypt_four_in_place(self, blocks); }
            fn encrypt_eight(&self, input: &[[u8; 16]; 8], output: &mut [[u8; 16]; 8]) { <$owner>::encrypt_eight(self, input, output); }
            fn encrypt_eight_in_place(&self, blocks: &mut [[u8; 16]; 8]) { <$owner>::encrypt_eight_in_place(self, blocks); }
        }
    };
}
test_owner!(Aes128);
test_owner!(ZeroKeyAes128);

fn check_all_apis(cipher: &impl Encrypt, input: &[[u8; 16]; 8], expected: &[[u8; 16]; 8]) {
    let mut eight = [[0xa5; 16]; 8];
    cipher.encrypt_eight(input, &mut eight);
    assert_eq!(&eight, expected);
    eight = *input;
    cipher.encrypt_eight_in_place(&mut eight);
    assert_eq!(&eight, expected);

    for offset in [0, 4] {
        let input = core::array::from_fn(|i| input[offset + i]);
        let expected = core::array::from_fn(|i| expected[offset + i]);
        let mut four = [[0xa5; 16]; 4];
        cipher.encrypt_four(&input, &mut four);
        assert_eq!(four, expected);
        four = input;
        cipher.encrypt_four_in_place(&mut four);
        assert_eq!(four, expected);
    }

    for offset in [0, 2, 4, 6] {
        let pair = [input[offset], input[offset + 1]];
        let mut two = [[0xa5; 16]; 2];
        cipher.encrypt_two(&pair, &mut two);
        assert_eq!(two, [expected[offset], expected[offset + 1]]);
        two = pair;
        cipher.encrypt_two_in_place(&mut two);
        assert_eq!(two, [expected[offset], expected[offset + 1]]);
    }

    for i in 0..8 {
        let mut block = [0xa5; 16];
        cipher.encrypt_block(&input[i], &mut block);
        assert_eq!(block, expected[i]);
        block = input[i];
        cipher.encrypt_block_in_place(&mut block);
        assert_eq!(block, expected[i]);
    }
}

fn check(key: &[u8; 16], input: &[[u8; 16]; 8], expected: &[[u8; 16]; 8]) {
    check_all_apis(&Aes128::new(key), input, expected);
    if key == &[0; 16] { check_all_apis(&ZeroKeyAes128::new(), input, expected); }
}

#[test]
fn fips_197_aes128_example() {
    let key = hex16("000102030405060708090a0b0c0d0e0f");
    let input = hex16("00112233445566778899aabbccddeeff");
    let expected = hex16("69c4e0d86a7b0430d8cdb78070b4c55a");
    check(&key, &[input; 8], &[expected; 8]);
}

#[test]
fn sp800_38a_f1_1_four_independent_blocks_and_reverse() {
    let key = hex16("2b7e151628aed2a6abf7158809cf4f3c");
    let a = [
        hex16("6bc1bee22e409f96e93d7e117393172a"),
        hex16("ae2d8a571e03ac9c9eb76fac45af8e51"),
        hex16("30c81c46a35ce411e5fbc1191a0a52ef"),
        hex16("f69f2445df4f9b17ad2b417be66c3710"),
    ];
    let b = [
        hex16("3ad77bb40d7a3660a89ecaf32466ef97"),
        hex16("f5d3d58503b9699de785895a96fdbaaf"),
        hex16("43b1cd7f598ece23881b00e3ed030688"),
        hex16("7b0c785e27e8ad3f8223207104725dd4"),
    ];
    let input = [a[0], a[1], a[2], a[3], a[3], a[2], a[1], a[0]];
    let expected = [b[0], b[1], b[2], b[3], b[3], b[2], b[1], b[0]];
    check(&key, &input, &expected);
}

#[test]
fn zero_key_zero_block_known_answer() {
    check(&[0; 16], &[[0; 16]; 8], &[hex16("66e94bd4ef8a2c3b884cfa59ca342b2e"); 8]);
}

#[test]
fn every_key_and_block_bit_position_matches_registry_aes() {
    for bit in 0..128 {
        let mut key = [0; 16];
        key[bit / 8] = 1 << (bit % 8);
        let mut input = [[0; 16]; 8];
        for lane in 0..8 { input[lane][(bit / 8 + lane) % 16] = 1 << ((bit + lane) % 8); }
        check(&key, &input, &reference(&key, &input));
    }
}

#[test]
fn deterministic_full_byte_corpus_matches_registry_aes() {
    // Public deterministic test input only; this is not a randomness API.
    let mut state = 0xd7c3_286a_97bd_41e5u64;
    for case in 0..256 {
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        };
        let key = if case % 16 == 0 { [0; 16] } else { core::array::from_fn(|_| next()) };
        let input = core::array::from_fn(|_| core::array::from_fn(|_| next()));
        check(&key, &input, &reference(&key, &input));
    }
}

#[test]
fn every_bit_of_orthogonalization_maps_to_the_exact_lane() {
    for lane in 0..8 {
        for byte in 0..16 {
            for bit in 0..8 {
                let mut blocks = [[0u8; 16]; 8];
                blocks[lane][byte] = 1 << bit;
                let mut state = Zeroizing::new(blocks.map(|block| V::load(&block)));
                orthogonalize(&mut state);
                for plane in 0..8 {
                    let mut actual = [0u8; 16];
                    state[plane].store(&mut actual);
                    let mut expected = [0u8; 16];
                    if plane == bit { expected[byte] = 1 << lane; }
                    assert_eq!(actual, expected);
                }
                orthogonalize(&mut state);
                for i in 0..8 {
                    let mut actual = [0u8; 16];
                    state[i].store(&mut actual);
                    assert_eq!(actual, blocks[i]);
                }
            }
        }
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
    let borrowed: &mut [u8; 16] = (&mut input_storage[1..17]).try_into().unwrap();
    cipher.encrypt_block_in_place(borrowed);
    assert_eq!(&input_storage[1..17], &expected);
    assert_eq!(input_storage[0], 0x93);
    assert_eq!(&input_storage[17..], &[0x93; 2]);
}

#[test]
fn secret_owners_have_drop_wiping_and_zero_vector_default() {
    fn requires_wiping<T: ZeroizeOnDrop>() {}
    requires_wiping::<Aes128>();
    assert!(core::mem::needs_drop::<Aes128>());
    assert_eq!(core::mem::size_of::<Aes128>(), 11 * 8 * 16);
    assert_eq!(core::mem::size_of::<State>(), 8 * 16);
    assert_eq!(core::mem::size_of::<ZeroKeyAes128>(), 0);
    assert!(!core::mem::needs_drop::<ZeroKeyAes128>());
    let mut vector = V::splat(0xa5);
    vector.zeroize();
    let mut output = [0xa5u8; 16];
    vector.store(&mut output);
    assert_eq!(output, [0; 16]);
}
