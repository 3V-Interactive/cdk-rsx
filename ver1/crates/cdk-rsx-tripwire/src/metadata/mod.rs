//! Native-only const metadata composition. Never transmitted or read by Wasm.

#[derive(Clone, Copy)]
pub enum Part {
    Text(&'static str),
    Number(usize),
    Schema([u8; 16]),
}

const fn digits(mut value: usize) -> usize {
    let mut length = 1;
    while value >= 10 {
        value /= 10;
        length += 1;
    }
    length
}

pub const fn len(parts: &[Part]) -> usize {
    let mut length = 0usize;
    let mut index = 0;
    while index < parts.len() {
        let count = match parts[index] {
            Part::Text(text) => text.len(),
            Part::Number(value) => digits(value),
            Part::Schema(_) => 32,
        };
        length = match length.checked_add(count) {
            Some(value) => value,
            None => panic!("Tripwire descriptor overflow"),
        };
        index += 1;
    }
    length
}

pub const fn build<const N: usize>(parts: &[Part]) -> [u8; N] {
    assert!(N == len(parts), "Tripwire descriptor length mismatch");
    let mut output = [0; N];
    let mut at = 0;
    let mut index = 0;
    while index < parts.len() {
        match parts[index] {
            Part::Text(text) => {
                let bytes = text.as_bytes();
                let mut offset = 0;
                while offset < bytes.len() {
                    output[at] = bytes[offset];
                    at += 1;
                    offset += 1;
                }
            }
            Part::Number(mut value) => {
                let count = digits(value);
                let mut offset = count;
                while offset != 0 {
                    offset -= 1;
                    output[at + offset] = b'0' + (value % 10) as u8;
                    value /= 10;
                }
                at += count;
            }
            Part::Schema(schema) => {
                let hex = b"0123456789abcdef";
                let mut offset = 0;
                while offset < schema.len() {
                    output[at] = hex[(schema[offset] >> 4) as usize];
                    output[at + 1] = hex[(schema[offset] & 15) as usize];
                    at += 2;
                    offset += 1;
                }
            }
        }
        index += 1;
    }
    output
}

pub const fn schema(bytes: &[u8]) -> [u8; 16] {
    let digest = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-tripwire-compact-message-v1\0")
        .update(bytes)
        .finalize();
    let mut output = [0; 16];
    let mut index = 0;
    while index < 16 {
        output[index] = digest[index];
        index += 1;
    }
    output
}
