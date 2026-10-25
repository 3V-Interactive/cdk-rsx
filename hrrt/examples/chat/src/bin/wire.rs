fn main() {
    println!(
        "{}",
        hrrt_chat_canister::wire_interface().expect("generated Wire interface")
    );
}
