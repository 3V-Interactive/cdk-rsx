#[kani::proof] #[kani::unwind(40)]
fn heap_fresh_span_lifetime() {
    lifecycle::<2, 1>(kani::any(), kani::any(), kani::any(), kani::any());
    kani::cover!(true, "ordinary fresh typed header through consuming last release");
}
#[kani::proof] #[kani::unwind(40)]
fn hinted_fresh_span_lifetime() {
    let priority: u8 = kani::any();
    lifecycle::<3, 2>(priority, kani::any(), kani::any(), kani::any());
    kani::cover!(WritePriority(priority).band() == 0, "hinted domain zero lifecycle");
    kani::cover!(WritePriority(priority).band() == 1, "hinted domain one lifecycle");
    kani::cover!(WritePriority(priority).band() == 2, "hinted domain two lifecycle");
}
