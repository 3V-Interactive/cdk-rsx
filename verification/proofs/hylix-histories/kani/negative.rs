#[kani::proof]
#[kani::unwind(66)]
fn negative_actual_relink_preserves_old_neighbor_key() {
    let (mut arena,_,old,right)=fixture(4608,kani::any());
    arena.slab(LEFT).unwrap();arena.slab(OLD).unwrap();arena.slab(RIGHT).unwrap();
    let (at,fresh)=arena.take_descriptor();
    arena.link_extent(at,Slab {counter:fresh.counter,..old});
    assert_eq!(right.before,OLD,"negative starts with a real old predecessor");
    assert_eq!(arena.slab(RIGHT).unwrap().before,OLD,"NEGATIVE_CONTROL_HYLIX_HISTORY_OLD_NEIGHBOR");
}
