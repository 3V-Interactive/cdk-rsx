#[kani::proof]
#[kani::unwind(66)]
fn actual_collision_coalescing_tail_publication_and_token_boundary() {
    let q=(kani::any::<u16>()&8191) as usize;
    let byte:u8=kani::any();
    let exhausted_left:bool=kani::any();
    let exhausted_released:bool=kani::any();
    exercise(q,byte,if exhausted_left {COUNTER_MAX}else{7},if exhausted_released {COUNTER_MAX}else{11});
    kani::cover!(exhausted_left && exhausted_released && q>=6144 && q<6656 && byte!=0,
        "EXHAUSTED_RETIREMENT_PRESERVES_LIVE_PAYLOAD_BYTE");
    kani::cover!(!exhausted_left && !exhausted_released && q>=5120 && q<5184,
        "REUSABLE_RETIREMENT_PUBLISHES_RELEASED_DESCRIPTOR_BYTES");
}
