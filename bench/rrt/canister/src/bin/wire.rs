fn main() {
    println!(
        "{}",
        rrt_fourcans_canister::root::wire_interface().expect("generated Wire interface")
    );
}
