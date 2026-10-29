//! Native generated metadata only; this adds no public canister endpoint.
fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&tripwire_methods::layout_manifest()).unwrap()
    );
}
