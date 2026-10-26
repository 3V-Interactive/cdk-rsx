//! Independent Python hashlib SHA-256 vectors for the unchanged IC contract.
use super::*;

#[test]
fn ic_hash_tree_backend_preserves_protocol_bytes() {
    assert_eq!(
        hex::encode(empty::<Vec<u8>>().digest()),
        "4e3ed35c4e2d1ee89996483fb6260a64cffb6c47dbab216e7930e82f8190d120"
    );
    let left = std::array::from_fn(|i| i as u8);
    let right = std::array::from_fn(|i| 255 - i as u8);
    let expected = "60d7d1fa8edc029aa8a8e55a2ba838ce88c91e689b069ce94e099a2dab8a9089";
    assert_eq!(hex::encode(fork_hash(&left, &right)), expected);
    assert_eq!(
        hex::encode(fork::<Vec<u8>>(pruned(left), pruned(right)).digest()),
        expected
    );
    assert_eq!(pruned::<Vec<u8>, _>(left).digest(), left);
}

#[test]
fn leaf_hashes_cross_sha256_padding_and_block_boundaries() {
    for (len, expected) in [
        (
            0,
            "d001f3e7b82166c6d343a1efe776e96ac02a23a51e0898bc2c4e323fce0e622c",
        ),
        (
            1,
            "11da38ec7ff5f437609f2096d39a9a557cfe6c411f121fd5cb42296a44a33d83",
        ),
        (
            38,
            "0063e21d9e55b8774dee61064a4ce0f666e10eeb9fc683381a2a862c321eca33",
        ),
        (
            39,
            "08bcdf51192d0cee81e5d9cf1b4db86b76f6352b70ac9339cd44e7a5ef5a4c01",
        ),
        (
            46,
            "1155863645644bf7878c16698871a47e363ab4780701e4cf681e8803749d817b",
        ),
        (
            47,
            "3de2723963e6dd35dd4b942c3c6e131f89a8a6a8713ff86e0600b0b7e4be6725",
        ),
        (
            48,
            "d4dec7e77551bb0b627744118faadffd5fa4aaff08888c353d024fb3040d40bc",
        ),
        (
            63,
            "bd804b6f72a0f9f91b5d0ec3094d0946cce800443e2b6dbc87dc3fb292947374",
        ),
        (
            64,
            "5a5b31e274ba4afb5d2baa13d96a957785a443a70cbe208c7abb0977de56c380",
        ),
        (
            65,
            "e79351de483eeea77e115305d6d7a61477125251923bbd1eceab3f715892a3bd",
        ),
        (
            1024,
            "3fd655ee56aa11449a25435d092790819331d95fd582831a1b051d086793f5c4",
        ),
        (
            4097,
            "399ab7c8e748f76d95c40a2e8d2ba983c1fe608373074280134de7133c257825",
        ),
    ] {
        let data: Vec<_> = (0..len).map(|i| (i % 251) as u8).collect();
        assert_eq!(hex::encode(leaf_hash(&data)), expected, "bytes={len}");
        assert_eq!(
            hex::encode(leaf::<Vec<u8>, _>(data).digest()),
            expected,
            "bytes={len}"
        );
    }
}

#[test]
fn labeled_hashes_cross_sha256_padding_and_block_boundaries() {
    let content = std::array::from_fn(|i| i as u8);
    for (len, expected) in [
        (
            0,
            "01b6b8a2f7f177cc1dc36d31201691e529fc91904fbda360055f6d6e602ef98b",
        ),
        (
            1,
            "05a565996dae6fe4497114102644b56291864d18a087a5e7137e187fd2f7d460",
        ),
        (
            3,
            "759683b9420604099ec0e6ceed5ff933416b037714ce7bb606859f04663befd3",
        ),
        (
            4,
            "728bc72c198dce3895b7b246fdd67e939ec9a76ca4cdd2348118baf93c844c19",
        ),
        (
            5,
            "50df0bf2529fdce4b20ab3eff844db2263404c216c5942bddbb36c07a7258087",
        ),
        (
            6,
            "d1105e97f5e4f17a896ea5fd204f8cde85d0932a31889e3bd64e47c4644b09a0",
        ),
        (
            7,
            "c82fe8170e78abbc23cc0cf6b19fe1f3fe8fe4c54ff0a01169b070e645f964f9",
        ),
        (
            11,
            "249cabd6f03d813d774fc8cb65340e1f2acd57a8492fd14abe572e7b09652bd1",
        ),
        (
            12,
            "14bc054754c5cb2106b034dbf3e0c246ce9fbebcdda4301a7d14f3f4f892f5ef",
        ),
        (
            13,
            "cddf9c4b06b049f47301c90e3b51232aa57248e7d3b03725c4355444cac982d5",
        ),
        (
            15,
            "96a5fb20bbf9f1bafa87f62e3cb551d3c253cd656014e7ee91e7291c5db20c2d",
        ),
        (
            16,
            "29246ec90a1297b7b7a6e07f5fd45d05c1a42471c912a7936b471b0dc66c6c11",
        ),
        (
            17,
            "81dba73709265141cb3c891ed66ce84b2e58ae1c39564620e8bd4acf2d2372e5",
        ),
    ] {
        let name: Vec<_> = (0..len).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            hex::encode(labeled_hash(&name, &content)),
            expected,
            "label bytes={len}"
        );
        let tree: HashTree<Vec<u8>> = label(name, pruned(content));
        assert_eq!(hex::encode(tree.digest()), expected, "label bytes={len}");
    }
}
