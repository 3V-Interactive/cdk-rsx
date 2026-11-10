fn main() {
    println!(
        "{}",
        rrt_reader_upgrade_probe_canister::root::wire_interface()
            .expect("generated Wire interface")
    );
}
