fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&tripwire_storage::tripwire::layout_manifest()).unwrap()
    );
}
