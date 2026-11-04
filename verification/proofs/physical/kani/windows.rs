// A valid exclusive initialized 24-byte object; never a fictitious page provider.
use super::Window;
mod value { include!("../shared/byte_word.rs"); }
fn offset() -> usize {
    let offset: u8 = kani::any();
    kani::assume(offset <= 16);
    offset as usize
}

#[kani::proof]
#[kani::unwind(26)]
fn window_read_is_exact_and_preserves_bytes() {
    let mut bytes: [u8; 24] = kani::any();
    let before = bytes;
    let start = offset();
    let selected = [bytes[start], bytes[start + 1], bytes[start + 2], bytes[start + 3],
                    bytes[start + 4], bytes[start + 5], bytes[start + 6], bytes[start + 7]];
    let actual = Window::new(&mut bytes).read(start);
    assert!(actual == value::decode_le(selected));
    for n in 0..24 { assert!(bytes[n] == before[n]); }
    kani::cover!(start == 0, "read first complete window");
    kani::cover!(start == 7, "read offset residue seven");
    kani::cover!(start == 16, "read last complete window");
}

#[kani::proof]
#[kani::unwind(26)]
fn window_write_has_exact_value_and_frame() {
    let mut bytes: [u8; 24] = kani::any();
    let before = bytes;
    let start = offset();
    let word: u64 = kani::any();
    Window::new(&mut bytes).write(start, word);
    let encoded = value::encode_le(word);
    for n in 0..24 {
        if start <= n && n < start + 8 { assert!(bytes[n] == encoded[n - start]); }
        else { assert!(bytes[n] == before[n]); }
    }
    let readback = Window::new(&mut bytes).read(start);
    assert!(readback == word);
    kani::cover!(start == 0 && word == u64::MAX, "write first window with all bits set");
    kani::cover!(start == 7 && word == 0, "write residue seven with all bits clear");
    kani::cover!(start == 16, "write last complete window");
}

#[kani::proof]
#[kani::unwind(10)]
fn aligned_write_refines_three_word_image() {
    let mut bytes: [u8; 24] = kani::any();
    let before = bytes;
    let selected: u8 = kani::any();
    kani::assume(selected < 3);
    let selected = selected as usize;
    let word: u64 = kani::any();
    Window::new(&mut bytes).write(selected * 8, word);
    for index in 0..3 {
        let offset = index * 8;
        let actual = value::decode_le([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3],
            bytes[offset + 4], bytes[offset + 5], bytes[offset + 6], bytes[offset + 7]]);
        let old = value::decode_le([before[offset], before[offset + 1], before[offset + 2], before[offset + 3],
            before[offset + 4], before[offset + 5], before[offset + 6], before[offset + 7]]);
        assert!(actual == if index == selected { word } else { old });
    }
    kani::cover!(selected == 0, "first word image component");
    kani::cover!(selected == 1, "middle word image component");
    kani::cover!(selected == 2, "last word image component");
}

#[kani::proof]
#[kani::unwind(10)]
fn oracle_byte_word_bijection() {
    let bytes: [u8; 8] = kani::any();
    let word: u64 = kani::any();
    let decoded = value::decode_le(bytes);
    let encoded = value::encode_le(word);
    // Rust's independent standard conversion is checked too; it is not stubbed.
    assert!(decoded == u64::from_le_bytes(bytes));
    assert!(encoded == word.to_le_bytes());
    assert!(value::decode_le(encoded) == word);
    let roundtrip = value::encode_le(decoded);
    for n in 0..8 { assert!(roundtrip[n] == bytes[n]); }
    kani::cover!(word == 0 && bytes[0] == 0xff, "distinct word and byte choices remain reachable");
    kani::cover!(word == u64::MAX, "largest mathematical word");
}
