use super::Window;
mod value { include!("../shared/byte_word.rs"); }
#[kani::proof]
fn negative_big_endian_word() {
    let mut bytes: [u8; 24] = kani::any();
    let word = Window::new(&mut bytes).read(0);
    let big_endian = value::decode_le([bytes[7], bytes[6], bytes[5], bytes[4],
                                     bytes[3], bytes[2], bytes[1], bytes[0]]);
    kani::cover!(bytes[0] != bytes[7], "asymmetric input remains reachable");
    assert!(word == big_endian, "NEGATIVE_CONTROL_BIG_ENDIAN_MATCHES_NATIVE_LITTLE_ENDIAN");
}
