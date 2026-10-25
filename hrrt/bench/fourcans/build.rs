#[path = "src/workflows/build.rs"]
mod workflows;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    workflows::generate()
}
