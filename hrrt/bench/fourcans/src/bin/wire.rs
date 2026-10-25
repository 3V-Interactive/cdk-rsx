fn main() {
    println!(
        "{}",
        hrrt_fourcans_canister::wire_interface().expect("generated Wire interface")
    );
}
