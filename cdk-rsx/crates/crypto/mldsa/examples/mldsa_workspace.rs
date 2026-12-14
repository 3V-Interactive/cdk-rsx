//! Import-free Wasm test fixture. The host supplies disjoint initialized
//! arrays above the heap base and checks stack and workspace canaries.
use cdk_rsx_crypto_mldsa::{
    PUBLIC_KEY_BYTES, PublicKey, SIGNATURE_BYTES, WORKSPACE_BYTES, with_workspace,
};
type Record = [u8; PUBLIC_KEY_BYTES + 36 + SIGNATURE_BYTES];

fn decode(record: &Record) -> (PublicKey, &[u8], &[u8]) {
    let (pk, tail) = record.split_at(PUBLIC_KEY_BYTES);
    let (message, signature) = tail.split_at(36);
    (PublicKey::from_bytes(pk).unwrap(), message, signature)
}

#[unsafe(no_mangle)]
pub extern "C" fn control(record: &Record) -> bool {
    let (pk, message, signature) = decode(record);
    pk.prepare_paired().verify(message, b"", signature)
}

#[unsafe(no_mangle)]
pub extern "C" fn scoped(record: &Record, bytes: &mut [u8; WORKSPACE_BYTES]) -> bool {
    let (pk, message, signature) = decode(record);
    with_workspace(bytes, |w| {
        w.prepare_paired(&pk);
        w.verify(message, b"", signature)
    })
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn borrowed(record: &Record, bytes: &mut [u8; WORKSPACE_BYTES]) -> bool {
    let (pk, tail) = record.split_first_chunk::<PUBLIC_KEY_BYTES>().unwrap();
    let (message, signature) = tail.split_at(36);
    with_workspace(bytes, |w| {
        w.prepare_paired_bytes(pk);
        w.verify(message, b"", signature)
    })
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn pair(a: &Record, b: &Record, bytes: &mut [u8; WORKSPACE_BYTES]) -> u32 {
    let keys = [a, b].map(|r| r.first_chunk::<PUBLIC_KEY_BYTES>().unwrap());
    let msgs = [a, b].map(|r| &r[PUBLIC_KEY_BYTES..PUBLIC_KEY_BYTES + 36]);
    let sigs = [a, b].map(|r| &r[PUBLIC_KEY_BYTES + 36..]);
    with_workspace(bytes, |w| {
        let [x, y] = w.verify_pair_bytes(keys, msgs, [b""; 2], sigs);
        u32::from(x) | (u32::from(y) << 1)
    })
    .unwrap_or(0)
}
