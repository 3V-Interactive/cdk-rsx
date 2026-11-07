pub fn run() {
    for q in 0..8192 {
        for (b,c) in [(7,11),(7,COUNTER_MAX),(COUNTER_MAX,11),(COUNTER_MAX,COUNTER_MAX)] {
            exercise(q,(q as u8).wrapping_add(17),b,c);
        }
    }
    for (b,c) in [(1,1),(7,11),(COUNTER_MAX,1),(COUNTER_MAX,COUNTER_MAX)] {
        release_prefix_client(173,b,c);
    }
    println!("HYLIX_CACHE_COALESCING_NATIVE_32772");
}
