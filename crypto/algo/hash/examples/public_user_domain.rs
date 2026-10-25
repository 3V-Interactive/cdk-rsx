fn main() {
    let key = cdk_rsx_crypto_hash::blake3::hazmat::hash_derive_key_context("rsx.user-key.v1");
    println!("{:02x?}", key);
}
