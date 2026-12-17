#[kani::proof]
#[kani::unwind(4)]
fn negative_public_miss_never_decodes(){
    let (dirty, reads) = guard_miss(255, keep_dirty);
    kani::cover!(dirty && reads==1,"real miss decode precedes false no-decode claim");
    assert!(reads==0,"NEGATIVE_CONTROL_STORE_DIRTY_MISS_DECODE");
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_natural_write_drop_discards_dirty_edit(){
    let (dirty, reads) = guard_miss(255, keep_dirty);
    kani::cover!(dirty && reads==1,"real dirty edited snapshot precedes false discard claim");
    assert!(!dirty,"NEGATIVE_CONTROL_STORE_DIRTY_DROP_DISCARD");
}
