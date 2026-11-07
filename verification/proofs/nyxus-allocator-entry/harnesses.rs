#[kani::proof] #[kani::unwind(20)]
fn zero_size_valid_alignments() {
    let power: u8 = kani::any();
    let next_power: u8 = kani::any();
    zero_layouts(power, next_power);
    kani::cover!(power % 64 == 0, "one-byte alignment zero-size entry");
    kani::cover!(power % 64 == 63, "maximum valid alignment zero-size entry");
    kani::cover!(power % 64 == 0 && next_power % 64 == 63, "grow to maximum alignment then shrink to alignment one");
    kani::cover!(power % 64 == 63 && next_power % 64 == 0, "grow to alignment one then shrink to maximum alignment");
}
#[kani::proof] #[kani::unwind(80)]
fn owning_direct_same_run() {
    let old: u8 = kani::any();
    let next: u8 = kani::any();
    direct_same_run(old, next, kani::any(), kani::any());
    kani::cover!(old % 8 < next % 16, "same-run zeroed growth");
    kani::cover!(old % 8 > next % 16, "same-run shrinking");
    kani::cover!(old % 8 == next % 16, "same-run size with changed alignment");
}
