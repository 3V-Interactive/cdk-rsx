//! Expected digests were generated independently with Python hashlib.sha256.
//! Twenty-four const-evaluated cases cover padding/block edges and split updates.
use cdk_rsx_const_sha256::Sha256;

const fn pattern<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let mut i = 0;
    while i < N {
        bytes[i] = ((i * 13 + 17) % 251) as u8;
        i += 1;
    }
    bytes
}
const fn split_boundary() -> [u8; 32] {
    let bytes = pattern::<129>();
    let (first, rest) = bytes.split_at(63);
    let (second, last) = rest.split_at(1);
    Sha256::new()
        .update(b"")
        .update(first)
        .update(second)
        .update(last)
        .update(b"")
        .finalize()
}
const ACTUAL: [[u8; 32]; 24] = [
    Sha256::new().update(&pattern::<0>()).finalize(),
    Sha256::new().update(&pattern::<1>()).finalize(),
    Sha256::new().update(&pattern::<3>()).finalize(),
    Sha256::new().update(&pattern::<7>()).finalize(),
    Sha256::new().update(&pattern::<31>()).finalize(),
    Sha256::new().update(&pattern::<55>()).finalize(),
    Sha256::new().update(&pattern::<56>()).finalize(),
    Sha256::new().update(&pattern::<57>()).finalize(),
    Sha256::new().update(&pattern::<63>()).finalize(),
    Sha256::new().update(&pattern::<64>()).finalize(),
    Sha256::new().update(&pattern::<65>()).finalize(),
    Sha256::new().update(&pattern::<111>()).finalize(),
    Sha256::new().update(&pattern::<112>()).finalize(),
    Sha256::new().update(&pattern::<113>()).finalize(),
    Sha256::new().update(&pattern::<127>()).finalize(),
    Sha256::new().update(&pattern::<128>()).finalize(),
    Sha256::new().update(&pattern::<129>()).finalize(),
    Sha256::new().update(&pattern::<255>()).finalize(),
    Sha256::new().update(&pattern::<256>()).finalize(),
    Sha256::new().update(&pattern::<511>()).finalize(),
    Sha256::new().update(&pattern::<512>()).finalize(),
    Sha256::new().update(&pattern::<1000>()).finalize(),
    Sha256::new()
        .update(b"The quick brown fox ")
        .update(b"jumps over ")
        .update(b"the lazy dog")
        .finalize(),
    split_boundary(),
];
const EXPECTED: [&str; 24] = [
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "4a64a107f0cb32536e5bce6c98c393db21cca7f4ea187ba8c4dca8b51d4ea80a",
    "aad44fdcece12016bd5d02bd1cf161979db0c198ba63d27887ccea3ed5d5352f",
    "5ff4819e9c719715d03fbe0be74184ebe2e07f1fc94dab6c46826250f31855ac",
    "63dd4e5f05f8dd3c9ffecdf05ac33fb7d7e7bb7a581da2945d0099f8b7b3c41f",
    "54c98dcf19d997934dfcbb2dbdb18a2bf3fb2427117f34ea06866ed11cd40c0e",
    "b0db8cf24b12d881e9d4071260cf147644583ed691d32e43258fdff2584ade7e",
    "4bb7da0a19b2e282042b7effd994c0039d0505ce0b45e127a9649b40b868560a",
    "11b54c9bf5eda6955c7205d075f3f414c2e2eae2e39d370359b502f8d17f65aa",
    "2cda2e099a77425439e3f45a864cd74ab17a641ccc04d0f1cb057e6c7e8d01cb",
    "3e19a6f7d05d66778a873dec2e628e697bea6bba597463fcec1cca32269d730e",
    "a105104971d8cfe907a3c77188b3c3b3f49362ac26dae480fc003b8f1661d9d6",
    "d9e6282b40c36520365683c5fa5b8690c73a66cbc2de89f6d620d9d09e480dc5",
    "3baa3c4203c1259e2d4080792aab95e0262a0198d590d85c0e8e08afc6c526cd",
    "250f22fb11496f863b2c345101270fa5ee6d9662aff3a1fa24bc7a9e0a157c72",
    "f28015f790249e80fb25737620487972bdd1a79a3e13defcf81f1c26725c0db7",
    "77e84ae1944d188f5c6bdc3b944ade19b7d15a051b1037f42ea86e81f6d8dd5f",
    "ec2592ee3cb0344a332f31c751ff29512d719b67d4b3fac19d75ec11d70982e9",
    "b07056e32a77955bae34bb8080f6f90798bcc8dc28fc9d5560045eda1db9a422",
    "32096dcdcbbfd50952f33da808016243e6b1df58d10f23573d98b04bfe159cb2",
    "6131fa25517a7fc4204e176ef4e601339c04d130d1ab7951070a43a7eac94f2f",
    "bd5ba058113ff9c6b5f66d7703f7fb05e6ddee03d3c9ccf8fdb8e8ca8499798f",
    "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592",
    "77e84ae1944d188f5c6bdc3b944ade19b7d15a051b1037f42ea86e81f6d8dd5f",
];
fn decode(hex: &str) -> [u8; 32] {
    core::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
}
#[test]
fn const_vectors_match_independent_sha256() {
    for (index, (actual, expected)) in ACTUAL.iter().zip(EXPECTED).enumerate() {
        assert_eq!(*actual, decode(expected), "const vector {index}");
    }
}
#[test]
fn length_prefix_uses_eight_little_endian_bytes() {
    const DIGEST: [u8; 32] = Sha256::new()
        .update(b"package-policy\0")
        .update_length_prefixed(b"")
        .update_length_prefixed(&pattern::<257>())
        .finalize();
    assert_eq!(
        DIGEST,
        decode("086df5b363561e0442e34a96cb14f4cce4c3b86c5a3c1b617d7c5f4f78c5f1bc")
    );
}
#[test]
fn cloned_streams_have_independent_suffixes() {
    let prefix = Sha256::new().update(b"prefix");
    assert_eq!(
        prefix.clone().update(b"a").finalize(),
        decode("c4ff35e3e19403bf308d0fc258f04eb58c06f1f1b0fe545ae05e6529b5eb658d")
    );
    assert_eq!(
        prefix.update(b"b").finalize(),
        decode("9e5ff7c7cc8705f77e34f8d54abd19761af300d3af37a31d0a6b044daa73dbbc")
    );
}
