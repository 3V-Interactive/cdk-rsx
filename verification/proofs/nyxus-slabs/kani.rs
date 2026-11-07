fn one_seed()->Fields {
    Fields {free:kani::any(),bump:kani::any(),live:kani::any(),
        reserved:[kani::any(),kani::any(),kani::any(),kani::any(),kani::any(),
            kani::any(),kani::any(),kani::any(),kani::any()]}
}
fn seed()->[Fields;4] {[one_seed(),one_seed(),one_seed(),one_seed()]}
fn query<const B:usize,const P:usize>()->Query {
    Query {band:kani::any::<u8>() as usize%B,class:kani::any::<u8>() as usize%CLASSES,
        page_band:kani::any::<u8>() as usize%P,order:kani::any::<u8>() as usize%ORDERS,
        reserved:kani::any::<u8>() as usize%SLAB_RESERVED}
}

#[kani::proof]
#[kani::unwind(4)]
fn heap_prepend_actual_populated_header() {
    let class=kani::any::<u8>() as usize%CLASSES;let populated:bool=kani::any();
    let retained=prepend::<2,1>(class,0,populated,seed(),query::<2,1>());
    assert!(retained,"ordinary source prepend retains old head");
    kani::cover!(class==76 && populated,"last class and populated ordinary head are reachable");
    kani::cover!(class==0 && !populated,"empty ordinary head is reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn hinted_prepend_actual_populated_header() {
    let class=kani::any::<u8>() as usize%CLASSES;let domain=kani::any::<u8>() as usize%3;let populated:bool=kani::any();
    let retained=prepend::<3,2>(class,domain,populated,seed(),query::<3,2>());
    assert!(retained,"hinted source prepend retains old head");
    kani::cover!(domain==2 && populated,"read-mostly populated head is reachable");
    kani::cover!(domain==1 && !populated,"mixed empty head is reachable");
    kani::cover!(domain==0 && class==76,"write-hot last class is reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn heap_unlink_actual_head_middle_tail() {
    let class=kani::any::<u8>() as usize%CLASSES;let kind=kani::any::<u8>()%4;
    let removed=unlink::<2,1>(class,0,kind,seed(),query::<2,1>());
    assert!(removed,"ordinary source unlink repairs both neighbors");
    kani::cover!(kind==0,"ordinary singleton removal is reachable");
    kani::cover!(kind==1,"ordinary head removal is reachable");
    kani::cover!(kind==2,"ordinary middle removal is reachable");
    kani::cover!(kind==3,"ordinary tail removal is reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn hinted_unlink_actual_head_middle_tail() {
    let class=kani::any::<u8>() as usize%CLASSES;let kind=kani::any::<u8>()%4;let domain=kani::any::<u8>() as usize%3;
    let removed=unlink::<3,2>(class,domain,kind,seed(),query::<3,2>());
    assert!(removed,"hinted source unlink repairs both neighbors");
    kani::cover!(kind==2 && domain==2,"read-mostly middle removal is reachable");
    kani::cover!(kind==3 && domain==1,"mixed tail removal is reachable");
    kani::cover!(kind==1 && domain==0,"write-hot head removal is reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_prepend_forgets_existing_head() {
    let retained=prepend::<2,1>(0,0,true,seed(),query::<2,1>());
    assert!(!retained,"NEGATIVE_CONTROL_NYXUS_SLAB_OLD_HEAD");
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_unlink_retains_middle_edge() {
    let removed=unlink::<3,2>(0,2,2,seed(),query::<3,2>());
    assert!(!removed,"NEGATIVE_CONTROL_NYXUS_SLAB_MIDDLE_EDGE");
}

#[kani::proof]
#[kani::unwind(4)]
fn heap_full_partial_reuse_actual_owned_slot() {
    let index=kani::any::<u8>() as usize%28;let at=kani::any::<u8>() as usize%224;let value:u8=kani::any();
    let restored=owned_cycle::<2,1>(0,index,at,value);
    assert!(restored,"ordinary full partial full slot join retains the selected origin");
    kani::cover!(index==0 && at==0,"first slot and overwritten user byte are reachable");
    kani::cover!(index==27 && at==223,"last slot and unchanged tail byte are reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn hinted_full_partial_reuse_actual_owned_slot() {
    let domain=kani::any::<u8>() as usize%3;let index=kani::any::<u8>() as usize%28;let at=kani::any::<u8>() as usize%224;let value:u8=kani::any();
    let restored=owned_cycle::<3,2>(domain,index,at,value);
    assert!(restored,"hinted full partial full slot join retains the recorded domain");
    kani::cover!(domain==2 && index==27,"read-mostly last slot is reachable");
    kani::cover!(domain==1 && index==0,"mixed first slot is reachable");
    kani::cover!(domain==0 && at==223,"write-hot exterior tail is reachable");
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_full_partial_keeps_prior_head() {
    let query=kani::any::<u8>() as usize%224;
    let prepended=owned_cycle::<3,2>(2,17,query,kani::any());
    assert!(!prepended,"NEGATIVE_CONTROL_NYXUS_SLAB_FULL_PARTIAL_HEAD");
}
