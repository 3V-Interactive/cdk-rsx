use cdk_rsx_crypto_hash::blake3::{
    Hasher,
    hazmat::{HasherExt, left_subtree_len},
};

#[test]
fn reset_after_subtree_restores_the_original_mode_and_offset() {
    let input = [42; 4096];
    for mut hasher in [
        Hasher::new(),
        Hasher::new_keyed(&[7; 32]),
        Hasher::new_derive_key("cdk-rsx BLAKE3 reset test"),
    ] {
        let expected = hasher.clone().update(&input).finalize();
        hasher.set_input_offset(1024).update(b"abc");
        let _ = hasher.finalize_non_root();
        hasher.reset();
        assert_eq!(hasher.count(), 0);
        assert_eq!(hasher.update(&input).finalize(), expected);
    }
}

#[test]
fn largest_subtrees_split_without_overflow() {
    assert_eq!(left_subtree_len(1 << 63), 1 << 62);
    for len in [(1 << 63) + 1, u64::MAX - 1, u64::MAX] {
        assert_eq!(left_subtree_len(len), 1 << 63);
    }
}
