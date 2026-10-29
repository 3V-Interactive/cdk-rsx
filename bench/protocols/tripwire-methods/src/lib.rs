//! Compile one real API population: zero, one, ten, or one hundred endpoints.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

mod root;

pub const REQUEST_LIMIT: usize = 8192;
const INITIAL: u64 = 0xcbf2_9ce4_8422_2325;

fn mix(mut checksum: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        checksum = (checksum ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
    }
    checksum
}

fn bytes<const MAX: usize>(checksum: u64, field: cdk_rsx::tripwire::BytesView<'_, MAX>) -> u64 {
    if let Some(original) = field.as_slice() {
        return mix(checksum, original);
    }
    let mut scratch = [0; MAX];
    mix(
        checksum,
        field.read_into(&mut scratch).expect("bounded bytes"),
    )
}

fn text<const MAX: usize>(checksum: u64, field: cdk_rsx::tripwire::TextView<'_, MAX>) -> u64 {
    let mut scratch = [0; MAX];
    mix(
        checksum,
        field
            .read_into(&mut scratch)
            .expect("bounded UTF-8")
            .as_bytes(),
    )
}

fn hex(value: u64) -> [u8; 16] {
    let mut output = [0; 16];
    for (index, byte) in output.iter_mut().enumerate() {
        *byte = b"0123456789abcdef"[((value >> ((15 - index) * 4)) & 15) as usize];
    }
    output
}

include!(concat!(env!("OUT_DIR"), "/methods.rs"));

#[cfg(test)]
mod tests;
