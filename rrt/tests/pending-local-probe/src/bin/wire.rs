fn main() {
    println!(
        "{}",
        rrt_pending_local_probe_canister::root::wire_interface().expect("generated Wire interface")
    );
}
