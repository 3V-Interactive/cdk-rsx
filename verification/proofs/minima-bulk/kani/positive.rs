#[kani::proof]
#[kani::unwind(40)]
fn actual_bulk_linear_reuse_growth_keeps_physical_partition() {
    mixed(RetainedVec::<Page>::with_capacity_in(3, Nyxus), kani::any(), kani::any());
}
#[kani::proof]
#[kani::unwind(40)]
fn actual_bulk_directory_reuse_growth_keeps_physical_partition() {
    mixed(PageDirectory::new(), kani::any(), kani::any());
}
#[kani::proof]
#[kani::unwind(40)]
fn actual_bulk_capacity_refusal_keeps_resources() { preflight(kani::any()); }
