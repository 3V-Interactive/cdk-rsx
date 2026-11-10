fn main() {
    println!(
        "{}",
        rrt_arena_probe_canister::root::wire_interface().expect("generated Wire interface")
    );
}
