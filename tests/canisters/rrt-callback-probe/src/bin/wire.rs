fn main() {
    println!(
        "{}",
        rrt_callback_probe_canister::root::wire_interface().expect("generated Wire interface")
    );
}
