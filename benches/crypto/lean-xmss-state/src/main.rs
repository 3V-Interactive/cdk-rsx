//! Private experiment. Only deterministic, public test keys and fixed workloads.
mod bench;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod native;
mod protocol;
#[cfg(test)]
mod tests;

use cdk_rsx_crypto_lean_xmss as sdk;
use lean_xmss::{LeanXmssExpandedSecretKey as Key, LeanXmssPublicKey, LeanXmssSignature, Message};
use zeroize::Zeroizing;

type Signature = [u8; sdk::SIGNATURE_BYTES];
type Public = [u8; sdk::PUBLIC_KEY_BYTES];

// The caller supplies generation entropy. Upstream signing itself is deterministic.
// Its copies of the seed, PRF and WOTS secrets have no zeroization guarantee.
fn generate(seed: Zeroizing<[u8; 32]>, first: u32, last: u32) -> Key {
    Key::pruned(&seed, first..=last).unwrap()
}

fn restore(seed: Zeroizing<[u8; 32]>, trusted: &Public, cache: &[u8]) -> Option<Key> {
    Key::from_cache_bytes(&seed, &LeanXmssPublicKey::from_bytes(trusted), cache)
}

fn valid(pk: &Public, message: &Message, bytes: &Signature) -> bool {
    let mut bad = *bytes;
    bad[sdk::SIGNATURE_BYTES - 1] ^= 1;
    lean_xmss::verify(
        &LeanXmssPublicKey::from_bytes(pk),
        message,
        &LeanXmssSignature::from_bytes(bytes),
    ) && sdk::verify_bytes(pk, message, bytes)
        && sdk::verify_bytes_paired(pk, message, bytes)
        && sdk::verify_bytes_x2([pk; 2], [message; 2], [bytes, &bad]) == [true, false]
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    native::run();
}
