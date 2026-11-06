mod spec { include!("slab_word_support.rs"); }
use spec::*;
#[kani::proof] #[kani::unwind(10)]
fn link_word_read_bytes() {
    let bytes: [u8; 8] = kani::any();
    let value = read_cell(bytes);
    kani::cover!(value == 0, "free-link read reaches zero successor");
    kani::cover!(value == u16::MAX, "free-link read reaches end sentinel");
    kani::cover!(value == 0x1234, "free-link read distinguishes byte order");
}

#[kani::proof] #[kani::unwind(10)]
fn link_word_write_uninitialized_bytes() {
    let value: u16 = kani::any();
    let tail: [u8; 6] = kani::any();
    let _ = write_cell(value, tail);
    kani::cover!(value == 0, "free-link write initializes zero successor");
    kani::cover!(value == u16::MAX, "free-link write initializes end sentinel");
    kani::cover!(value == 0x1234, "free-link write initializes distinct low and high bytes");
}

