//! Import-free Wasm test fixture. The host supplies disjoint initialized
//! arrays above the heap base and checks stack and workspace canaries.
use cdk_rsx_crypto_lean_sphincs::{
    MESSAGE_SIZE, PUBLIC_KEY_SIZE, SIGNATURE_SIZE, WORKSPACE_BYTES, verify_bytes_paired,
    with_workspace,
};
type Record = [u8; PUBLIC_KEY_SIZE + MESSAGE_SIZE + SIGNATURE_SIZE];

fn decode(record: &Record) -> (&[u8], &[u8], &[u8]) {
    let (pk, tail) = record.split_at(PUBLIC_KEY_SIZE);
    let (message, signature) = tail.split_at(MESSAGE_SIZE);
    (pk, message, signature)
}

#[unsafe(no_mangle)]
pub extern "C" fn control(record: &Record) -> bool {
    let (pk, message, signature) = decode(record);
    verify_bytes_paired(pk, message, signature)
}

#[unsafe(no_mangle)]
pub extern "C" fn scoped(record: &Record, bytes: &mut [u8; WORKSPACE_BYTES]) -> bool {
    let (pk, message, signature) = decode(record);
    with_workspace(bytes, |w| w.verify_bytes_paired(pk, message, signature)).unwrap_or(false)
}
