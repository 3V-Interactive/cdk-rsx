#[kani::proof] #[kani::unwind(80)]
fn final_boundary_heap_class0() {
    let (p, n) = boundary::<2, 1, 0>();
    kani::cover!(p && n, "final multi-slot middle slab");
    kani::cover!(!p && n, "final multi-slot head slab");
    kani::cover!(p && !n, "final multi-slot tail slab");
    kani::cover!(!p && !n, "final multi-slot sole slab");
}
#[kani::proof] #[kani::unwind(80)]
fn final_boundary_hinted_class0() {
    let (p, n) = boundary::<3, 2, 0>();
    kani::cover!(p && n, "final multi-slot middle slab");
    kani::cover!(!p && n, "final multi-slot head slab");
    kani::cover!(p && !n, "final multi-slot tail slab");
    kani::cover!(!p && !n, "final multi-slot sole slab");
}
#[kani::proof] #[kani::unwind(80)]
fn final_boundary_heap_class76() {
    boundary::<2, 1, 76>();
    kani::cover!(true, "single-slot full slab dispatches from empty partial list");
}
#[kani::proof] #[kani::unwind(80)]
fn final_boundary_hinted_class76() {
    boundary::<3, 2, 76>();
    kani::cover!(true, "single-slot full slab dispatches from empty partial list");
}
