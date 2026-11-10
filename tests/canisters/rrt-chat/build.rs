fn main() -> Result<(), Box<dyn std::error::Error>> {
    use cdk_rsx_takt_generator::{build_workflows, workflow};
    build_workflows([workflow!("src/workflows/send/send.takt.json")])?;
    Ok(())
}
