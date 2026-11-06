mod spec { include!("slab_word_support.rs"); }
use spec::*;
#[kani::proof] #[kani::unwind(10)]
fn negative_word_write_changes_tail() {
    let cell = write_cell(0xffff, [0xa5; 6]);
    kani::cover!(unsafe { cell.bytes[2].assume_init() } == 0xa5, "negative free-link write keeps adjacent byte");
    assert!(unsafe { cell.bytes[2].assume_init() } == 0, "NEGATIVE_CONTROL_SLAB_WORD_WRITE_TAIL");
}
