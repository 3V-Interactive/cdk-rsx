fn main() {
    println!(
        "{}",
        rrt_cold_migration_probe_canister::root::wire_interface()
            .expect("generated Wire interface")
    );
}
